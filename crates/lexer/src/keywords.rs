//! Keyword recognition for Go language.

use crate::TokenKind;

/// Look up a keyword by its string representation
///
/// Returns Some(TokenKind) if the input is a Go keyword, None otherwise.
/// Predefined identifiers like "true", "false", "nil" are NOT keywords.
pub(crate) fn lookup_keyword(ident: &str) -> Option<TokenKind> {
    match ident {
        "break" => Some(TokenKind::Break),
        "case" => Some(TokenKind::Case),
        "chan" => Some(TokenKind::Chan),
        "const" => Some(TokenKind::Const),
        "continue" => Some(TokenKind::Continue),
        "default" => Some(TokenKind::Default),
        "defer" => Some(TokenKind::Defer),
        "else" => Some(TokenKind::Else),
        "fallthrough" => Some(TokenKind::Fallthrough),
        "for" => Some(TokenKind::For),
        "func" => Some(TokenKind::Func),
        "go" => Some(TokenKind::Go),
        "goto" => Some(TokenKind::Goto),
        "if" => Some(TokenKind::If),
        "import" => Some(TokenKind::Import),
        "interface" => Some(TokenKind::Interface),
        "map" => Some(TokenKind::Map),
        "package" => Some(TokenKind::Package),
        "range" => Some(TokenKind::Range),
        "return" => Some(TokenKind::Return),
        "select" => Some(TokenKind::Select),
        "struct" => Some(TokenKind::Struct),
        "switch" => Some(TokenKind::Switch),
        "type" => Some(TokenKind::Type),
        "var" => Some(TokenKind::Var),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TokenKind;

    #[test]
    fn test_all_keywords() {
        assert_eq!(lookup_keyword("break"), Some(TokenKind::Break));
        assert_eq!(lookup_keyword("case"), Some(TokenKind::Case));
        assert_eq!(lookup_keyword("chan"), Some(TokenKind::Chan));
        assert_eq!(lookup_keyword("const"), Some(TokenKind::Const));
        assert_eq!(lookup_keyword("continue"), Some(TokenKind::Continue));
        assert_eq!(lookup_keyword("default"), Some(TokenKind::Default));
        assert_eq!(lookup_keyword("defer"), Some(TokenKind::Defer));
        assert_eq!(lookup_keyword("else"), Some(TokenKind::Else));
        assert_eq!(lookup_keyword("fallthrough"), Some(TokenKind::Fallthrough));
        assert_eq!(lookup_keyword("for"), Some(TokenKind::For));
        assert_eq!(lookup_keyword("func"), Some(TokenKind::Func));
        assert_eq!(lookup_keyword("go"), Some(TokenKind::Go));
        assert_eq!(lookup_keyword("goto"), Some(TokenKind::Goto));
        assert_eq!(lookup_keyword("if"), Some(TokenKind::If));
        assert_eq!(lookup_keyword("import"), Some(TokenKind::Import));
        assert_eq!(lookup_keyword("interface"), Some(TokenKind::Interface));
        assert_eq!(lookup_keyword("map"), Some(TokenKind::Map));
        assert_eq!(lookup_keyword("package"), Some(TokenKind::Package));
        assert_eq!(lookup_keyword("range"), Some(TokenKind::Range));
        assert_eq!(lookup_keyword("return"), Some(TokenKind::Return));
        assert_eq!(lookup_keyword("select"), Some(TokenKind::Select));
        assert_eq!(lookup_keyword("struct"), Some(TokenKind::Struct));
        assert_eq!(lookup_keyword("switch"), Some(TokenKind::Switch));
        assert_eq!(lookup_keyword("type"), Some(TokenKind::Type));
        assert_eq!(lookup_keyword("var"), Some(TokenKind::Var));
    }

    #[test]
    fn test_non_keywords() {
        assert_eq!(lookup_keyword("identifier"), None);
        assert_eq!(lookup_keyword("true"), None); // predefined identifier, not keyword
        assert_eq!(lookup_keyword("false"), None);
        assert_eq!(lookup_keyword("nil"), None);
        assert_eq!(lookup_keyword("int"), None);
        assert_eq!(lookup_keyword("string"), None);
        assert_eq!(lookup_keyword("BREAK"), None); // case sensitive
    }
}
