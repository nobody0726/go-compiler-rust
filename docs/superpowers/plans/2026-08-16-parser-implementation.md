# Parser Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a minimal viable recursive descent parser for Go that constructs an AST from lexer tokens

**Architecture:** Recursive descent parsing with Pratt parsing for expression precedence, typed AST nodes (rustc-style with outer wrapper), Panic-mode error recovery

**Tech Stack:** Rust 1.75.0, lexer crate (Phase 1.1 completed)

**Spec:** `docs/superpowers/specs/2026-08-16-parser-design.md`

## Global Constraints

- Rust version: 1.75.0 (locked in rust-toolchain.toml)
- Depends on: lexer crate (provides Token, TokenKind, Span, Lexer)
- All public APIs must have documentation comments
- Follow existing clippy and rustfmt configurations
- TDD approach: write test first, implement minimal code, refactor
- Commit after each task completion
- Phase 1.2 scope: Hello World level programs only (functions, basic expressions, simple statements)

---

## File Structure Overview

```
crates/
├── ast/
│   ├── src/
│   │   ├── lib.rs          # Module exports
│   │   ├── expr.rs         # Expression nodes: Expr, ExprKind, Lit, BinOp, UnOp
│   │   ├── stmt.rs         # Statement nodes: Stmt, StmtKind
│   │   ├── decl.rs         # Declaration nodes: Decl, DeclKind, Param, Type
│   │   └── file.rs         # Top-level: File, Import
│   └── Cargo.toml
│
├── parser/
│   ├── src/
│   │   ├── lib.rs          # Public API, re-exports
│   │   ├── parser.rs       # Parser struct, token consumption
│   │   ├── error.rs        # ParseError, ParseErrorKind, error recovery
│   │   ├── expr.rs         # Expression parsing with Pratt parsing
│   │   ├── stmt.rs         # Statement parsing
│   │   └── decl.rs         # Declaration parsing, file parsing
│   └── Cargo.toml
│
└── lexer/                   # Phase 1.1 (complete)
    └── ...
```

---

### Task 1: AST Expression Nodes

**Files:**
- Create: `crates/ast/src/lib.rs`
- Create: `crates/ast/src/expr.rs`
- Modify: `crates/ast/Cargo.toml`

**Interfaces:**
- Consumes: `Span` from lexer crate
- Produces:
  - `pub struct Expr { pub kind: ExprKind, pub span: Span }`
  - `pub enum ExprKind { Lit(Lit), Ident(String), Binary { left: Box<Expr>, op: BinOp, right: Box<Expr> }, Unary { op: UnOp, expr: Box<Expr> }, Call { func: Box<Expr>, args: Vec<Expr> }, Paren(Box<Expr>) }`
  - `pub enum Lit { Int(String), Float(String), Char(String), String(String), Bool(bool) }`
  - `pub enum BinOp { Add, Sub, Mul, Div, Rem, And, Or, Xor, Shl, Shr, AndNot, Eq, NotEq, Lt, LtEq, Gt, GtEq, LogicalAnd, LogicalOr }`
  - `pub enum UnOp { Not, Neg, Plus, BitNot }`

- [ ] **Step 1.1: Add lexer dependency to ast/Cargo.toml**

```toml
[package]
name = "ast"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true

[dependencies]
lexer = { path = "../lexer" }
```

- [ ] **Step 1.2: Write test for Expr creation**

Create `crates/ast/src/expr.rs`:

```rust
//! Expression AST nodes for Go language.

#[cfg(test)]
mod tests {
    use super::*;
    use lexer::Span;

    #[test]
    fn test_create_literal_expr() {
        let expr = Expr {
            kind: ExprKind::Lit(Lit::Int("42".to_string())),
            span: Span { start: 0, end: 2 },
        };
        
        assert!(matches!(expr.kind, ExprKind::Lit(Lit::Int(_))));
        assert_eq!(expr.span.start, 0);
        assert_eq!(expr.span.end, 2);
    }

    #[test]
    fn test_create_binary_expr() {
        let left = Box::new(Expr {
            kind: ExprKind::Lit(Lit::Int("1".to_string())),
            span: Span { start: 0, end: 1 },
        });
        let right = Box::new(Expr {
            kind: ExprKind::Lit(Lit::Int("2".to_string())),
            span: Span { start: 4, end: 5 },
        });
        
        let expr = Expr {
            kind: ExprKind::Binary {
                left,
                op: BinOp::Add,
                right,
            },
            span: Span { start: 0, end: 5 },
        };
        
        assert!(matches!(expr.kind, ExprKind::Binary { .. }));
    }
}
```

- [ ] **Step 1.3: Run test to verify it fails**

```bash
cargo test -p ast --lib expr::tests::test_create_literal_expr
```

Expected: Compilation error - Expr, ExprKind, Lit not defined

- [ ] **Step 1.4: Implement expression types**

Add to `crates/ast/src/expr.rs` (before tests):

```rust
use lexer::Span;

/// Expression node with position information
#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    /// Expression kind
    pub kind: ExprKind,
    /// Source position
    pub span: Span,
}

/// Expression variants
#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    /// Literal value
    Lit(Lit),
    
    /// Identifier reference
    Ident(String),
    
    /// Binary operation: left op right
    Binary {
        left: Box<Expr>,
        op: BinOp,
        right: Box<Expr>,
    },
    
    /// Unary operation: op expr
    Unary {
        op: UnOp,
        expr: Box<Expr>,
    },
    
    /// Function call: func(args)
    Call {
        func: Box<Expr>,
        args: Vec<Expr>,
    },
    
    /// Parenthesized expression: (expr)
    Paren(Box<Expr>),
}

/// Literal value
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lit {
    /// Integer literal (preserves original text)
    Int(String),
    /// Float literal (preserves original text)
    Float(String),
    /// Character literal (preserves original text)
    Char(String),
    /// String literal (preserves original text)
    String(String),
    /// Boolean literal
    Bool(bool),
}

/// Binary operators
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    // Arithmetic
    /// Addition: +
    Add,
    /// Subtraction: -
    Sub,
    /// Multiplication: *
    Mul,
    /// Division: /
    Div,
    /// Remainder: %
    Rem,
    
    // Bitwise
    /// Bitwise AND: &
    And,
    /// Bitwise OR: |
    Or,
    /// Bitwise XOR: ^
    Xor,
    /// Left shift: <<
    Shl,
    /// Right shift: >>
    Shr,
    /// AND NOT: &^
    AndNot,
    
    // Comparison
    /// Equal: ==
    Eq,
    /// Not equal: !=
    NotEq,
    /// Less than: <
    Lt,
    /// Less than or equal: <=
    LtEq,
    /// Greater than: >
    Gt,
    /// Greater than or equal: >=
    GtEq,
    
    // Logical
    /// Logical AND: &&
    LogicalAnd,
    /// Logical OR: ||
    LogicalOr,
}

/// Unary operators
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    /// Logical NOT: !
    Not,
    /// Negation: -
    Neg,
    /// Unary plus: +
    Plus,
    /// Bitwise NOT: ^
    BitNot,
}
```

