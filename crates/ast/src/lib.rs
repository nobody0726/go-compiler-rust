//! Abstract Syntax Tree (AST) nodes for Go language.
//!
//! This crate defines all AST node types used by the parser to represent
//! Go programs in a structured tree format.

#![warn(missing_docs)]
#![warn(clippy::all)]

pub mod expr;

pub use expr::{BinOp, Expr, ExprKind, Lit, UnOp};
