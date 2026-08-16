//! Lexical analyzer implementation.

use crate::cursor::Cursor;
use crate::{Span, Token, TokenKind};

/// Lexical analyzer for Go source code
pub struct Lexer<'src> {
    cursor: Cursor<'src>,
    errors: Vec<LexError>,
}

/// Lexical error with position and message
#[derive(Debug, Clone)]
pub struct LexError {
    /// Error position in source
    pub span: Span,
    /// Error message
    pub message: String,
}

impl<'src> Lexer<'src> {
    /// Create a new lexer for the given source code
    pub fn new(source: &'src str) -> Self {
        Self {
            cursor: Cursor::new(source),
            errors: Vec::new(),
        }
    }

    /// Get all lexical errors collected during scanning
    pub fn errors(&self) -> &[LexError] {
        &self.errors
    }

    /// Skip whitespace characters
    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.cursor.current() {
            if ch.is_whitespace() {
                self.cursor.bump();
            } else {
                break;
            }
        }
    }

    /// Create a token without literal
    fn make_token(&self, kind: TokenKind, start: usize, end: usize) -> Token {
        Token {
            kind,
            span: Span { start, end },
            literal: None,
        }
    }

    /// Create a token with literal
    fn make_token_with_literal(&self, kind: TokenKind, start: usize, end: usize) -> Token {
        let literal = self.cursor.source_slice(start, end).to_string();
        Token {
            kind,
            span: Span { start, end },
            literal: Some(literal),
        }
    }

    /// Scan an identifier or keyword
    fn scan_identifier(&mut self, start: usize) -> Token {
        // Consume first character (already validated)
        self.cursor.bump();

        // Consume subsequent identifier characters
        while let Some(ch) = self.cursor.current() {
            if ch.is_ascii_alphanumeric() || ch == '_' || is_xid_continue(ch) {
                self.cursor.bump();
            } else {
                break;
            }
        }

        let end = self.cursor.pos();
        let literal = self.cursor.source_slice(start, end);

        // Check if it's a keyword
        let kind = crate::keywords::lookup_keyword(literal).unwrap_or(TokenKind::Ident);

        Token {
            kind,
            span: Span { start, end },
            literal: Some(literal.to_string()),
        }
    }

    /// Scan a single-character token
    fn scan_single_char(&mut self, start: usize, kind: TokenKind) -> Token {
        self.cursor.bump();
        let end = self.cursor.pos();
        self.make_token(kind, start, end)
    }

    /// Scan + or += or ++
    fn scan_plus(&mut self, start: usize) -> Token {
        self.cursor.bump();
        match self.cursor.current() {
            Some('=') => {
                self.cursor.bump();
                self.make_token(TokenKind::PlusEq, start, self.cursor.pos())
            }
            Some('+') => {
                self.cursor.bump();
                self.make_token(TokenKind::PlusPlus, start, self.cursor.pos())
            }
            _ => self.make_token(TokenKind::Plus, start, self.cursor.pos()),
        }
    }

    /// Scan - or -= or --
    fn scan_minus(&mut self, start: usize) -> Token {
        self.cursor.bump();
        match self.cursor.current() {
            Some('=') => {
                self.cursor.bump();
                self.make_token(TokenKind::MinusEq, start, self.cursor.pos())
            }
            Some('-') => {
                self.cursor.bump();
                self.make_token(TokenKind::MinusMinus, start, self.cursor.pos())
            }
            _ => self.make_token(TokenKind::Minus, start, self.cursor.pos()),
        }
    }

    /// Scan * or *=
    fn scan_star(&mut self, start: usize) -> Token {
        self.cursor.bump();
        if self.cursor.current() == Some('=') {
            self.cursor.bump();
            self.make_token(TokenKind::StarEq, start, self.cursor.pos())
        } else {
            self.make_token(TokenKind::Star, start, self.cursor.pos())
        }
    }

    /// Scan / or /=
    fn scan_slash(&mut self, start: usize) -> Token {
        self.cursor.bump();
        if self.cursor.current() == Some('=') {
            self.cursor.bump();
            self.make_token(TokenKind::SlashEq, start, self.cursor.pos())
        } else {
            self.make_token(TokenKind::Slash, start, self.cursor.pos())
        }
    }

    /// Scan % or %=
    fn scan_percent(&mut self, start: usize) -> Token {
        self.cursor.bump();
        if self.cursor.current() == Some('=') {
            self.cursor.bump();
            self.make_token(TokenKind::PercentEq, start, self.cursor.pos())
        } else {
            self.make_token(TokenKind::Percent, start, self.cursor.pos())
        }
    }

    /// Scan & or &= or && or &^ or &^=
    fn scan_ampersand(&mut self, start: usize) -> Token {
        self.cursor.bump();
        match self.cursor.current() {
            Some('=') => {
                self.cursor.bump();
                self.make_token(TokenKind::AndEq, start, self.cursor.pos())
            }
            Some('&') => {
                self.cursor.bump();
                self.make_token(TokenKind::AndAnd, start, self.cursor.pos())
            }
            Some('^') => {
                self.cursor.bump();
                if self.cursor.current() == Some('=') {
                    self.cursor.bump();
                    self.make_token(TokenKind::AndNotEq, start, self.cursor.pos())
                } else {
                    self.make_token(TokenKind::AndNot, start, self.cursor.pos())
                }
            }
            _ => self.make_token(TokenKind::And, start, self.cursor.pos()),
        }
    }

    /// Scan | or |= or ||
    fn scan_pipe(&mut self, start: usize) -> Token {
        self.cursor.bump();
        match self.cursor.current() {
            Some('=') => {
                self.cursor.bump();
                self.make_token(TokenKind::OrEq, start, self.cursor.pos())
            }
            Some('|') => {
                self.cursor.bump();
                self.make_token(TokenKind::OrOr, start, self.cursor.pos())
            }
            _ => self.make_token(TokenKind::Or, start, self.cursor.pos()),
        }
    }

    /// Scan ^ or ^=
    fn scan_caret(&mut self, start: usize) -> Token {
        self.cursor.bump();
        if self.cursor.current() == Some('=') {
            self.cursor.bump();
            self.make_token(TokenKind::CaretEq, start, self.cursor.pos())
        } else {
            self.make_token(TokenKind::Caret, start, self.cursor.pos())
        }
    }

    /// Scan < or <= or << or <<= or <-
    fn scan_less(&mut self, start: usize) -> Token {
        self.cursor.bump();
        match self.cursor.current() {
            Some('=') => {
                self.cursor.bump();
                self.make_token(TokenKind::LtEq, start, self.cursor.pos())
            }
            Some('<') => {
                self.cursor.bump();
                if self.cursor.current() == Some('=') {
                    self.cursor.bump();
                    self.make_token(TokenKind::ShlEq, start, self.cursor.pos())
                } else {
                    self.make_token(TokenKind::Shl, start, self.cursor.pos())
                }
            }
            Some('-') => {
                self.cursor.bump();
                self.make_token(TokenKind::Arrow, start, self.cursor.pos())
            }
            _ => self.make_token(TokenKind::Lt, start, self.cursor.pos()),
        }
    }

    /// Scan > or >= or >> or >>=
    fn scan_greater(&mut self, start: usize) -> Token {
        self.cursor.bump();
        match self.cursor.current() {
            Some('=') => {
                self.cursor.bump();
                self.make_token(TokenKind::GtEq, start, self.cursor.pos())
            }
            Some('>') => {
                self.cursor.bump();
                if self.cursor.current() == Some('=') {
                    self.cursor.bump();
                    self.make_token(TokenKind::ShrEq, start, self.cursor.pos())
                } else {
                    self.make_token(TokenKind::Shr, start, self.cursor.pos())
                }
            }
            _ => self.make_token(TokenKind::Gt, start, self.cursor.pos()),
        }
    }

    /// Scan = or ==
    fn scan_equal(&mut self, start: usize) -> Token {
        self.cursor.bump();
        if self.cursor.current() == Some('=') {
            self.cursor.bump();
            self.make_token(TokenKind::Eq, start, self.cursor.pos())
        } else {
            self.make_token(TokenKind::Assign, start, self.cursor.pos())
        }
    }

    /// Scan ! or !=
    fn scan_exclamation(&mut self, start: usize) -> Token {
        self.cursor.bump();
        if self.cursor.current() == Some('=') {
            self.cursor.bump();
            self.make_token(TokenKind::NotEq, start, self.cursor.pos())
        } else {
            self.make_token(TokenKind::Not, start, self.cursor.pos())
        }
    }

    /// Scan : or :=
    fn scan_colon(&mut self, start: usize) -> Token {
        self.cursor.bump();
        if self.cursor.current() == Some('=') {
            self.cursor.bump();
            self.make_token(TokenKind::Define, start, self.cursor.pos())
        } else {
            self.make_token(TokenKind::Colon, start, self.cursor.pos())
        }
    }

    /// Scan . or ...
    fn scan_dot(&mut self, start: usize) -> Token {
        self.cursor.bump();

        // Check for ...
        if self.cursor.current() == Some('.') && self.cursor.peek() == Some('.') {
            self.cursor.bump();
            self.cursor.bump();
            self.make_token(TokenKind::Ellipsis, start, self.cursor.pos())
        } else {
            self.make_token(TokenKind::Dot, start, self.cursor.pos())
        }
    }
}

