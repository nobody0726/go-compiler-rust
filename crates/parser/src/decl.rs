//! Declaration and top-level file parsing.

use crate::error::ParseErrorKind;
use crate::parser::Parser;
use ast::{Decl, DeclKind, File, Import, Param, Type};
use lexer::{Span, TokenKind};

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
                    span: Span {
                        start: import_start,
                        end: import_end,
                    },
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Parser;

    #[test]
    fn test_parse_func_decl_no_params() {
        let source = "func main() { return; }";
        let mut parser = Parser::new(source);
        let decl = parser.parse_decl().unwrap();

        if let DeclKind::Func {
            name,
            params,
            return_ty,
            ..
        } = &decl.kind
        {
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

        if let DeclKind::Func {
            name,
            params,
            return_ty,
            ..
        } = &decl.kind
        {
            assert_eq!(name, "add");
            assert_eq!(params.len(), 2);
            assert!(return_ty.is_some());
        } else {
            panic!("Expected function declaration");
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