- [ ] **Step 1.5: Run tests to verify they pass**

```bash
cargo test -p ast --lib expr::tests
```

Expected: Both tests pass

- [ ] **Step 1.6: Create lib.rs with module exports**

Create `crates/ast/src/lib.rs`:

```rust
//! Abstract Syntax Tree (AST) nodes for Go language.
//!
//! This crate defines all AST node types used by the parser to represent
//! Go programs in a structured tree format.

#![warn(missing_docs)]
#![warn(clippy::all)]

pub mod expr;

pub use expr::{BinOp, Expr, ExprKind, Lit, UnOp};
```

- [ ] **Step 1.7: Run all ast tests and checks**

```bash
cargo test -p ast
cargo clippy -p ast -- -D clippy::all
cargo fmt -p ast
```

Expected: All pass

- [ ] **Step 1.8: Commit**

```bash
git add crates/ast/
git commit -m "feat(ast): add expression AST nodes

- Define Expr with ExprKind enum (Lit, Ident, Binary, Unary, Call, Paren)
- Add Lit enum for literal values (Int, Float, Char, String, Bool)
- Add BinOp enum for binary operators (arithmetic, bitwise, comparison, logical)
- Add UnOp enum for unary operators (Not, Neg, Plus, BitNot)
- Outer wrapper pattern with Span for position tracking

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

### Task 2: AST Statement and Declaration Nodes

**Files:**
- Create: `crates/ast/src/stmt.rs`
- Create: `crates/ast/src/decl.rs`
- Create: `crates/ast/src/file.rs`
- Modify: `crates/ast/src/lib.rs`

**Interfaces:**
- Consumes: `Expr` from expr.rs, `Span` from lexer
- Produces:
  - `pub struct Stmt { pub kind: StmtKind, pub span: Span }`
  - `pub enum StmtKind { Expr(Expr), Assign { target: String, value: Expr }, ShortVarDecl { name: String, value: Expr }, Return { value: Option<Expr> }, Block { stmts: Vec<Stmt> } }`
  - `pub struct Decl { pub kind: DeclKind, pub span: Span }`
  - `pub enum DeclKind { Func { name: String, params: Vec<Param>, return_ty: Option<Type>, body: Stmt }, Var { name: String, ty: Option<Type>, init: Option<Expr> } }`
  - `pub struct Param { pub name: String, pub ty: Type, pub span: Span }`
  - `pub enum Type { Named(String) }`
  - `pub struct File { pub package: String, pub imports: Vec<Import>, pub decls: Vec<Decl>, pub span: Span }`
  - `pub struct Import { pub path: String, pub span: Span }`

- [ ] **Step 2.1: Write test for Stmt creation**

Create `crates/ast/src/stmt.rs`:

```rust
//! Statement AST nodes for Go language.

use crate::Expr;
use lexer::Span;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ExprKind, Lit};

    #[test]
    fn test_create_assign_stmt() {
        let value = Expr {
            kind: ExprKind::Lit(Lit::Int("42".to_string())),
            span: Span { start: 4, end: 6 },
        };
        
        let stmt = Stmt {
            kind: StmtKind::Assign {
                target: "x".to_string(),
                value,
            },
            span: Span { start: 0, end: 6 },
        };
        
        assert!(matches!(stmt.kind, StmtKind::Assign { .. }));
    }

    #[test]
    fn test_create_return_stmt() {
        let stmt = Stmt {
            kind: StmtKind::Return { value: None },
            span: Span { start: 0, end: 6 },
        };
        
        assert!(matches!(stmt.kind, StmtKind::Return { value: None }));
    }
}
```

- [ ] **Step 2.2: Run test to verify it fails**

```bash
cargo test -p ast --lib stmt::tests::test_create_assign_stmt
```

Expected: Compilation error - Stmt, StmtKind not defined

- [ ] **Step 2.3: Implement statement types**

Add to `crates/ast/src/stmt.rs` (before tests):

```rust
/// Statement node with position information
#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    /// Statement kind
    pub kind: StmtKind,
    /// Source position
    pub span: Span,
}

/// Statement variants
#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    /// Expression statement
    Expr(Expr),
    
    /// Assignment: target = value
    Assign {
        target: String,
        value: Expr,
    },
    
    /// Short variable declaration: name := value
    ShortVarDecl {
        name: String,
        value: Expr,
    },
    
    /// Return statement
    Return {
        value: Option<Expr>,
    },
    
    /// Block statement: { stmts }
    Block {
        stmts: Vec<Stmt>,
    },
}
```

- [ ] **Step 2.4: Write test for Decl creation**

Create `crates/ast/src/decl.rs`:

```rust
//! Declaration AST nodes for Go language.

use crate::{Expr, Stmt};
use lexer::Span;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::StmtKind;

    #[test]
    fn test_create_func_decl() {
        let body = Stmt {
            kind: StmtKind::Block { stmts: vec![] },
            span: Span { start: 10, end: 12 },
        };
        
        let decl = Decl {
            kind: DeclKind::Func {
                name: "main".to_string(),
                params: vec![],
                return_ty: None,
                body,
            },
            span: Span { start: 0, end: 12 },
        };
        
        assert!(matches!(decl.kind, DeclKind::Func { .. }));
    }

    #[test]
    fn test_create_var_decl() {
        let decl = Decl {
            kind: DeclKind::Var {
                name: "x".to_string(),
                ty: Some(Type::Named("int".to_string())),
                init: None,
            },
            span: Span { start: 0, end: 9 },
        };
        
        assert!(matches!(decl.kind, DeclKind::Var { .. }));
    }
}
```

- [ ] **Step 2.5: Run test to verify it fails**

```bash
cargo test -p ast --lib decl::tests::test_create_func_decl
```

Expected: Compilation error - Decl, DeclKind, Type, Param not defined

- [ ] **Step 2.6: Implement declaration types**

Add to `crates/ast/src/decl.rs` (before tests):

```rust
/// Declaration node with position information
#[derive(Debug, Clone, PartialEq)]
pub struct Decl {
    /// Declaration kind
    pub kind: DeclKind,
    /// Source position
    pub span: Span,
}

