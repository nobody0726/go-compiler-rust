//! Parser core structure and token consumption.

use crate::error::{ParseError, ParseErrorKind};
use lexer::{Lexer, Span, Token, TokenKind};
use std::iter::Peekable;

/// Parser for Go language
pub struct Parser<'src> {
    lexer: Peekable<Lexer<'src>>,
    pub(crate) current: Token,
    errors: Vec<ParseError>,
}

impl<'src> Parser<'src> {
    /// Create a new parser for the given source
    pub fn new(source: &'src str) -> Self {
        let mut lexer = Lexer::new(source).peekable();
        let current = lexer.next().unwrap_or_else(|| Token {
            kind: TokenKind::Eof,
            span: Span { start: 0, end: 0 },
            literal: None,
        });

        Self {
            lexer,
            current,
            errors: Vec::new(),
        }
    }

    /// Get all parsing errors
    pub fn errors(&self) -> &[ParseError] {
        &self.errors
    }

    /// Advance to next token, returning previous
    pub(crate) fn bump(&mut self) -> Token {
        let eof_pos = self.current.span.end;
        let prev = std::mem::replace(
            &mut self.current,
            Token {
                kind: TokenKind::Eof,
                span: Span {
                    start: eof_pos,
                    end: eof_pos,
                },
                literal: None,
            },
        );

        if let Some(token) = self.lexer.next() {
            self.current = token;
        }

        prev
    }

    /// Check if current token matches kind
    pub(crate) fn check(&self, kind: TokenKind) -> bool {
        self.current.kind == kind
    }

    /// Consume token if it matches kind
    pub(crate) fn eat(&mut self, kind: TokenKind) -> bool {
        if self.check(kind) {
            self.bump();
            true
        } else {
            false
        }
    }

    /// Expect specific token, error if not found
    pub(crate) fn expect(&mut self, kind: TokenKind) -> Result<Token, ()> {
        if self.check(kind) {
            Ok(self.bump())
        } else {
            self.error(ParseErrorKind::UnexpectedToken {
                expected: vec![kind],
                found: self.current.kind,
            });
            Err(())
        }
    }

    /// Peek at next token without consuming
    pub(crate) fn peek(&mut self) -> Option<&Token> {
        self.lexer.peek()
    }

    /// Record a parsing error
    pub(crate) fn error(&mut self, kind: ParseErrorKind) {
        self.errors.push(ParseError {
            span: self.current.span,
            kind,
        });
    }

    /// Synchronize to next safe point after error
    pub(crate) fn synchronize(&mut self) {
        self.bump();

        while !self.check(TokenKind::Eof) {
            if self.is_at_sync_point() {
                return;
            }
            self.bump();
        }
    }

    /// Check if at a synchronization point
    pub(crate) fn is_at_sync_point(&self) -> bool {
        matches!(
            self.current.kind,
            TokenKind::Semicolon
                | TokenKind::RBrace
                | TokenKind::Func
                | TokenKind::Var
                | TokenKind::Return
                | TokenKind::Package
                | TokenKind::Import
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_parser() {
        let source = "package main";
        let parser = Parser::new(source);

        assert_eq!(parser.current.kind, TokenKind::Package);
        assert_eq!(parser.errors().len(), 0);
    }

    #[test]
    fn test_bump_token() {
        let source = "package main";
        let mut parser = Parser::new(source);

        assert_eq!(parser.current.kind, TokenKind::Package);
        let prev = parser.bump();
        assert_eq!(prev.kind, TokenKind::Package);
        assert_eq!(parser.current.kind, TokenKind::Ident);
    }

    #[test]
    fn test_check_and_eat() {
        let source = "package main";
        let mut parser = Parser::new(source);

        assert!(parser.check(TokenKind::Package));
        assert!(parser.eat(TokenKind::Package));
        assert!(parser.check(TokenKind::Ident));
        assert!(!parser.eat(TokenKind::Func));
    }

    #[test]
    fn test_expect_success() {
        let source = "package";
        let mut parser = Parser::new(source);

        let result = parser.expect(TokenKind::Package);
        assert!(result.is_ok());
        assert_eq!(parser.errors().len(), 0);
    }

    #[test]
    fn test_expect_failure() {
        let source = "package";
        let mut parser = Parser::new(source);

        let result = parser.expect(TokenKind::Func);
        assert!(result.is_err());
        assert_eq!(parser.errors().len(), 1);
    }
}
