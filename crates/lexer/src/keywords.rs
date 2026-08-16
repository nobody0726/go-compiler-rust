//! 关键字识别 - 将标识符转换为关键字Token
//!
//! ## 关键字是什么？
//!
//! 关键字是编程语言保留的特殊标识符，有固定含义，不能用作变量名。
//! Go语言有25个关键字，如`func`, `if`, `package`等。
//!
//! ## 为什么需要关键字识别？
//!
//! 词法分析器扫描时，`func`和`myFunc`看起来都是标识符（字母开头）。
//! 但我们需要区分：
//! - `func` → TokenKind::Func（关键字）
//! - `myFunc` → TokenKind::Ident（普通标识符）
//!
//! ## 两阶段识别策略
//!
//! 1. **扫描阶段**：遇到字母开头的序列，按标识符规则扫描
//! 2. **查表阶段**：扫描完成后，调用`lookup_keyword()`判断是否是关键字
//!
//! ```text
//! "func" → 扫描为标识符 → lookup_keyword() → Some(Func) → TokenKind::Func
//! "main" → 扫描为标识符 → lookup_keyword() → None → TokenKind::Ident
//! ```
//!
//! ## 实现方式：match语句
//!
//! 使用match而不是HashMap的原因：
//! - **编译时优化**：编译器可以优化为跳转表或二分查找
//! - **零运行时开销**：不需要HashMap初始化
//! - **简单直接**：代码清晰，易于维护
//! - **性能足够**：25个关键字，match已经很快
//!
//! ## 预定义标识符不是关键字
//!
//! 注意：`true`, `false`, `nil`不是关键字，是预定义标识符。
//! 它们在词法层面被识别为布尔/nil字面量，而不是关键字。

use crate::TokenKind;

/// 查找标识符是否为关键字
///
/// ## 工作原理
///
/// 使用match语句将标识符字符串映射到对应的TokenKind。
/// 如果不匹配任何关键字，返回None。
///
/// ## 参数
///
/// - `ident`: 待查询的标识符字符串
///
/// ## 返回值
///
/// - `Some(TokenKind)`: 是关键字，返回对应的TokenKind
/// - `None`: 不是关键字，应该使用TokenKind::Ident
///
/// ## 使用场景
///
/// Lexer扫描完标识符后调用此函数判断类型：
///
/// ```rust
/// # use lexer::keywords::lookup_keyword;
/// # use lexer::TokenKind;
/// // Lexer中的使用
/// let text = "func"; // 扫描得到的标识符
/// let kind = match lookup_keyword(text) {
///     Some(kw) => kw,           // TokenKind::Func
///     None => TokenKind::Ident, // 普通标识符
/// };
/// assert_eq!(kind, TokenKind::Func);
/// ```
///
/// ## 示例
///
/// ```rust
/// use lexer::keywords::lookup_keyword;
/// use lexer::TokenKind;
///
/// // 查询关键字 - 返回Some
/// assert_eq!(lookup_keyword("func"), Some(TokenKind::Func));
/// assert_eq!(lookup_keyword("if"), Some(TokenKind::If));
/// assert_eq!(lookup_keyword("package"), Some(TokenKind::Package));
/// assert_eq!(lookup_keyword("for"), Some(TokenKind::For));
///
/// // 查询普通标识符 - 返回None
/// assert_eq!(lookup_keyword("main"), None);
/// assert_eq!(lookup_keyword("myVar"), None);
/// assert_eq!(lookup_keyword("_private"), None);
///
/// // 预定义标识符不是关键字
/// assert_eq!(lookup_keyword("true"), None);  // 布尔字面量，不是关键字
/// assert_eq!(lookup_keyword("false"), None);
/// assert_eq!(lookup_keyword("nil"), None);
/// ```
///
/// ## 关键字列表（25个）
///
/// **控制流（12个）：**
/// - `break`, `case`, `continue`, `default`, `else`, `fallthrough`
/// - `for`, `goto`, `if`, `range`, `return`, `switch`
///
/// **声明（7个）：**
/// - `const`, `func`, `import`, `interface`, `package`, `struct`, `type`, `var`
///
/// **并发（4个）：**
/// - `chan`, `defer`, `go`, `select`
///
/// **其他（2个）：**
/// - `map`
///
/// ## 性能
///
/// match语句在编译时被优化，通常转换为：
/// - 跳转表（对于ASCII字符串）
/// - 二分查找（对于较多分支）
/// - 直接比较（对于少量分支）
///
/// 时间复杂度：O(1)到O(log n)，实际上非常快（~10ns）
pub(crate) fn lookup_keyword(ident: &str) -> Option<TokenKind> {
    match ident {
        // 控制流关键字
        "break" => Some(TokenKind::Break),
        "case" => Some(TokenKind::Case),
        "continue" => Some(TokenKind::Continue),
        "default" => Some(TokenKind::Default),
        "else" => Some(TokenKind::Else),
        "fallthrough" => Some(TokenKind::Fallthrough),
        "for" => Some(TokenKind::For),
        "goto" => Some(TokenKind::Goto),
        "if" => Some(TokenKind::If),
        "range" => Some(TokenKind::Range),
        "return" => Some(TokenKind::Return),
        "switch" => Some(TokenKind::Switch),

        // 声明关键字
        "const" => Some(TokenKind::Const),
        "func" => Some(TokenKind::Func),
        "import" => Some(TokenKind::Import),
        "interface" => Some(TokenKind::Interface),
        "package" => Some(TokenKind::Package),
        "struct" => Some(TokenKind::Struct),
        "type" => Some(TokenKind::Type),
        "var" => Some(TokenKind::Var),

        // 并发关键字
        "chan" => Some(TokenKind::Chan),
        "defer" => Some(TokenKind::Defer),
        "go" => Some(TokenKind::Go),
        "select" => Some(TokenKind::Select),

        // 其他
        "map" => Some(TokenKind::Map),

        // 不是关键字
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
