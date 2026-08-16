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
}

impl<'src> Iterator for Lexer<'src> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        // Skip whitespace
        self.skip_whitespace();

        // Check for EOF
        let pos = self.cursor.pos();
        if self.cursor.is_eof() {
            return Some(self.make_token(TokenKind::Eof, pos, pos));
        }

        // For now, just return EOF - we'll add token scanning in next tasks
        Some(self.make_token(TokenKind::Eof, pos, pos))
    }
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
}