/// Declaration variants
#[derive(Debug, Clone, PartialEq)]
pub enum DeclKind {
    /// Function declaration
    Func {
        name: String,
        params: Vec<Param>,
        return_ty: Option<Type>,
        body: Stmt,
    },
    
    /// Variable declaration
    Var {
        name: String,
        ty: Option<Type>,
        init: Option<Expr>,
    },
}

/// Function parameter
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Param {
    /// Parameter name
    pub name: String,
    /// Parameter type
    pub ty: Type,
    /// Source position
    pub span: Span,
}

/// Type (Phase 1.2 simplified)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    /// Named type: int, string, bool, etc.
    Named(String),
}
```

- [ ] **Step 2.7: Write test for File creation**

Create `crates/ast/src/file.rs`:

```rust
//! Top-level file AST node for Go language.

use crate::Decl;
use lexer::Span;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_file() {
        let file = File {
            package: "main".to_string(),
            imports: vec![
                Import {
                    path: "fmt".to_string(),
                    span: Span { start: 13, end: 27 },
                },
            ],
            decls: vec![],
            span: Span { start: 0, end: 30 },
        };
        
        assert_eq!(file.package, "main");
        assert_eq!(file.imports.len(), 1);
        assert_eq!(file.imports[0].path, "fmt");
    }
}
```

- [ ] **Step 2.8: Run test to verify it fails**

```bash
cargo test -p ast --lib file::tests::test_create_file
```

Expected: Compilation error - File, Import not defined

- [ ] **Step 2.9: Implement file types**

Add to `crates/ast/src/file.rs` (before tests):

```rust
/// Top-level source file
#[derive(Debug, Clone, PartialEq)]
pub struct File {
    /// Package name
    pub package: String,
    /// Import declarations
    pub imports: Vec<Import>,
    /// Top-level declarations
    pub decls: Vec<Decl>,
    /// Source position
    pub span: Span,
}

/// Import declaration
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Import {
    /// Import path
    pub path: String,
    /// Source position
    pub span: Span,
}
```

- [ ] **Step 2.10: Update lib.rs with all module exports**

Modify `crates/ast/src/lib.rs`:

```rust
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
```

- [ ] **Step 2.11: Run all ast tests and checks**

```bash
cargo test -p ast
cargo clippy -p ast -- -D clippy::all
cargo fmt -p ast
```

Expected: All tests pass (6 total)

- [ ] **Step 2.12: Commit**

```bash
git add crates/ast/
git commit -m "feat(ast): add statement, declaration, and file nodes

- Add Stmt with StmtKind enum (Expr, Assign, ShortVarDecl, Return, Block)
- Add Decl with DeclKind enum (Func, Var)
- Add Param for function parameters
- Add Type enum (Named) for Phase 1.2 simplified types
- Add File for top-level source file structure
- Add Import for import declarations
- Complete AST node definitions for Phase 1.2

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

### Task 3: Parser Infrastructure and Error Handling

**Files:**
- Create: `crates/parser/src/lib.rs`
- Create: `crates/parser/src/error.rs`
- Create: `crates/parser/src/parser.rs`
- Modify: `crates/parser/Cargo.toml`

**Interfaces:**
- Consumes: `Lexer`, `Token`, `TokenKind`, `Span` from lexer; all AST types from ast
- Produces:
  - `pub struct Parser<'src> { lexer: Peekable<Lexer<'src>>, current: Token, errors: Vec<ParseError> }`
  - `pub struct ParseError { pub span: Span, pub kind: ParseErrorKind }`
  - `pub enum ParseErrorKind { UnexpectedToken { expected: Vec<TokenKind>, found: TokenKind }, UnexpectedEof, InvalidExpression, InvalidStatement, InvalidDeclaration, Custom(String) }`
  - `impl Parser { pub fn new(source: &'src str) -> Self, fn bump(&mut self) -> Token, fn check(&self, kind: TokenKind) -> bool, fn eat(&mut self, kind: TokenKind) -> bool, fn expect(&mut self, kind: TokenKind) -> Result<Token, ()>, fn peek(&mut self) -> Option<&Token>, fn error(&mut self, kind: ParseErrorKind), fn synchronize(&mut self), fn is_at_sync_point(&self) -> bool, pub fn errors(&self) -> &[ParseError] }`

- [ ] **Step 3.1: Add dependencies to parser/Cargo.toml**

```toml
[package]
name = "parser"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true

[dependencies]
ast = { path = "../ast" }
lexer = { path = "../lexer" }
```

- [ ] **Step 3.2: Write test for ParseError**

Create `crates/parser/src/error.rs`:

```rust
//! Parser error types and error recovery.

use lexer::{Span, TokenKind};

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
```

- [ ] **Step 3.3: Run test to verify it fails**

```bash
cargo test -p parser --lib error::tests::test_create_parse_error
```

Expected: Compilation error - ParseError, ParseErrorKind not defined

- [ ] **Step 3.4: Implement error types**

Add to `crates/parser/src/error.rs` (before tests):

```rust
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
```

- [ ] **Step 3.5: Write test for Parser creation**

Create `crates/parser/src/parser.rs`:

```rust
//! Parser core structure and token consumption.

use crate::error::{ParseError, ParseErrorKind};
use lexer::{Lexer, Span, Token, TokenKind};
use std::iter::Peekable;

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
```

- [ ] **Step 3.6: Run test to verify it fails**

```bash
cargo test -p parser --lib parser::tests::test_create_parser
```

Expected: Compilation error - Parser not defined

- [ ] **Step 3.7: Implement Parser structure and token consumption**

Add to `crates/parser/src/parser.rs` (before tests):

```rust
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
        let prev = std::mem::replace(&mut self.current, Token {
            kind: TokenKind::Eof,
            span: Span { start: self.current.span.end, end: self.current.span.end },
            literal: None,
        });
        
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
```

- [ ] **Step 3.8: Create lib.rs with public API**

Create `crates/parser/src/lib.rs`:

```rust
//! Go language parser.
//!
//! Consumes token stream from lexer and builds an Abstract Syntax Tree (AST).

#![warn(missing_docs)]
#![warn(clippy::all)]

pub mod error;
pub mod parser;

pub use error::{ParseError, ParseErrorKind};
pub use parser::Parser;
```

- [ ] **Step 3.9: Run all parser tests and checks**

```bash
cargo test -p parser
cargo clippy -p parser -- -D clippy::all
cargo fmt -p parser
```

Expected: All 5 tests pass

- [ ] **Step 3.10: Commit**

