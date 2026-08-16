//! Go language parser.
//!
//! Consumes token stream from lexer and builds an Abstract Syntax Tree (AST).

#![warn(missing_docs)]
#![warn(clippy::all)]

pub mod error;
mod expr;
pub mod parser;
mod stmt;

pub use error::{ParseError, ParseErrorKind};
pub use parser::Parser;
