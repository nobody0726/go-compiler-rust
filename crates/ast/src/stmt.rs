//! Statement AST nodes for Go language.

use crate::Expr;
use lexer::Span;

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
    Assign { target: String, value: Expr },

    /// Short variable declaration: name := value
    ShortVarDecl { name: String, value: Expr },

    /// Return statement
    Return { value: Option<Expr> },

    /// Block statement: { stmts }
    Block { stmts: Vec<Stmt> },
}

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