```bash
git add crates/parser/
git commit -m "feat(parser): add parser infrastructure and error handling

- Parser struct with token consumption methods (bump, check, eat, expect, peek)
- ParseError and ParseErrorKind for error reporting
- Error recovery with synchronize() to sync points (;, }, keywords)
- Peekable lexer for lookahead support
- Foundation for recursive descent parsing

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

### Task 4: Expression Parsing with Pratt Parsing

**Files:**
- Create: `crates/parser/src/expr.rs`
- Modify: `crates/parser/src/lib.rs`
- Modify: `crates/parser/src/parser.rs`

**Interfaces:**
- Consumes: `Parser` methods (bump, check, eat, expect, error), `Expr`, `ExprKind`, `Lit`, `BinOp`, `UnOp` from ast
- Produces:
  - `impl Parser { pub fn parse_expr(&mut self) -> Result<Expr, ()>, fn parse_expr_with_bp(&mut self, min_bp: u8) -> Result<Expr, ()>, fn parse_prefix_expr(&mut self) -> Result<Expr, ()>, fn parse_literal(&mut self) -> Result<Expr, ()>, fn parse_call_expr(&mut self, name: String, start: usize) -> Result<Expr, ()> }`
  - `fn infix_binding_power(op: BinOp) -> (u8, u8)`
  - `const PREFIX_BP: u8 = 11`

- [ ] **Step 4.1: Write test for literal parsing**

Create `crates/parser/src/expr.rs`:

```rust
//! Expression parsing using Pratt parsing for operator precedence.

use crate::error::ParseErrorKind;
use crate::parser::Parser;
use ast::{BinOp, Expr, ExprKind, Lit, UnOp};
use lexer::{Span, TokenKind};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Parser;

    #[test]
    fn test_parse_int_literal() {
        let source = "42";
        let mut parser = Parser::new(source);
        let expr = parser.parse_expr().unwrap();
        
        assert!(matches!(expr.kind, ExprKind::Lit(Lit::Int(_))));
        if let ExprKind::Lit(Lit::Int(val)) = &expr.kind {
            assert_eq!(val, "42");
        }
        assert_eq!(parser.errors().len(), 0);
    }

    #[test]
    fn test_parse_string_literal() {
        let source = r#""hello""#;
        let mut parser = Parser::new(source);
        let expr = parser.parse_expr().unwrap();
        
        assert!(matches!(expr.kind, ExprKind::Lit(Lit::String(_))));
    }

    #[test]
    fn test_parse_bool_literal() {
        let source = "true";
        let mut parser = Parser::new(source);
        let expr = parser.parse_expr().unwrap();
        
        assert!(matches!(expr.kind, ExprKind::Lit(Lit::Bool(true))));
    }

    #[test]
    fn test_parse_identifier() {
        let source = "myVar";
        let mut parser = Parser::new(source);
        let expr = parser.parse_expr().unwrap();
        
        if let ExprKind::Ident(name) = &expr.kind {
            assert_eq!(name, "myVar");
        } else {
            panic!("Expected identifier");
        }
    }
}
```

- [ ] **Step 4.2: Run test to verify it fails**

```bash
cargo test -p parser --lib expr::tests::test_parse_int_literal
```

Expected: Compilation error - parse_expr not defined

- [ ] **Step 4.3: Implement literal and identifier parsing**

Add to `crates/parser/src/expr.rs` (before tests):

```rust
impl<'src> Parser<'src> {
    /// Parse a literal expression
    fn parse_literal(&mut self) -> Result<Expr, ()> {
        let start = self.current.span.start;
        let kind = match self.current.kind {
            TokenKind::IntLit => {
                let val = self.current.literal.clone().unwrap_or_else(|| "0".to_string());
                ExprKind::Lit(Lit::Int(val))
            }
            TokenKind::FloatLit => {
                let val = self.current.literal.clone().unwrap_or_else(|| "0.0".to_string());
                ExprKind::Lit(Lit::Float(val))
            }
            TokenKind::CharLit => {
                let val = self.current.literal.clone().unwrap_or_else(|| "'a'".to_string());
                ExprKind::Lit(Lit::Char(val))
            }
            TokenKind::StringLit => {
                let val = self.current.literal.clone().unwrap_or_else(|| "\"\"".to_string());
                ExprKind::Lit(Lit::String(val))
            }
            TokenKind::Ident => {
                let name = self.current.literal.clone().unwrap();
                // Check for boolean literals
                match name.as_str() {
                    "true" => ExprKind::Lit(Lit::Bool(true)),
                    "false" => ExprKind::Lit(Lit::Bool(false)),
                    _ => {
                        let end = self.current.span.end;
                        self.bump();
                        return Ok(Expr {
                            kind: ExprKind::Ident(name),
                            span: Span { start, end },
                        });
                    }
                }
            }
            _ => {
                self.error(ParseErrorKind::InvalidExpression);
                return Err(());
            }
        };
        
        let end = self.current.span.end;
        self.bump();
        Ok(Expr {
            kind,
            span: Span { start, end },
        })
    }

    /// Parse expression (public entry point)
    pub fn parse_expr(&mut self) -> Result<Expr, ()> {
        self.parse_expr_with_bp(0)
    }
}
```

- [ ] **Step 4.4: Run literal tests**

```bash
cargo test -p parser --lib expr::tests::test_parse_int_literal
cargo test -p parser --lib expr::tests::test_parse_bool_literal
cargo test -p parser --lib expr::tests::test_parse_identifier
```

Expected: All pass

- [ ] **Step 4.5: Write test for binary expressions**

Add to `crates/parser/src/expr.rs` tests:

```rust
#[test]
fn test_parse_binary_add() {
    let source = "1 + 2";
    let mut parser = Parser::new(source);
    let expr = parser.parse_expr().unwrap();
    
    if let ExprKind::Binary { left, op, right } = expr.kind {
        assert!(matches!(left.kind, ExprKind::Lit(Lit::Int(_))));
        assert!(matches!(op, BinOp::Add));
        assert!(matches!(right.kind, ExprKind::Lit(Lit::Int(_))));
    } else {
        panic!("Expected binary expression");
    }
}

#[test]
fn test_operator_precedence() {
    let source = "1 + 2 * 3";
    let mut parser = Parser::new(source);
    let expr = parser.parse_expr().unwrap();
    
    // Should parse as: 1 + (2 * 3)
    if let ExprKind::Binary { left, op: BinOp::Add, right } = expr.kind {
        assert!(matches!(left.kind, ExprKind::Lit(_)));
        // Right should be multiplication
        assert!(matches!(right.kind, ExprKind::Binary { op: BinOp::Mul, .. }));
    } else {
        panic!("Incorrect operator precedence");
    }
}

#[test]
fn test_unary_expression() {
    let source = "-42";
    let mut parser = Parser::new(source);
    let expr = parser.parse_expr().unwrap();
    
    if let ExprKind::Unary { op, expr } = expr.kind {
        assert!(matches!(op, UnOp::Neg));
        assert!(matches!(expr.kind, ExprKind::Lit(_)));
    } else {
        panic!("Expected unary expression");
    }
}

