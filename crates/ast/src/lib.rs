//! Abstract Syntax Tree (AST) nodes for Go language.
//!
//! This crate defines all AST node types used by the parser to represent
//! Go programs in a structured tree format.

#![warn(missing_docs)]
#![warn(clippy::all)]

pub mod decl;
pub mod expr;
pub mod file;
pub mod stmt;

pub use decl::{Decl, DeclKind, Param, Type};
pub use expr::{BinOp, Expr, ExprKind, Lit, UnOp};
pub use file::{File, Import};
pub use stmt::{Stmt, StmtKind};
