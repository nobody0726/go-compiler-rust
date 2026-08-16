//! Declaration AST nodes for Go language.

use crate::{Expr, Stmt};
use lexer::Span;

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
