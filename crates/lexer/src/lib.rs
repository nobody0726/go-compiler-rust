//! Go language lexical analyzer
//!
//! Converts Go source code into a stream of tokens for the parser.

#![warn(missing_docs)]
#![warn(clippy::all)]

mod cursor;
mod keywords;
mod lexer;
mod token;

pub use lexer::{LexError, Lexer};
pub use token::{Span, Token, TokenKind};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_public_api() {
        let source = "";
        let mut lexer = Lexer::new(source);
        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::Eof);
        assert_eq!(lexer.errors().len(), 0);
    }
}