#[test]
fn test_parenthesized_expression() {
    let source = "(1 + 2)";
    let mut parser = Parser::new(source);
    let expr = parser.parse_expr().unwrap();
    
    if let ExprKind::Paren(inner) = expr.kind {
        assert!(matches!(inner.kind, ExprKind::Binary { op: BinOp::Add, .. }));
    } else {
        panic!("Expected parenthesized expression");
    }
}
```

- [ ] **Step 4.6: Run tests to verify they fail**

```bash
cargo test -p parser --lib expr::tests::test_parse_binary_add
```

Expected: Test fails - parse_expr_with_bp not defined

- [ ] **Step 4.7: Implement Pratt parsing with operator precedence**

Add to `crates/parser/src/expr.rs` after parse_literal:

```rust
/// Operator binding power (precedence)
const PREFIX_BP: u8 = 11;

/// Get infix binding power for binary operator
fn infix_binding_power(op: BinOp) -> (u8, u8) {
    match op {
        BinOp::LogicalOr => (1, 2),
        BinOp::LogicalAnd => (3, 4),
        BinOp::Eq | BinOp::NotEq | BinOp::Lt | BinOp::LtEq | BinOp::Gt | BinOp::GtEq => (5, 6),
        BinOp::Add | BinOp::Sub | BinOp::Or | BinOp::Xor => (7, 8),
        BinOp::Mul | BinOp::Div | BinOp::Rem | BinOp::Shl | BinOp::Shr | BinOp::And | BinOp::AndNot => (9, 10),
    }
}

impl<'src> Parser<'src> {
    /// Parse expression with minimum binding power (Pratt parsing)
    fn parse_expr_with_bp(&mut self, min_bp: u8) -> Result<Expr, ()> {
        let start = self.current.span.start;
        
        // Parse prefix expression
        let mut lhs = self.parse_prefix_expr()?;
        
        // Parse infix expressions
        loop {
            // Try to parse binary operator
            let op = match self.current.kind {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                TokenKind::Percent => BinOp::Rem,
                TokenKind::And => BinOp::And,
                TokenKind::Or => BinOp::Or,
                TokenKind::Caret => BinOp::Xor,
                TokenKind::Shl => BinOp::Shl,
                TokenKind::Shr => BinOp::Shr,
                TokenKind::AndNot => BinOp::AndNot,
                TokenKind::Eq => BinOp::Eq,
                TokenKind::NotEq => BinOp::NotEq,
                TokenKind::Lt => BinOp::Lt,
                TokenKind::LtEq => BinOp::LtEq,
                TokenKind::Gt => BinOp::Gt,
                TokenKind::GtEq => BinOp::GtEq,
                TokenKind::AndAnd => BinOp::LogicalAnd,
                TokenKind::OrOr => BinOp::LogicalOr,
                _ => break,
            };
            
            let (left_bp, right_bp) = infix_binding_power(op);
            if left_bp < min_bp {
                break;
            }
            
            self.bump(); // Consume operator
            let rhs = self.parse_expr_with_bp(right_bp)?;
            
            let span = Span { start, end: rhs.span.end };
            lhs = Expr {
                kind: ExprKind::Binary {
                    left: Box::new(lhs),
                    op,
                    right: Box::new(rhs),
                },
                span,
            };
        }
        
        Ok(lhs)
    }
    
    /// Parse prefix expression (literals, identifiers, unary ops, parens, calls)
    fn parse_prefix_expr(&mut self) -> Result<Expr, ()> {
        let start = self.current.span.start;
        
        match self.current.kind {
            // Literals
            TokenKind::IntLit | TokenKind::FloatLit | TokenKind::StringLit | TokenKind::CharLit => {
                self.parse_literal()
            }
            
            // Identifier or function call
            TokenKind::Ident => {
                let name = self.current.literal.clone().unwrap();
                
                // Check for boolean literals
                if name == "true" || name == "false" {
                    return self.parse_literal();
                }
                
                let span = self.current.span;
                self.bump();
                
                // Check for function call
                if self.check(TokenKind::LParen) {
                    self.parse_call_expr(name, start)
                } else {
                    Ok(Expr {
                        kind: ExprKind::Ident(name),
                        span,
                    })
                }
            }
            
            // Parenthesized expression
            TokenKind::LParen => {
                self.bump();
                let inner = self.parse_expr()?;
                self.expect(TokenKind::RParen)?;
                let end = self.current.span.start;
                Ok(Expr {
                    kind: ExprKind::Paren(Box::new(inner)),
                    span: Span { start, end },
                })
            }
            
            // Unary operators
            TokenKind::Not | TokenKind::Minus | TokenKind::Plus | TokenKind::Caret => {
                let op = match self.current.kind {
                    TokenKind::Not => UnOp::Not,
                    TokenKind::Minus => UnOp::Neg,
                    TokenKind::Plus => UnOp::Plus,
                    TokenKind::Caret => UnOp::BitNot,
                    _ => unreachable!(),
                };
                self.bump();
                
                let expr = self.parse_expr_with_bp(PREFIX_BP)?;
                let end = expr.span.end;
                Ok(Expr {
                    kind: ExprKind::Unary {
                        op,
                        expr: Box::new(expr),
                    },
                    span: Span { start, end },
                })
            }
            
            _ => {
                self.error(ParseErrorKind::InvalidExpression);
                Err(())
            }
        }
    }
    
    /// Parse function call expression
    fn parse_call_expr(&mut self, name: String, start: usize) -> Result<Expr, ()> {
        self.expect(TokenKind::LParen)?;
        
        let mut args = Vec::new();
        while !self.check(TokenKind::RParen) && !self.check(TokenKind::Eof) {
            args.push(self.parse_expr()?);
            
            if !self.eat(TokenKind::Comma) {
                break;
            }
        }
        
        self.expect(TokenKind::RParen)?;
        let end = self.current.span.start;
        
        let func = Box::new(Expr {
            kind: ExprKind::Ident(name),
            span: Span { start, end: start },
        });
        
        Ok(Expr {
            kind: ExprKind::Call { func, args },
            span: Span { start, end },
        })
    }
}
```

- [ ] **Step 4.8: Run all expression tests**

```bash
cargo test -p parser --lib expr::tests
```

Expected: All expression tests pass (8 tests)

- [ ] **Step 4.9: Write test for function call**

Add to `crates/parser/src/expr.rs` tests:

```rust
#[test]
fn test_parse_function_call() {
    let source = "println(42)";
    let mut parser = Parser::new(source);
    let expr = parser.parse_expr().unwrap();
    
    if let ExprKind::Call { func, args } = expr.kind {
        assert!(matches!(func.kind, ExprKind::Ident(_)));
        assert_eq!(args.len(), 1);
    } else {
        panic!("Expected function call");
    }
}