impl<'src> Iterator for Lexer<'src> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        // Skip whitespace
        self.skip_whitespace();

        // Check for EOF
        if self.cursor.is_eof() {
            let pos = self.cursor.pos();
            return Some(self.make_token(TokenKind::Eof, pos, pos));
        }

        let start = self.cursor.pos();
        let ch = self.cursor.current()?;

        let token = match ch {
            // Identifiers and keywords
            'a'..='z' | 'A'..='Z' | '_' => self.scan_identifier(start),

            // Operators
            '+' => self.scan_plus(start),
            '-' => self.scan_minus(start),
            '*' => self.scan_star(start),
            '/' => self.scan_slash(start),
            '%' => self.scan_percent(start),
            '&' => self.scan_ampersand(start),
            '|' => self.scan_pipe(start),
            '^' => self.scan_caret(start),
            '<' => self.scan_less(start),
            '>' => self.scan_greater(start),
            '=' => self.scan_equal(start),
            '!' => self.scan_exclamation(start),
            ':' => self.scan_colon(start),
            '.' => self.scan_dot(start),

            // Simple delimiters
            '(' => self.scan_single_char(start, TokenKind::LParen),
            ')' => self.scan_single_char(start, TokenKind::RParen),
            '[' => self.scan_single_char(start, TokenKind::LBrack),
            ']' => self.scan_single_char(start, TokenKind::RBrack),
            '{' => self.scan_single_char(start, TokenKind::LBrace),
            '}' => self.scan_single_char(start, TokenKind::RBrace),
            ',' => self.scan_single_char(start, TokenKind::Comma),
            ';' => self.scan_single_char(start, TokenKind::Semicolon),

            // Unicode identifiers
            ch if is_xid_start(ch) => self.scan_identifier(start),

            // Unknown character
            _ => {
                let pos = self.cursor.pos();
                self.make_token(TokenKind::Eof, pos, pos)
            }
        };

        Some(token)
    }
}

