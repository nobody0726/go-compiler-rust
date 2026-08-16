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

            // Simple delimiters
            '(' => self.scan_single_char(start, TokenKind::LParen),
            ')' => self.scan_single_char(start, TokenKind::RParen),
            '[' => self.scan_single_char(start, TokenKind::LBrack),
            ']' => self.scan_single_char(start, TokenKind::RBrack),
            '{' => self.scan_single_char(start, TokenKind::LBrace),
            '}' => self.scan_single_char(start, TokenKind::RBrace),
            ',' => self.scan_single_char(start, TokenKind::Comma),
            '.' => self.scan_single_char(start, TokenKind::Dot),
            ';' => self.scan_single_char(start, TokenKind::Semicolon),
            ':' => self.scan_single_char(start, TokenKind::Colon),

            // Operators handled in next task

            // Unicode identifiers
            ch if is_xid_start(ch) => self.scan_identifier(start),

            // Unknown character - will handle in later tasks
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
}
