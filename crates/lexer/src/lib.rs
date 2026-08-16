//! Go language lexical analyzer
//!
//! This crate provides a lexer that converts Go source code into a stream of tokens.
//!
//! # Features
//!
//! - **Complete Go 1.27 support**: All keywords, operators, and literals
//! - **Unicode identifiers**: Full XID_Start/XID_Continue support
//! - **Error recovery**: Collects all errors and continues scanning
//! - **Iterator-based**: Memory-efficient lazy token generation
//!
//! # Example
//!
//! ```rust
//! use lexer::{Lexer, TokenKind};
//!
//! let source = r#"
//! package main
//!
//! func main() {
//!     println("Hello, World!")
//! }
//! "#;
//!
//! let mut lexer = Lexer::new(source);
//!
//! for token in lexer.by_ref() {
//!     if token.kind == TokenKind::Eof {
//!         break;
//!     }
//!     println!("{:?}", token);
//! }
//!
//! // Check for errors
//! for error in lexer.errors() {
//!     eprintln!("Error: {}", error.message);
//! }
//! ```
//!
//! # Token Types
//!
//! - **Keywords**: 25 Go keywords (func, package, if, etc.)
//! - **Identifiers**: ASCII and Unicode identifiers
//! - **Literals**: Integers (decimal, hex, octal, binary), floats, imaginary, strings, characters
//! - **Operators**: All Go operators including compound assignments
//! - **Delimiters**: Parentheses, brackets, braces, punctuation
//!
//! # Error Handling
//!
//! The lexer uses error recovery: when an error is encountered, it records the error
//! and continues scanning. This allows reporting multiple errors in a single pass.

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

    #[test]
    fn test_hello_world_program() {
        let source = r#"
package main

func main() {
    println("Hello, World!")
}
"#;
        let mut lexer = Lexer::new(source);

        let expected = vec![
            TokenKind::Package,
            TokenKind::Ident, // main
            TokenKind::Func,
            TokenKind::Ident, // main
            TokenKind::LParen,
            TokenKind::RParen,
            TokenKind::LBrace,
            TokenKind::Ident, // println
            TokenKind::LParen,
            TokenKind::StringLit, // "Hello, World!"
            TokenKind::RParen,
            TokenKind::RBrace,
            TokenKind::Eof,
        ];

        for expected_kind in expected {
            let token = lexer.next().unwrap();
            assert_eq!(token.kind, expected_kind);
        }

        assert_eq!(lexer.errors().len(), 0);
    }

    #[test]
    fn test_variable_declaration() {
        let source = "var x int = 42";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::Var);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Ident); // x
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Ident); // int
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Assign);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::IntLit);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Eof);
    }

    #[test]
    fn test_complex_expression() {
        let source = "x := (a + b) * 2 - 3";
        let mut lexer = Lexer::new(source);

        let expected = vec![
            TokenKind::Ident,  // x
            TokenKind::Define, // :=
            TokenKind::LParen,
            TokenKind::Ident, // a
            TokenKind::Plus,
            TokenKind::Ident, // b
            TokenKind::RParen,
            TokenKind::Star,
            TokenKind::IntLit, // 2
            TokenKind::Minus,
            TokenKind::IntLit, // 3
            TokenKind::Eof,
        ];

        for expected_kind in expected {
            assert_eq!(lexer.next().unwrap().kind, expected_kind);
        }
    }

    #[test]
    fn test_all_token_types() {
        let source = r#"
// Keywords
package import func var const type struct interface
if else for range return break continue switch case default
defer go select chan map

// Identifiers
myVar _private true false nil

// Numbers
42 0x2A 0o52 0b101010 3.14 1e10 1_000_000 0i

// Strings and chars
"string" `raw` 'a'

// Operators
+ - * / % & | ^ << >> &^
+= -= *= /= %= &= |= ^= <<= >>= &^=
&& || <- ++ --
== != < > <= >=
= ! := ...

// Delimiters
( ) [ ] { } , . ; :
"#;

        let mut lexer = Lexer::new(source);
        let mut token_count = 0;

        loop {
            let token = lexer.next().unwrap();
            if token.kind == TokenKind::Eof {
                break;
            }
            token_count += 1;
        }

        // Should have scanned many tokens without errors
        assert!(token_count > 50);
        assert_eq!(lexer.errors().len(), 0);
    }
}