/// Check if character is XID_Start (Unicode identifier start)
fn is_xid_start(ch: char) -> bool {
    unicode_xid::UnicodeXID::is_xid_start(ch)
}

/// Check if character is XID_Continue (Unicode identifier continuation)
fn is_xid_continue(ch: char) -> bool {
    unicode_xid::UnicodeXID::is_xid_continue(ch)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Span, TokenKind};

    #[test]
    fn test_lexer_empty_source() {
        let source = "";
        let mut lexer = Lexer::new(source);

        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::Eof);
        assert_eq!(token.span, Span { start: 0, end: 0 });
        assert_eq!(token.literal, None);
        assert_eq!(lexer.errors().len(), 0);
    }

    #[test]
    fn test_lexer_whitespace_only() {
        let source = "   \n\t  ";
        let mut lexer = Lexer::new(source);

        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::Eof);
        assert_eq!(lexer.errors().len(), 0);
    }

    #[test]
    fn test_scan_ascii_identifier() {
        let source = "hello";
        let mut lexer = Lexer::new(source);

        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::Ident);
        assert_eq!(token.literal, Some("hello".to_string()));
        assert_eq!(token.span, Span { start: 0, end: 5 });
    }

    #[test]
    fn test_scan_identifier_with_underscore() {
        let source = "_var123";
        let mut lexer = Lexer::new(source);

        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::Ident);
        assert_eq!(token.literal, Some("_var123".to_string()));
    }

    #[test]
    fn test_scan_unicode_identifier() {
        let source = "变量";
        let mut lexer = Lexer::new(source);

        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::Ident);
        assert_eq!(token.literal, Some("变量".to_string()));
    }

    #[test]
    fn test_scan_keyword() {
        let source = "func package if";
        let mut lexer = Lexer::new(source);

        let tok1 = lexer.next().unwrap();
        assert_eq!(tok1.kind, TokenKind::Func);
        assert_eq!(tok1.literal, Some("func".to_string()));

        let tok2 = lexer.next().unwrap();
        assert_eq!(tok2.kind, TokenKind::Package);

        let tok3 = lexer.next().unwrap();
        assert_eq!(tok3.kind, TokenKind::If);
    }

    #[test]
    fn test_predefined_identifiers_not_keywords() {
        let source = "true false nil int";
        let mut lexer = Lexer::new(source);

        for _ in 0..4 {
            let token = lexer.next().unwrap();
            assert_eq!(token.kind, TokenKind::Ident);
        }
    }

    #[test]
    fn test_scan_simple_delimiters() {
        let source = "()[]{},.;:";
        let mut lexer = Lexer::new(source);

        let expected = [
            TokenKind::LParen,
            TokenKind::RParen,
            TokenKind::LBrack,
            TokenKind::RBrack,
            TokenKind::LBrace,
            TokenKind::RBrace,
            TokenKind::Comma,
            TokenKind::Dot,
            TokenKind::Semicolon,
            TokenKind::Colon,
        ];

        for expected_kind in expected.iter() {
            let token = lexer.next().unwrap();
            assert_eq!(token.kind, *expected_kind);
            assert_eq!(token.literal, None);
        }
    }

    #[test]
    fn test_scan_arithmetic_operators() {
        let source = "+ - * / %";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::Plus);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Minus);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Star);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Slash);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Percent);
    }

    #[test]
    fn test_scan_compound_assignment() {
        let source = "+= -= *= /= %=";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::PlusEq);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::MinusEq);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::StarEq);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::SlashEq);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::PercentEq);
    }

    #[test]
    fn test_scan_increment_decrement() {
        let source = "++ --";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::PlusPlus);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::MinusMinus);
    }

    #[test]
    fn test_scan_bitwise_operators() {
        let source = "& | ^ << >> &^";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::And);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Or);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Caret);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Shl);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Shr);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::AndNot);
    }

    #[test]
    fn test_scan_bitwise_compound() {
        let source = "&= |= ^= <<= >>= &^=";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::AndEq);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::OrEq);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::CaretEq);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::ShlEq);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::ShrEq);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::AndNotEq);
    }

    #[test]
    fn test_scan_logical_operators() {
        let source = "&& || !";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::AndAnd);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::OrOr);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Not);
    }

    #[test]
    fn test_scan_comparison_operators() {
        let source = "== != < > <= >=";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::Eq);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::NotEq);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Lt);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Gt);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::LtEq);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::GtEq);
    }

    #[test]
    fn test_scan_special_operators() {
        let source = "= := <- ...";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::Assign);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Define);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Arrow);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Ellipsis);
    }

    #[test]
    fn test_scan_dot_vs_ellipsis() {
        let source = ". .. ...";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::Dot);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Dot);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Dot);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Ellipsis);
    }
}
