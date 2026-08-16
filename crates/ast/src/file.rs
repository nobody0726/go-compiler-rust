//! Top-level file AST node for Go language.

use crate::Decl;
use lexer::Span;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_file() {
        let file = File {
            package: "main".to_string(),
            imports: vec![Import {
                path: "fmt".to_string(),
                span: Span { start: 13, end: 27 },
            }],
            decls: vec![],
            span: Span { start: 0, end: 30 },
        };

        assert_eq!(file.package, "main");
        assert_eq!(file.imports.len(), 1);
        assert_eq!(file.imports[0].path, "fmt");
    }
}
