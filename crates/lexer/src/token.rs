//! Token definitions for the Go lexer.

/// A lexical token from Go source code
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    /// The kind of token
    pub kind: TokenKind,
    /// Position in source file (byte offsets)
    pub span: Span,
    /// Original text for identifiers and literals (None for keywords/operators)
    pub literal: Option<String>,
}

/// Byte offset span in source file
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// Starting byte offset
    pub start: usize,
    /// Ending byte offset (exclusive)
    pub end: usize,
}

/// Token kind - all lexical elements in Go
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    // Special tokens
    /// End of file
    Eof,
    /// Illegal/unrecognized character
    Illegal,

    // Identifiers and literals
    /// Identifier
    Ident,
    /// Integer literal
    IntLit,
    /// Floating-point literal
    FloatLit,
    /// Imaginary literal
    ImagLit,
    /// Character literal 'a'
    CharLit,
    /// String literal "..." or `...`
    StringLit,

    // Keywords (25 total)
    /// break
    Break,
    /// case
    Case,
    /// chan
    Chan,
    /// const
    Const,
    /// continue
    Continue,
    /// default
    Default,
    /// defer
    Defer,
    /// else
    Else,
    /// fallthrough
    Fallthrough,
    /// for
    For,
    /// func
    Func,
    /// go
    Go,
    /// goto
    Goto,
    /// if
    If,
    /// import
    Import,
    /// interface
    Interface,
    /// map
    Map,
    /// package
    Package,
    /// range
    Range,
    /// return
    Return,
    /// select
    Select,
    /// struct
    Struct,
    /// switch
    Switch,
    /// type
    Type,
    /// var
    Var,

    // Operators and delimiters (47 total)
    /// +
    Plus,
    /// -
    Minus,
    /// *
    Star,
    /// /
    Slash,
    /// %
    Percent,

    /// &
    And,
    /// |
    Or,
    /// ^
    Caret,
    /// <<
    Shl,
    /// >>
    Shr,
    /// &^
    AndNot,

    /// +=
    PlusEq,
    /// -=
    MinusEq,
    /// *=
    StarEq,
    /// /=
    SlashEq,
    /// %=
    PercentEq,

    /// &=
    AndEq,
    /// |=
    OrEq,
    /// ^=
    CaretEq,
    /// <<=
    ShlEq,
    /// >>=
    ShrEq,
    /// &^=
    AndNotEq,

    /// &&
    AndAnd,
    /// ||
    OrOr,
    /// <-
    Arrow,
    /// ++
    PlusPlus,
    /// --
    MinusMinus,

    /// ==
    Eq,
    /// <
    Lt,
    /// >
    Gt,
    /// =
    Assign,
    /// !
    Not,

    /// !=
    NotEq,
    /// <=
    LtEq,
    /// >=
    GtEq,
    /// :=
    Define,
    /// ...
    Ellipsis,

    /// (
    LParen,
    /// [
    LBrack,
    /// {
    LBrace,
    /// ,
    Comma,
    /// .
    Dot,

    /// )
    RParen,
    /// ]
    RBrack,
    /// }
    RBrace,
    /// ;
    Semicolon,
    /// :
    Colon,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_creation() {
        let token = Token {
            kind: TokenKind::Ident,
            span: Span { start: 0, end: 5 },
            literal: Some("hello".to_string()),
        };
        assert_eq!(token.kind, TokenKind::Ident);
        assert_eq!(token.span.start, 0);
        assert_eq!(token.span.end, 5);
        assert_eq!(token.literal, Some("hello".to_string()));
    }

    #[test]
    fn test_token_without_literal() {
        let token = Token {
            kind: TokenKind::Plus,
            span: Span { start: 0, end: 1 },
            literal: None,
        };
        assert_eq!(token.literal, None);
    }
}
