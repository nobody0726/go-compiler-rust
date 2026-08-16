//! Go language parser.
//!
//! Consumes token stream from lexer and builds an Abstract Syntax Tree (AST).
//!
//! # Example
//!
//! ```rust
//! use parser::Parser;
//!
//! let source = r#"
//! package main
//!
//! func main() {
//!     println("Hello, World!");
//! }
//! "#;
//!
//! let mut parser = Parser::new(source);
//! let file = parser.parse_file();
//!
//! assert_eq!(file.package, "main");
//! assert_eq!(file.decls.len(), 1);
//! assert_eq!(parser.errors().len(), 0);
//! ```

#![warn(missing_docs)]
#![warn(clippy::all)]

mod decl;
pub mod error;
mod expr;
pub mod parser;
mod stmt;

pub use error::{ParseError, ParseErrorKind};
pub use parser::Parser;
