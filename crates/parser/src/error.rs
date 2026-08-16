//! Parser error types and error recovery.

use lexer::{Span, TokenKind};

/// Parser error with position and kind
#[derive(Debug, Clone)]
pub struct ParseError {
    /// Error position in source
    pub span: Span,
    /// Error kind
    pub kind: ParseErrorKind,
}

/// Parser error variants
#[derive(Debug, Clone)]
pub enum ParseErrorKind {
    /// Unexpected token
    UnexpectedToken {
        expected: Vec<TokenKind>,
        found: TokenKind,
    },
    /// Unexpected end of file
    UnexpectedEof,
    /// Invalid expression
    InvalidExpression,
    /// Invalid statement
    InvalidStatement,
    /// Invalid declaration
    InvalidDeclaration,
    /// Custom error message
    Custom(String),
}

impl ParseError {
    /// Get human-readable error message
    pub fn message(&self) -> String {
        match &self.kind {
            ParseErrorKind::UnexpectedToken { expected, found } => {
                if expected.len() == 1 {
                    format!("expected {:?}, found {:?}", expected[0], found)
                } else {
                    format!("expected one of {:?}, found {:?}", expected, found)
                }
            }
            ParseErrorKind::UnexpectedEof => "unexpected end of file".to_string(),
            ParseErrorKind::InvalidExpression => "invalid expression".to_string(),
            ParseErrorKind::InvalidStatement => "invalid statement".to_string(),
            ParseErrorKind::InvalidDeclaration => "invalid declaration".to_string(),
            ParseErrorKind::Custom(msg) => msg.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_parse_error() {
        let error = ParseError {
            span: Span { start: 0, end: 5 },
            kind: ParseErrorKind::UnexpectedEof,
        };

        assert_eq!(error.span.start, 0);
        assert!(matches!(error.kind, ParseErrorKind::UnexpectedEof));
    }

    #[test]
    fn test_error_message() {
        let error = ParseError {
            span: Span { start: 0, end: 1 },
            kind: ParseErrorKind::UnexpectedToken {
                expected: vec![TokenKind::LParen],
                found: TokenKind::LBrace,
            },
        };

        let msg = error.message();
        assert!(msg.contains("expected"));
        assert!(msg.contains("found"));
    }
}
