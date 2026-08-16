//! Expression AST nodes for Go language.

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
    Unary { op: UnOp, expr: Box<Expr> },

    /// Function call: func(args)
    Call { func: Box<Expr>, args: Vec<Expr> },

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