#[test]
fn test_parse_function_call_multiple_args() {
    let source = "add(1, 2, 3)";
    let mut parser = Parser::new(source);
    let expr = parser.parse_expr().unwrap();
    
    if let ExprKind::Call { args, .. } = expr.kind {
        assert_eq!(args.len(), 3);
    } else {
        panic!("Expected function call");
    }
}
```

- [ ] **Step 4.10: Run function call tests**

```bash
cargo test -p parser --lib expr::tests::test_parse_function_call
```

Expected: Both tests pass

- [ ] **Step 4.11: Update lib.rs to include expr module**

Modify `crates/parser/src/lib.rs`:

```rust
//! Go language parser.
//!
//! Consumes token stream from lexer and builds an Abstract Syntax Tree (AST).

#![warn(missing_docs)]
#![warn(clippy::all)]

pub mod error;
mod expr;
pub mod parser;

pub use error::{ParseError, ParseErrorKind};
pub use parser::Parser;
```

- [ ] **Step 4.12: Run all parser tests and checks**

```bash
cargo test -p parser
cargo clippy -p parser -- -D clippy::all
cargo fmt -p parser
```

Expected: All tests pass (15 total)

- [ ] **Step 4.13: Commit**

```bash
git add crates/parser/
git commit -m "feat(parser): add expression parsing with Pratt parsing

- Implement parse_expr() with Pratt parsing for operator precedence
- Support literals (int, float, char, string, bool)
- Support identifiers and binary expressions (all operators)
- Support unary expressions (!, -, +, ^)
- Support function calls with argument lists
- Support parenthesized expressions
- Correct operator precedence via binding power
- 10 expression tests covering all features

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

### Task 5: Statement Parsing

**Files:**
- Create: `crates/parser/src/stmt.rs`
- Modify: `crates/parser/src/lib.rs`

**Interfaces:**
- Consumes: `Parser` methods, `parse_expr()`, `Stmt`, `StmtKind` from ast
- Produces:
  - `impl Parser { pub fn parse_stmt(&mut self) -> Result<Stmt, ()>, fn parse_simple_stmt(&mut self) -> Result<Stmt, ()>, fn parse_block_stmt(&mut self) -> Result<Stmt, ()> }`

- [ ] **Step 5.1: Write test for return statement**

Create `crates/parser/src/stmt.rs`:

```rust
//! Statement parsing.

use crate::error::ParseErrorKind;
use crate::parser::Parser;
use ast::{Stmt, StmtKind};
use lexer::{Span, TokenKind};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Parser;

    #[test]
    fn test_parse_return_stmt() {
        let source = "return 42;";
        let mut parser = Parser::new(source);
        let stmt = parser.parse_stmt().unwrap();
        
        assert!(matches!(stmt.kind, StmtKind::Return { value: Some(_) }));
        assert_eq!(parser.errors().len(), 0);
    }

    #[test]
    fn test_parse_return_no_value() {
        let source = "return;";
        let mut parser = Parser::new(source);
        let stmt = parser.parse_stmt().unwrap();
        
        assert!(matches!(stmt.kind, StmtKind::Return { value: None }));
    }

    #[test]
    fn test_parse_assignment() {
        let source = "x = 42;";
        let mut parser = Parser::new(source);
        let stmt = parser.parse_stmt().unwrap();
        
        if let StmtKind::Assign { target, .. } = &stmt.kind {
            assert_eq!(target, "x");
        } else {
            panic!("Expected assignment");
        }
    }

    #[test]
    fn test_parse_short_var_decl() {
        let source = "x := 42;";
        let mut parser = Parser::new(source);
        let stmt = parser.parse_stmt().unwrap();
        
        if let StmtKind::ShortVarDecl { name, .. } = &stmt.kind {
            assert_eq!(name, "x");
        } else {
            panic!("Expected short var decl");
        }
    }

    #[test]
    fn test_parse_block_stmt() {
        let source = "{ x := 1; return x; }";
        let mut parser = Parser::new(source);
        let stmt = parser.parse_stmt().unwrap();
        
        if let StmtKind::Block { stmts } = stmt.kind {
            assert_eq!(stmts.len(), 2);
        } else {
            panic!("Expected block statement");
        }
    }

    #[test]
    fn test_parse_expr_stmt() {
        let source = "println(42);";
        let mut parser = Parser::new(source);
        let stmt = parser.parse_stmt().unwrap();
        
        assert!(matches!(stmt.kind, StmtKind::Expr(_)));
    }
}
```

- [ ] **Step 5.2: Run test to verify it fails**

```bash
cargo test -p parser --lib stmt::tests::test_parse_return_stmt
```

Expected: Compilation error - parse_stmt not defined

- [ ] **Step 5.3: Implement statement parsing**

Add to `crates/parser/src/stmt.rs` (before tests):

