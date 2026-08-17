//! Statement parsing.

use crate::error::ParseErrorKind;
use crate::parser::Parser;
use ast::{Stmt, StmtKind};
use lexer::{Span, TokenKind};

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
                    span: Span {
                        start,
                        end: ident_span.end,
                    },
                })
            }
        }
    }

    /// Parse block statement: { stmts }
    pub(crate) fn parse_block_stmt(&mut self) -> Result<Stmt, ()> {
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
}
