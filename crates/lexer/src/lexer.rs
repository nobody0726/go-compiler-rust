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

    /// Report a lexical error
    fn report_error(&mut self, span: Span, message: String) {
        self.errors.push(LexError { span, message });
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
        match self.cursor.current() {
            Some('=') => {
                self.cursor.bump();
                self.make_token(TokenKind::SlashEq, start, self.cursor.pos())
            }
            Some('/') => {
                // Line comment - skip to end of line
                self.cursor.bump();
                while let Some(ch) = self.cursor.current() {
                    if ch == '\n' {
                        break;
                    }
                    self.cursor.bump();
                }
                // Recursively get next token (comments are not returned)
                self.next().unwrap()
            }
            Some('*') => {
                // Block comment - skip to */
                self.cursor.bump();
                let mut depth = 1;
                while depth > 0 && !self.cursor.is_eof() {
                    if self.cursor.current() == Some('*') && self.cursor.peek() == Some('/') {
                        self.cursor.bump();
                        self.cursor.bump();
                        depth -= 1;
                    } else if self.cursor.current() == Some('/') && self.cursor.peek() == Some('*')
                    {
                        self.cursor.bump();
                        self.cursor.bump();
                        depth += 1;
                    } else {
                        self.cursor.bump();
                    }
                }
                if depth > 0 {
                    let span = Span {
                        start,
                        end: self.cursor.pos(),
                    };
                    self.report_error(span, "unterminated block comment".to_string());
                }
                // Recursively get next token (comments are not returned)
                self.next().unwrap()
            }
            _ => self.make_token(TokenKind::Slash, start, self.cursor.pos()),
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

    /// Scan interpreted string "..."
    fn scan_string(&mut self, start: usize) -> Token {
        self.cursor.bump(); // consume opening "

        loop {
            match self.cursor.current() {
                None => {
                    // Unterminated string
                    let end = self.cursor.pos();
                    self.report_error(
                        Span { start, end },
                        "unterminated string literal".to_string(),
                    );
                    return self.make_token_with_literal(TokenKind::StringLit, start, end);
                }
                Some('"') => {
                    // Found closing quote
                    self.cursor.bump();
                    let end = self.cursor.pos();
                    return self.make_token_with_literal(TokenKind::StringLit, start, end);
                }
                Some('\\') => {
                    // Escape sequence - skip next character
                    self.cursor.bump();
                    if self.cursor.current().is_some() {
                        self.cursor.bump();
                    }
                }
                Some('\n') | Some('\r') => {
                    // Unescaped newline in interpreted string
                    let end = self.cursor.pos();
                    self.report_error(
                        Span { start, end },
                        "unterminated string literal (newline in string)".to_string(),
                    );
                    return self.make_token_with_literal(TokenKind::StringLit, start, end);
                }
                Some(_) => {
                    self.cursor.bump();
                }
            }
        }
    }

    /// Scan raw string `...`
    fn scan_raw_string(&mut self, start: usize) -> Token {
        self.cursor.bump(); // consume opening `

        loop {
            match self.cursor.current() {
                None => {
                    // Unterminated raw string
                    let end = self.cursor.pos();
                    self.report_error(
                        Span { start, end },
                        "unterminated raw string literal".to_string(),
                    );
                    return self.make_token_with_literal(TokenKind::StringLit, start, end);
                }
                Some('`') => {
                    // Found closing backtick
                    self.cursor.bump();
                    let end = self.cursor.pos();
                    return self.make_token_with_literal(TokenKind::StringLit, start, end);
                }
                Some(_) => {
                    // Raw strings can contain any character including newlines
                    self.cursor.bump();
                }
            }
        }
    }

    /// Scan character literal '...'
    fn scan_char(&mut self, start: usize) -> Token {
        self.cursor.bump(); // consume opening '

        let mut char_count = 0;

        loop {
            match self.cursor.current() {
                None => {
                    // Unterminated character literal
                    let end = self.cursor.pos();
                    self.report_error(
                        Span { start, end },
                        "unterminated character literal".to_string(),
                    );
                    return self.make_token_with_literal(TokenKind::CharLit, start, end);
                }
                Some('\'') => {
                    // Found closing quote
                    self.cursor.bump();
                    let end = self.cursor.pos();

                    // Check for empty character literal
                    if char_count == 0 {
                        self.report_error(
                            Span { start, end },
                            "empty character literal".to_string(),
                        );
                    }

                    return self.make_token_with_literal(TokenKind::CharLit, start, end);
                }
                Some('\\') => {
                    // Escape sequence
                    self.cursor.bump();
                    if self.cursor.current().is_some() {
                        self.cursor.bump();
                        char_count += 1;
                    }
                }
                Some('\n') | Some('\r') => {
                    // Unescaped newline in character literal
                    let end = self.cursor.pos();
                    self.report_error(
                        Span { start, end },
                        "unterminated character literal (newline in character)".to_string(),
                    );
                    return self.make_token_with_literal(TokenKind::CharLit, start, end);
                }
                Some(_) => {
                    self.cursor.bump();
                    char_count += 1;
                }
            }
        }
    }

    /// Skip line comment // ...
    fn skip_line_comment(&mut self) {
        // Already consumed //
        while let Some(ch) = self.cursor.current() {
            self.cursor.bump();
            if ch == '\n' {
                break;
            }
        }
    }

    /// Skip block comment /* ... */
    fn skip_block_comment(&mut self) -> Result<(), Span> {
        let start = self.cursor.pos() - 2; // /* position
                                           // Already consumed /*

        loop {
            match self.cursor.current() {
                None => {
                    // Unterminated block comment
                    let end = self.cursor.pos();
                    return Err(Span { start, end });
                }
                Some('*') => {
                    self.cursor.bump();
                    if self.cursor.current() == Some('/') {
                        self.cursor.bump();
                        return Ok(());
                    }
                }
                Some(_) => {
                    self.cursor.bump();
                }
            }
        }
    }

    /// Scan decimal digits (with underscores)
    fn scan_decimal_digits(&mut self) {
        while let Some(ch) = self.cursor.current() {
            if ch.is_ascii_digit() || ch == '_' {
                self.cursor.bump();
            } else {
                break;
            }
        }
    }

    /// Scan hex digits, return true if at least one digit found
    fn scan_hex_digits(&mut self) -> bool {
        let mut has_digit = false;
        while let Some(ch) = self.cursor.current() {
            if ch.is_ascii_hexdigit() || ch == '_' {
                if ch != '_' {
                    has_digit = true;
                }
                self.cursor.bump();
            } else {
                break;
            }
        }
        has_digit
    }

    /// Scan octal digits, return true if at least one digit found
    fn scan_octal_digits(&mut self) -> bool {
        let mut has_digit = false;
        while let Some(ch) = self.cursor.current() {
            if matches!(ch, '0'..='7' | '_') {
                if ch != '_' {
                    has_digit = true;
                }
                self.cursor.bump();
            } else {
                break;
            }
        }
        has_digit
    }

    /// Scan binary digits, return true if at least one digit found
    fn scan_binary_digits(&mut self) -> bool {
        let mut has_digit = false;
        while let Some(ch) = self.cursor.current() {
            if matches!(ch, '0' | '1' | '_') {
                if ch != '_' {
                    has_digit = true;
                }
                self.cursor.bump();
            } else {
                break;
            }
        }
        has_digit
    }

    /// Scan exponent part e/E[+/-]digits
    fn scan_exponent(&mut self) {
        if matches!(self.cursor.current(), Some('e') | Some('E')) {
            self.cursor.bump();

            // Optional sign
            if matches!(self.cursor.current(), Some('+') | Some('-')) {
                self.cursor.bump();
            }

            // Exponent digits
            self.scan_decimal_digits();
        }
    }

    /// Finish number scanning and create token
    fn finish_number(&mut self, start: usize, kind: TokenKind) -> Token {
        let end = self.cursor.pos();
        self.make_token_with_literal(kind, start, end)
    }

    /// Scan hex number 0x...
    fn scan_hex_number(&mut self, start: usize) -> Token {
        self.cursor.bump(); // consume 0
        self.cursor.bump(); // consume x or X

        if !self.scan_hex_digits() {
            let end = self.cursor.pos();
            self.report_error(
                Span { start, end },
                "invalid hexadecimal number: missing digits".to_string(),
            );
        }

        self.finish_number(start, TokenKind::IntLit)
    }

    /// Scan octal number 0o...
    fn scan_octal_number(&mut self, start: usize) -> Token {
        self.cursor.bump(); // consume 0
        self.cursor.bump(); // consume o or O

        if !self.scan_octal_digits() {
            let end = self.cursor.pos();
            self.report_error(
                Span { start, end },
                "invalid octal number: missing digits".to_string(),
            );
        }

        self.finish_number(start, TokenKind::IntLit)
    }

    /// Scan binary number 0b...
    fn scan_binary_number(&mut self, start: usize) -> Token {
        self.cursor.bump(); // consume 0
        self.cursor.bump(); // consume b or B

        if !self.scan_binary_digits() {
            let end = self.cursor.pos();
            self.report_error(
                Span { start, end },
                "invalid binary number: missing digits".to_string(),
            );
        }

        self.finish_number(start, TokenKind::IntLit)
    }

    /// Scan number literal
    fn scan_number(&mut self, start: usize) -> Token {
        // Check for special base prefixes
        if self.cursor.current() == Some('0') {
            match self.cursor.peek() {
                Some('x') | Some('X') => return self.scan_hex_number(start),
                Some('o') | Some('O') => return self.scan_octal_number(start),
                Some('b') | Some('B') => return self.scan_binary_number(start),
                Some('0'..='9') | Some('_') | Some('.') | Some('e') | Some('E') | Some('i') => {
                    // Continue scanning as decimal/float/imag
                }
                _ => {
                    // Just 0
                    self.cursor.bump();
                    return self.finish_number(start, TokenKind::IntLit);
                }
            }
        }

        // Scan decimal digits
        self.scan_decimal_digits();

        // Check for float/imaginary suffixes
        match self.cursor.current() {
            Some('.') => {
                // Could be float, but check for ... (ellipsis)
                if self.cursor.peek() == Some('.') {
                    // It's range operator, not float
                    return self.finish_number(start, TokenKind::IntLit);
                }
                self.cursor.bump(); // consume .
                self.scan_decimal_digits(); // fractional part
                self.scan_exponent(); // optional exponent
                self.finish_number(start, TokenKind::FloatLit)
            }
            Some('e') | Some('E') => {
                self.scan_exponent();
                self.finish_number(start, TokenKind::FloatLit)
            }
            Some('i') => {
                self.cursor.bump();
                self.finish_number(start, TokenKind::ImagLit)
            }
            _ => self.finish_number(start, TokenKind::IntLit),
        }
    }
}

impl<'src> Iterator for Lexer<'src> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        // Skip whitespace and comments
        loop {
            self.skip_whitespace();

            match self.cursor.current() {
                None => {
                    let pos = self.cursor.pos();
                    return Some(self.make_token(TokenKind::Eof, pos, pos));
                }

                Some('/') => {
                    if self.cursor.peek() == Some('/') {
                        // Line comment
                        self.cursor.bump(); // consume first /
                        self.cursor.bump(); // consume second /
                        self.skip_line_comment();
                        continue; // Go back to skip whitespace
                    } else if self.cursor.peek() == Some('*') {
                        // Block comment
                        self.cursor.bump(); // consume /
                        self.cursor.bump(); // consume *
                        if let Err(span) = self.skip_block_comment() {
                            self.report_error(span, "unterminated block comment".to_string());
                        }
                        continue; // Go back to skip whitespace
                    } else {
                        // It's the / operator
                        break;
                    }
                }

                _ => break, // Not whitespace or comment
            }
        }

        // Check for EOF after skipping
        if self.cursor.is_eof() {
            let pos = self.cursor.pos();
            return Some(self.make_token(TokenKind::Eof, pos, pos));
        }

        let start = self.cursor.pos();
        let ch = self.cursor.current()?;

        let token = match ch {
            // Identifiers and keywords
            'a'..='z' | 'A'..='Z' | '_' => self.scan_identifier(start),

            // Numbers
            '0'..='9' => self.scan_number(start),

            // String literals
            '"' => self.scan_string(start),
            '`' => self.scan_raw_string(start),

            // Character literal
            '\'' => self.scan_char(start),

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

            // Illegal character
            _ => {
                self.cursor.bump();
                let end = self.cursor.pos();
                let span = Span { start, end };
                self.report_error(span, format!("illegal character: {:?}", ch));
                self.make_token(TokenKind::Illegal, start, end)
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

    #[test]
    fn test_skip_line_comment() {
        let source = "package // this is a comment\nmain";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::Package);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Ident);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Eof);
    }

    #[test]
    fn test_skip_block_comment() {
        let source = "func /* block comment */ main";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::Func);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Ident);
    }

    #[test]
    fn test_skip_multiline_block_comment() {
        let source = "package /*\nmultiline\ncomment\n*/ main";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::Package);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Ident);
    }

    #[test]
    fn test_unterminated_block_comment() {
        let source = "package /* unterminated";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::Package);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Eof);
        assert_eq!(lexer.errors().len(), 1);
        assert!(lexer.errors()[0].message.contains("unterminated"));
    }

    #[test]
    fn test_comments_not_in_strings() {
        let source = r#""this // is not a comment""#;
        let mut lexer = Lexer::new(source);

        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::StringLit);
    }

    #[test]
    fn test_illegal_character() {
        let source = "package @ main";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::Package);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Illegal);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Ident);
        assert_eq!(lexer.errors().len(), 1);
        assert!(lexer.errors()[0].message.contains("illegal"));
    }

    #[test]
    fn test_multiple_errors() {
        let source = "@ # $ func";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::Illegal);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Illegal);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Illegal);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Func);
        assert_eq!(lexer.errors().len(), 3);
    }

    #[test]
    fn test_scan_decimal_integers() {
        let source = "0 42 1000 1_000_000";
        let mut lexer = Lexer::new(source);

        for _ in 0..4 {
            let token = lexer.next().unwrap();
            assert_eq!(token.kind, TokenKind::IntLit);
            assert!(token.literal.is_some());
        }
    }

    #[test]
    fn test_scan_hex_numbers() {
        let source = "0x0 0x2A 0X2a 0x1_FF";
        let mut lexer = Lexer::new(source);

        for _ in 0..4 {
            let token = lexer.next().unwrap();
            assert_eq!(token.kind, TokenKind::IntLit);
            let literal = token.literal.as_ref().unwrap();
            assert!(literal.starts_with("0x") || literal.starts_with("0X"));
        }
    }

    #[test]
    fn test_scan_octal_numbers() {
        let source = "0o0 0o52 0O77";
        let mut lexer = Lexer::new(source);

        for _ in 0..3 {
            let token = lexer.next().unwrap();
            assert_eq!(token.kind, TokenKind::IntLit);
        }
    }

    #[test]
    fn test_scan_binary_numbers() {
        let source = "0b0 0b101010 0B1111";
        let mut lexer = Lexer::new(source);

        for _ in 0..3 {
            let token = lexer.next().unwrap();
            assert_eq!(token.kind, TokenKind::IntLit);
        }
    }

    #[test]
    fn test_scan_float_literals() {
        let source = "0.5 3.14 1.0 0.";
        let mut lexer = Lexer::new(source);

        for _ in 0..4 {
            let token = lexer.next().unwrap();
            assert_eq!(token.kind, TokenKind::FloatLit);
        }
    }

    #[test]
    fn test_scan_scientific_notation() {
        let source = "1e10 1.5e10 1E-5 1.5E+10";
        let mut lexer = Lexer::new(source);

        for _ in 0..4 {
            let token = lexer.next().unwrap();
            assert_eq!(token.kind, TokenKind::FloatLit);
        }
    }

    #[test]
    fn test_scan_imaginary_literals() {
        let source = "0i 3.14i 1e10i";
        let mut lexer = Lexer::new(source);

        for _ in 0..3 {
            let token = lexer.next().unwrap();
            assert_eq!(token.kind, TokenKind::ImagLit);
        }
    }

    #[test]
    fn test_invalid_hex_number() {
        let source = "0x";
        let mut lexer = Lexer::new(source);

        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::IntLit);
        assert_eq!(lexer.errors().len(), 1);
    }

    #[test]
    fn test_error_recovery_continues_scanning() {
        let source = "func @ main ( ) { }";
        let mut lexer = Lexer::new(source);

        let mut token_kinds = vec![];
        for token in lexer.by_ref() {
            if token.kind == TokenKind::Eof {
                break;
            }
            token_kinds.push(token.kind);
        }

        assert_eq!(token_kinds[0], TokenKind::Func);
        assert_eq!(token_kinds[1], TokenKind::Illegal);
        assert_eq!(token_kinds[2], TokenKind::Ident);
        assert_eq!(token_kinds[3], TokenKind::LParen);
        assert!(lexer.errors().len() > 0);
    }

    #[test]
    fn test_scan_interpreted_string() {
        let source = r#""hello""#;
        let mut lexer = Lexer::new(source);

        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::StringLit);
        assert_eq!(token.literal, Some(r#""hello""#.to_string()));
    }

    #[test]
    fn test_scan_string_with_escapes() {
        let source = r#""hello\nworld\t""#;
        let mut lexer = Lexer::new(source);

        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::StringLit);
        // Literal preserves escape sequences
        assert_eq!(token.literal, Some(r#""hello\nworld\t""#.to_string()));
    }

    #[test]
    fn test_scan_raw_string() {
        let source = "`raw string`";
        let mut lexer = Lexer::new(source);

        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::StringLit);
        assert_eq!(token.literal, Some("`raw string`".to_string()));
    }

    #[test]
    fn test_scan_raw_string_multiline() {
        let source = "`line1\nline2\nline3`";
        let mut lexer = Lexer::new(source);

        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::StringLit);
        assert!(token.literal.unwrap().contains('\n'));
    }

    #[test]
    fn test_scan_character_literal() {
        let source = "'a' '\\n' '中'";
        let mut lexer = Lexer::new(source);

        let tok1 = lexer.next().unwrap();
        assert_eq!(tok1.kind, TokenKind::CharLit);
        assert_eq!(tok1.literal, Some("'a'".to_string()));

        let tok2 = lexer.next().unwrap();
        assert_eq!(tok2.kind, TokenKind::CharLit);
        assert_eq!(tok2.literal, Some("'\\n'".to_string()));

        let tok3 = lexer.next().unwrap();
        assert_eq!(tok3.kind, TokenKind::CharLit);
        assert_eq!(tok3.literal, Some("'中'".to_string()));
    }

    #[test]
    fn test_unterminated_string() {
        let source = r#""unterminated"#;
        let mut lexer = Lexer::new(source);

        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::StringLit);
        assert_eq!(lexer.errors().len(), 1);
        assert!(lexer.errors()[0].message.contains("unterminated"));
    }

    #[test]
    fn test_string_with_newline() {
        let source = "\"line1\nline2\"";
        let mut lexer = Lexer::new(source);

        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::StringLit);
        assert_eq!(lexer.errors().len(), 1);
        assert!(lexer.errors()[0].message.contains("newline"));
    }

    #[test]
    fn test_empty_char_literal() {
        let source = "''";
        let mut lexer = Lexer::new(source);

        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::CharLit);
        assert_eq!(lexer.errors().len(), 1);
        assert!(lexer.errors()[0].message.contains("empty"));
    }
}