```rust
impl<'src> Parser<'src> {
    /// Parse a statement
    pub fn parse_stmt(&mut self) -> Result<Stmt, ()> {
        let start = self.current.span.start;
        
        match self.current.kind {
            // Return statement
            TokenKind::Return => {
                self.bump();
                let value = if self.check(TokenKind::Semicolon) || self.check(TokenKind::RBrace) {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                self.eat(TokenKind::Semicolon);
                
                let end = self.current.span.start;
                Ok(Stmt {
                    kind: StmtKind::Return { value },
                    span: Span { start, end },
                })
            }
            
            // Block statement
            TokenKind::LBrace => self.parse_block_stmt(),
            
            // Simple statement (expr, assign, short decl)
            _ => self.parse_simple_stmt(),
        }
    }
    
    /// Parse simple statement (assignment, short decl, or expression)
    fn parse_simple_stmt(&mut self) -> Result<Stmt, ()> {
        let start = self.current.span.start;
        
        // Must start with identifier for assign/short decl
        if !self.check(TokenKind::Ident) {
            // Pure expression statement
            let expr = self.parse_expr()?;
            self.eat(TokenKind::Semicolon);
            let end = expr.span.end;
            return Ok(Stmt {
                kind: StmtKind::Expr(expr),
                span: Span { start, end },
            });
        }
        
        // Save identifier name and position
        let name = self.current.literal.clone().unwrap();
        let ident_span = self.current.span;
        self.bump();
        
        // Determine statement type by next token
        match self.current.kind {
            // Short variable declaration: x := expr
            TokenKind::Define => {
                self.bump();
                let value = self.parse_expr()?;
                self.eat(TokenKind::Semicolon);
                let end = value.span.end;
                Ok(Stmt {
                    kind: StmtKind::ShortVarDecl { name, value },
                    span: Span { start, end },
                })
            }
            
            // Assignment: x = expr
            TokenKind::Assign => {
                self.bump();
                let value = self.parse_expr()?;
                self.eat(TokenKind::Semicolon);
                let end = value.span.end;
                Ok(Stmt {
                    kind: StmtKind::Assign {
                        target: name,
                        value,
                    },
                    span: Span { start, end },
                })
            }
            
            // Function call: f(...)
            TokenKind::LParen => {
                let call_expr = self.parse_call_expr(name, start)?;
                self.eat(TokenKind::Semicolon);
                let end = call_expr.span.end;
                Ok(Stmt {
                    kind: StmtKind::Expr(call_expr),
                    span: Span { start, end },
                })
            }
            
            // Just identifier as expression
            _ => {
                self.eat(TokenKind::Semicolon);
                Ok(Stmt {
                    kind: StmtKind::Expr(ast::Expr {
                        kind: ast::ExprKind::Ident(name),
                        span: ident_span,
                    }),
                    span: Span { start, end: ident_span.end },
                })
            }
        }
    }
    
    /// Parse block statement: { stmts }
    fn parse_block_stmt(&mut self) -> Result<Stmt, ()> {
        let start = self.current.span.start;
        self.expect(TokenKind::LBrace)?;
        
        let mut stmts = Vec::new();
        while !self.check(TokenKind::RBrace) && !self.check(TokenKind::Eof) {
            match self.parse_stmt() {
                Ok(stmt) => stmts.push(stmt),
                Err(_) => self.synchronize(),
            }
        }
        
        let end = self.current.span.end;
        self.expect(TokenKind::RBrace)?;
        
        Ok(Stmt {
            kind: StmtKind::Block { stmts },
            span: Span { start, end },
        })
    }
}
```

- [ ] **Step 5.4: Run all statement tests**

```bash
cargo test -p parser --lib stmt::tests
```

Expected: All 6 statement tests pass

- [ ] **Step 5.5: Update lib.rs to include stmt module**

Modify `crates/parser/src/lib.rs`:

```rust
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
```

- [ ] **Step 5.6: Run all parser tests and checks**

```bash
cargo test -p parser
cargo clippy -p parser -- -D clippy::all
cargo fmt -p parser
```

Expected: All tests pass (21 total)

- [ ] **Step 5.7: Commit**

```bash
git add crates/parser/
git commit -m "feat(parser): add statement parsing

- Implement parse_stmt() with statement dispatch
- Support return statements (with/without value)
- Support assignment statements (x = expr)
- Support short variable declarations (x := expr)
- Support expression statements (function calls)
- Support block statements ({ stmts })
- Error recovery in block parsing
- 6 statement tests covering all types

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

### Task 6: Declaration and File Parsing

**Files:**
- Create: `crates/parser/src/decl.rs`
- Modify: `crates/parser/src/lib.rs`
- Modify: `crates/parser/src/parser.rs`

**Interfaces:**
- Consumes: `Parser` methods, `parse_stmt()`, `Decl`, `DeclKind`, `Param`, `Type`, `File`, `Import` from ast
- Produces:
  - `impl Parser { pub fn parse_file(&mut self) -> File, fn parse_decl(&mut self) -> Result<Decl, ()>, fn parse_func_decl(&mut self) -> Result<Decl, ()>, fn parse_var_decl(&mut self) -> Result<Decl, ()>, fn parse_param_list(&mut self) -> Result<Vec<Param>, ()> }`

- [ ] **Step 6.1: Write test for function declaration**

Create `crates/parser/src/decl.rs`:

```rust
//! Declaration and top-level file parsing.

use crate::error::ParseErrorKind;
use crate::parser::Parser;
use ast::{Decl, DeclKind, File, Import, Param, Type};
use lexer::{Span, TokenKind};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Parser;

    #[test]
    fn test_parse_func_decl_no_params() {
        let source = "func main() { return; }";
        let mut parser = Parser::new(source);
        let decl = parser.parse_decl().unwrap();
        
        if let DeclKind::Func { name, params, return_ty, .. } = &decl.kind {
            assert_eq!(name, "main");
            assert_eq!(params.len(), 0);
            assert!(return_ty.is_none());
        } else {
            panic!("Expected function declaration");
        }
        assert_eq!(parser.errors().len(), 0);
    }

    #[test]
    fn test_parse_func_decl_with_params() {
        let source = "func add(a int, b int) int { return a + b; }";
        let mut parser = Parser::new(source);
        let decl = parser.parse_decl().unwrap();
        
        if let DeclKind::Func { name, params, return_ty, .. } = &decl.kind {
            assert_eq!(name, "add");
            assert_eq!(params.len(), 2);
            assert!(return_ty.is_some());
        } else {
            panic!("Expected function declaration");
        }
    }

    #[test]
    fn test_parse_var_decl() {
        let source = "var x int = 42;";
        let mut parser = Parser::new(source);
        let decl = parser.parse_decl().unwrap();
        
        if let DeclKind::Var { name, ty, init } = &decl.kind {
            assert_eq!(name, "x");
            assert!(ty.is_some());
            assert!(init.is_some());
        } else {
            panic!("Expected variable declaration");
        }
    }

    #[test]
    fn test_parse_file_hello_world() {
        let source = r#"
package main
import "fmt"

func main() {
    println("Hello, World!");
}
"#;
        let mut parser = Parser::new(source);
        let file = parser.parse_file();
        
        assert_eq!(file.package, "main");
        assert_eq!(file.imports.len(), 1);
        assert_eq!(file.imports[0].path, "\"fmt\"");
        assert_eq!(file.decls.len(), 1);
        assert_eq!(parser.errors().len(), 0);
    }
}
```

- [ ] **Step 6.2: Run test to verify it fails**

```bash
cargo test -p parser --lib decl::tests::test_parse_func_decl_no_params
```

Expected: Compilation error - parse_decl not defined

- [ ] **Step 6.3: Implement function declaration parsing**

Add to `crates/parser/src/decl.rs` (before tests):

```rust
impl<'src> Parser<'src> {
    /// Parse a declaration (function or variable)
    pub fn parse_decl(&mut self) -> Result<Decl, ()> {
        match self.current.kind {
            TokenKind::Func => self.parse_func_decl(),
            TokenKind::Var => self.parse_var_decl(),
            _ => {
                self.error(ParseErrorKind::InvalidDeclaration);
                Err(())
            }
        }
    }
    
