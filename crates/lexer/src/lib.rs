//! Go language lexical analyzer
//!
//! Converts Go source code into a stream of tokens for the parser.

#![warn(missing_docs)]
#![warn(clippy::all)]

mod cursor;
mod keywords;
mod token;

pub use token::{Span, Token, TokenKind};

#[cfg(test)]
mod tests {
    #[test]
    fn placeholder_removed() {
        // Old placeholder test removed
    }
}
