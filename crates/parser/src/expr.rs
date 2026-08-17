//! Expression parsing using Pratt parsing for operator precedence.

use crate::error::ParseErrorKind;
use crate::parser::Parser;
use ast::{BinOp, Expr, ExprKind, Lit, UnOp};
use lexer::{Span, TokenKind};

/// Operator binding power (precedence)
const PREFIX_BP: u8 = 11;

/// Get infix binding power for binary operator
fn infix_binding_power(op: BinOp) -> (u8, u8) {
    match op {
        BinOp::LogicalOr => (1, 2),
        BinOp::LogicalAnd => (3, 4),
        BinOp::Eq | BinOp::NotEq | BinOp::Lt | BinOp::LtEq | BinOp::Gt | BinOp::GtEq => (5, 6),
        BinOp::Add | BinOp::Sub | BinOp::Or | BinOp::Xor => (7, 8),
        BinOp::Mul
        | BinOp::Div
        | BinOp::Rem
        | BinOp::Shl
        | BinOp::Shr
        | BinOp::And
        | BinOp::AndNot => (9, 10),
    }
}

impl<'src> Parser<'src> {
    /// Parse a literal expression
    fn parse_literal(&mut self) -> Result<Expr, ()> {
        let start = self.current.span.start;
        let kind = match self.current.kind {
            TokenKind::IntLit => {
                let val = self
                    .current
                    .literal
                    .clone()
                    .unwrap_or_else(|| "0".to_string());
                ExprKind::Lit(Lit::Int(val))
            }
            TokenKind::FloatLit => {
                let val = self
                    .current
                    .literal
                    .clone()
                    .unwrap_or_else(|| "0.0".to_string());
                ExprKind::Lit(Lit::Float(val))
            }
            TokenKind::CharLit => {
                let val = self
                    .current
                    .literal
                    .clone()
                    .unwrap_or_else(|| "'a'".to_string());
                ExprKind::Lit(Lit::Char(val))
            }
            TokenKind::StringLit => {
                let val = self
                    .current
                    .literal
                    .clone()
                    .unwrap_or_else(|| "\"\"".to_string());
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

            let span = Span {
                start,
                end: rhs.span.end,
            };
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
    pub(crate) fn parse_call_expr(&mut self, name: String, start: usize) -> Result<Expr, ()> {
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
        if let ExprKind::Binary {
            left,
            op: BinOp::Add,
            right,
        } = expr.kind
        {
            assert!(matches!(left.kind, ExprKind::Lit(_)));
            // Right should be multiplication
            assert!(matches!(
                right.kind,
                ExprKind::Binary { op: BinOp::Mul, .. }
            ));
        } else {
            panic!("Incorrect operator precedence");
        }
    }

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
}