    /// Parse function declaration
    fn parse_func_decl(&mut self) -> Result<Decl, ()> {
        let start = self.current.span.start;
        self.expect(TokenKind::Func)?;
        
        // Function name
        let name = self.expect(TokenKind::Ident)?.literal.unwrap();
        
        // Parameter list
        self.expect(TokenKind::LParen)?;
        let params = self.parse_param_list()?;
        self.expect(TokenKind::RParen)?;
        
        // Return type (optional)
        let return_ty = if self.check(TokenKind::Ident) {
            Some(Type::Named(self.bump().literal.unwrap()))
        } else {
            None
        };
        
        // Function body
        let body = self.parse_block_stmt()?;
        let end = body.span.end;
        
        Ok(Decl {
            kind: DeclKind::Func {
                name,
                params,
                return_ty,
                body,
            },
            span: Span { start, end },
        })
    }
    
    /// Parse parameter list
    fn parse_param_list(&mut self) -> Result<Vec<Param>, ()> {
        let mut params = Vec::new();
        
        while !self.check(TokenKind::RParen) && !self.check(TokenKind::Eof) {
            let start = self.current.span.start;
            let name = self.expect(TokenKind::Ident)?.literal.unwrap();
            let ty_name = self.expect(TokenKind::Ident)?.literal.unwrap();
            let end = self.current.span.start;
            
            params.push(Param {
                name,
                ty: Type::Named(ty_name),
                span: Span { start, end },
            });
            
            if !self.eat(TokenKind::Comma) {
                break;
            }
        }
        
        Ok(params)
    }
    
    /// Parse variable declaration
    fn parse_var_decl(&mut self) -> Result<Decl, ()> {
        let start = self.current.span.start;
        self.expect(TokenKind::Var)?;
        
        let name = self.expect(TokenKind::Ident)?.literal.unwrap();
        
        // Type (optional)
        let ty = if self.check(TokenKind::Ident) {
            Some(Type::Named(self.bump().literal.unwrap()))
        } else {
            None
        };
        
        // Initializer (optional)
        let init = if self.eat(TokenKind::Assign) {
            Some(self.parse_expr()?)
        } else {
            None
        };
        
        self.eat(TokenKind::Semicolon);
        let end = self.current.span.start;
        
        Ok(Decl {
            kind: DeclKind::Var { name, ty, init },
            span: Span { start, end },
        })
    }
}
```

- [ ] **Step 6.4: Run declaration tests**

```bash
cargo test -p parser --lib decl::tests::test_parse_func_decl_no_params
cargo test -p parser --lib decl::tests::test_parse_var_decl
```

Expected: Tests pass

- [ ] **Step 6.5: Implement file parsing**

Add to `crates/parser/src/decl.rs` after parse_var_decl:

```rust
impl<'src> Parser<'src> {
    /// Parse entire source file
    pub fn parse_file(&mut self) -> File {
        let start = self.current.span.start;
        
        // Package declaration
        self.expect(TokenKind::Package).ok();
        let package = if self.check(TokenKind::Ident) {
            self.bump().literal.unwrap()
        } else {
            "main".to_string()
        };
        self.eat(TokenKind::Semicolon);
        
        // Import declarations
        let mut imports = Vec::new();
        while self.check(TokenKind::Import) {
            let import_start = self.current.span.start;
            self.bump();
            
            if self.check(TokenKind::StringLit) {
                let path = self.bump().literal.unwrap();
                let import_end = self.current.span.start;
                imports.push(Import {
                    path,
                    span: Span { start: import_start, end: import_end },
                });
            }
            self.eat(TokenKind::Semicolon);
        }
        
        // Declarations
        let mut decls = Vec::new();
        while !self.check(TokenKind::Eof) {
            match self.parse_decl() {
                Ok(decl) => decls.push(decl),
                Err(_) => self.synchronize(),
            }
        }
        
        let end = self.current.span.end;
        
        File {
            package,
            imports,
            decls,
            span: Span { start, end },
        }
    }
}
```

- [ ] **Step 6.6: Run file parsing test**

```bash
cargo test -p parser --lib decl::tests::test_parse_file_hello_world
```

Expected: Test passes

- [ ] **Step 6.7: Update lib.rs to include decl module and export parse_file**

Modify `crates/parser/src/lib.rs`:

```rust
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
```

- [ ] **Step 6.8: Run all parser tests and checks**

```bash
cargo test -p parser
cargo clippy -p parser -- -D clippy::all
cargo fmt -p parser
```

Expected: All tests pass (25 total), clippy clean

- [ ] **Step 6.9: Test the doctest**

```bash
cargo test -p parser --doc
```

Expected: Doctest passes

- [ ] **Step 6.10: Run full workspace tests**

```bash
cargo test --all
```

Expected: All crates pass (ast + parser + lexer)

- [ ] **Step 6.11: Commit**

```bash
git add crates/parser/
git commit -m "feat(parser): add declaration and file parsing

- Implement parse_decl() for functions and variables
- Function declarations with parameters and return types
- Variable declarations with optional type and initializer
- parse_file() for complete source file parsing
- Package and import declaration handling
- Error recovery in top-level parsing
- 4 declaration/file tests
- Complete Phase 1.2 parser implementation
- Example in crate documentation

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

## Implementation Complete - Self-Review Checklist

**Spec Coverage:**
- [x] All expression types (literals, identifiers, binary, unary, call, paren)
- [x] All statement types (expr, assign, short decl, return, block)
- [x] Function declarations (with params and return type)
- [x] Variable declarations
- [x] Package and import declarations
- [x] File parsing
- [x] Pratt parsing for operator precedence
- [x] Error recovery (panic mode with synchronization)
- [x] Comprehensive tests (25+ tests)

**No Placeholders:**
- [x] All code blocks complete
- [x] All test assertions specific
- [x] All error messages descriptive
- [x] No "TBD" or "TODO" markers

**Type Consistency:**
- [x] Expr, ExprKind used consistently
- [x] Stmt, StmtKind used consistently
- [x] Decl, DeclKind used consistently
- [x] Parser methods match across tasks
- [x] All types defined before use

---

## Plan Complete

Plan saved to: `docs/superpowers/plans/2026-08-16-parser-implementation.md`

**Total effort:** 6 tasks, ~100 steps, estimated 6-10 days

**Execution Options:**

**1. Subagent-Driven (recommended)** - Fresh subagent per task with review between tasks
- Each task executed by a separate agent
- Review and approval between tasks
- Fast iteration with built-in checkpoints

**2. Inline Execution** - Execute all tasks in this session using executing-plans
- Batch execution with periodic checkpoints
- Good for when you want to observe the full process

Which execution approach would you like to use?

