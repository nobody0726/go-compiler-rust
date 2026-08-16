//! Token（标记）定义 - Go词法分析器的输出单元
//!
//! ## Token是什么？
//!
//! Token是源代码经过词法分析后得到的"有意义的最小单元"。可以把Token理解为：
//! - 源代码的"单词"（就像自然语言中的单词）
//! - 编译器能理解的基本元素
//!
//! **举例说明：**
//! ```text
//! 源代码: func add(a int) int { return a + 1 }
//!         ↓ 词法分析
//! Tokens: [Func] [Ident("add")] [LParen] [Ident("a")] [Ident("int")] [RParen]
//!         [Ident("int")] [LBrace] [Return] [Ident("a")] [Plus] [IntLit("1")]
//!         [RBrace]
//! ```
//!
//! ## Token的三个组成部分
//!
//! 每个Token包含：
//! 1. **kind（类型）**：这是什么类型的Token（关键字？标识符？运算符？）
//! 2. **span（位置）**：这个Token在源代码中的位置（字节偏移）
//! 3. **literal（原始文本）**：对于标识符和字面量，保存原始文本
//!
//! ## 为什么需要Span？
//!
//! Span记录Token的位置，用于：
//! - **错误报告**：告诉用户"第10行第5列有错误"
//! - **IDE功能**：跳转到定义、代码高亮、重构
//! - **调试**：追踪Token来源
//!
//! Span使用字节偏移而不是行列号的原因：
//! - 更高效（不需要重复计算行列）
//! - 与UTF-8编码兼容
//! - 可以按需转换为行列号
//!
//! ## 为什么有些Token有literal，有些没有？
//!
//! - **有literal**：标识符、字面量（需要保存具体内容）
//!   - `Ident("myVar")` - 需要知道变量名
//!   - `IntLit("42")` - 需要保存原始文本（如"0x2A"）
//! - **无literal**：关键字、运算符（类型已经包含所有信息）
//!   - `Func` - 就是"func"关键字，无需额外保存
//!   - `Plus` - 就是"+"运算符
//!
//! ## TokenKind分类
//!
//! ### 1. 特殊Token
//! - `Eof`: 文件结束标记（End of File）
//! - `Illegal`: 非法字符（词法错误）
//!
//! ### 2. 标识符和字面量
//! - `Ident`: 标识符（变量名、函数名等）
//! - `IntLit`: 整数字面量（42, 0x2A, 0b1010）
//! - `FloatLit`: 浮点数字面量（3.14, 1e10）
//! - `ImagLit`: 虚数字面量（3i, 1.5i）- Go支持复数
//! - `CharLit`: 字符字面量（'a', '\n'）
//! - `StringLit`: 字符串字面量（"hello", `` `raw` ``）
//!
//! ### 3. 关键字（25个）
//! Go语言的保留字，不能作为标识符。
//!
//! **控制流：**
//! - `If`, `Else`, `For`, `Range`, `Switch`, `Case`, `Default`, `Fallthrough`
//! - `Break`, `Continue`, `Goto`, `Return`
//!
//! **声明：**
//! - `Package`, `Import`, `Func`, `Var`, `Const`, `Type`, `Struct`, `Interface`
//!
//! **并发：**
//! - `Go`, `Defer`, `Select`, `Chan`
//!
//! **其他：**
//! - `Map`
//!
//! ### 4. 运算符和分隔符（47个）
//!
//! **算术运算符：**
//! - `Plus` (+), `Minus` (-), `Star` (*), `Slash` (/), `Percent` (%)
//!
//! **位运算符：**
//! - `And` (&), `Or` (|), `Caret` (^), `Shl` (<<), `Shr` (>>), `AndNot` (&^)
//!
//! **比较运算符：**
//! - `Eq` (==), `NotEq` (!=), `Lt` (<), `Gt` (>), `LtEq` (<=), `GtEq` (>=)
//!
//! **逻辑运算符：**
//! - `AndAnd` (&&), `OrOr` (||), `Not` (!)
//!
//! **赋值和复合赋值：**
//! - `Assign` (=), `Define` (:=)
//! - `PlusAssign` (+=), `MinusAssign` (-=), 等
//!
//! **自增/自减：**
//! - `Increment` (++), `Decrement` (--)
//!
//! **分隔符：**
//! - `LParen` ((), `RParen` ())
//! - `LBrace` ({), `RBrace` (})
//! - `LBracket` ([), `RBracket` (])
//! - `Comma` (,), `Semicolon` (;), `Colon` (:), `Dot` (.)
//!
//! **特殊运算符：**
//! - `Arrow` (<-) - 通道操作
//! - `Ellipsis` (...) - 可变参数

/// 词法标记（Token）
///
/// ## 在编译器中的作用
///
/// Token是词法分析的输出，语法分析的输入。它将原始字符流转换为
/// 结构化的标记流，每个标记代表源代码中的一个有意义的单元。
///
/// ## 设计决策
///
/// - **kind + span + literal** 结构：平衡了内存使用和功能性
/// - **Option<String> literal**：只在需要时保存原始文本
/// - **字节偏移而非行列号**：更高效，支持UTF-8
///
/// ## 示例
///
/// ```rust
/// use lexer::{Token, TokenKind, Span};
///
/// // 关键字Token（无literal）
/// let func_token = Token {
///     kind: TokenKind::Func,
///     span: Span { start: 0, end: 4 },
///     literal: None,
/// };
///
/// // 标识符Token（有literal）
/// let ident_token = Token {
///     kind: TokenKind::Ident,
///     span: Span { start: 5, end: 9 },
///     literal: Some("main".to_string()),
/// };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    /// Token类型（关键字？标识符？运算符？）
    pub kind: TokenKind,
    /// 在源文件中的位置（字节偏移）
    pub span: Span,
    /// 原始文本（仅用于标识符和字面量）
    ///
    /// - 标识符：保存变量名、函数名
    /// - 字面量：保存原始形式（如"0x2A"而非十进制值）
    /// - 关键字/运算符：None（类型已包含所有信息）
    pub literal: Option<String>,
}

/// 源代码位置跨度（Span）
///
/// ## 在编译器中的作用
///
/// Span记录Token在源文件中的位置，用于错误报告和调试。
/// 使用字节偏移而非行列号的原因：
/// - 更高效（避免重复计算）
/// - 与UTF-8编码兼容
/// - 可以按需转换为行列号（通过SourceMap）
///
/// ## 字节偏移解释
///
/// ```text
/// 源代码: "func main"
/// 索引:    0123456789
///
/// "func" → Span { start: 0, end: 4 }
/// "main" → Span { start: 5, end: 9 }
/// ```
///
/// 注意：`end`是**不包含**的（exclusive），即[start, end)区间
///
/// ## 示例
///
/// ```rust
/// use lexer::Span;
///
/// let span = Span { start: 0, end: 4 };
/// assert_eq!(span.len(), 4);
///
/// // 提取原始文本
/// let source = "func main";
/// let text = &source[span.start..span.end];
/// assert_eq!(text, "func");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// 起始字节偏移（包含）
    pub start: usize,
    /// 结束字节偏移（不包含）
    pub end: usize,
}

impl Span {
    /// 计算Span的长度（字节数）
    ///
    /// ## 示例
    ///
    /// ```rust
    /// use lexer::Span;
    ///
    /// let span = Span { start: 10, end: 15 };
    /// assert_eq!(span.len(), 5);
    /// ```
    #[inline]
    pub fn len(&self) -> usize {
        self.end - self.start
    }

    /// 检查Span是否为空
    ///
    /// ## 示例
    ///
    /// ```rust
    /// use lexer::Span;
    ///
    /// let empty = Span { start: 10, end: 10 };
    /// assert!(empty.is_empty());
    ///
    /// let non_empty = Span { start: 10, end: 15 };
    /// assert!(!non_empty.is_empty());
    /// ```
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }
}

/// Token类型枚举 - Go语言的所有词法元素
///
/// ## 在编译器中的作用
///
/// TokenKind定义了Go语言的所有词法单元类型。Parser通过检查
/// TokenKind来决定如何解析语法结构。
///
/// ## 设计决策
///
/// - **枚举而非字符串**：类型安全，高效匹配
/// - **Copy语义**：TokenKind很小，复制比引用更高效
/// - **完整覆盖**：包含Go 1.27的所有词法元素
///
/// ## 分类
///
/// 1. 特殊Token（2个）：Eof, Illegal
/// 2. 标识符和字面量（6个）：Ident, IntLit, FloatLit, ImagLit, CharLit, StringLit
/// 3. 关键字（25个）：Package, Func, If, For, ...
/// 4. 运算符和分隔符（47个）：Plus, Minus, LParen, ...
///
/// ## 示例：模式匹配
///
/// ```rust
/// use lexer::TokenKind;
///
/// fn is_literal(kind: TokenKind) -> bool {
///     matches!(kind,
///         TokenKind::IntLit
///         | TokenKind::FloatLit
///         | TokenKind::ImagLit
///         | TokenKind::CharLit
///         | TokenKind::StringLit
///     )
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    // ========== 特殊Token ==========

    /// 文件结束标记（End of File）
    ///
    /// 每个Token流的最后一个Token，标记词法分析完成。
    /// Parser通过检查Eof来判断是否到达文件末尾。
    Eof,

    /// 非法字符
    ///
    /// 遇到无法识别的字符时生成。词法分析器会记录错误并继续，
    /// 而不是停止整个扫描过程（错误恢复策略）。
    Illegal,

    // ========== 标识符和字面量 ==========

    /// 标识符（Identifier）
    ///
    /// 变量名、函数名、类型名等。例如：`myVar`, `main`, `_private`
    /// 支持Unicode标识符（如中文变量名）。
    ///
    /// 规则：
    /// - 首字符：XID_Start（字母、下划线、Unicode标识符起始字符）
    /// - 后续字符：XID_Continue（字母、数字、下划线、Unicode标识符延续字符）
    Ident,

    /// 整数字面量
    ///
    /// 支持多种进制：
    /// - 十进制：`42`, `1_000_000`（下划线分隔）
    /// - 十六进制：`0x2A`, `0X2a`
    /// - 八进制：`0o52`
    /// - 二进制：`0b101010`
    IntLit,

    /// 浮点数字面量
    ///
    /// 支持：
    /// - 小数点：`3.14`, `0.5`
    /// - 科学计数法：`1e10`, `1.5e-3`
    /// - 下划线分隔：`1_000.5`
    FloatLit,

    /// 虚数字面量
    ///
    /// Go支持复数，虚数以`i`结尾：`3i`, `1.5i`, `1e10i`
    ImagLit,

    /// 字符字面量
    ///
    /// 单引号包围的单个字符：`'a'`, `'\n'`, `'中'`（中）
    CharLit,

    /// 字符串字面量
    ///
    /// 两种形式：
    /// - 解释型字符串（双引号）：`"hello\nworld"` - 处理转义序列
    /// - 原始字符串（反引号）：`` `hello\nworld` `` - 不处理转义，保持原样
    StringLit,

    // ========== 关键字（25个）==========

    /// `break` - 跳出循环
    Break,
    /// `case` - switch分支
    Case,
    /// `chan` - 通道类型
    Chan,
    /// `const` - 常量声明
    Const,
    /// `continue` - 继续下一次循环
    Continue,
    /// `default` - switch默认分支
    Default,
    /// `defer` - 延迟执行
    Defer,
    /// `else` - if的else分支
    Else,
    /// `fallthrough` - switch穿透到下一个case
    Fallthrough,
    /// `for` - 循环
    For,
    /// `func` - 函数声明
    Func,
    /// `go` - 启动goroutine
    Go,
    /// `goto` - 跳转到标签
    Goto,
    /// `if` - 条件语句
    If,
    /// `import` - 导入包
    Import,
    /// `interface` - 接口类型
    Interface,
    /// `map` - 映射类型
    Map,
    /// `package` - 包声明
    Package,
    /// `range` - for-range循环
    Range,
    /// `return` - 函数返回
    Return,
    /// `select` - 通道多路复用
    Select,
    /// `struct` - 结构体类型
    Struct,
    /// `switch` - 分支语句
    Switch,
    /// `type` - 类型声明
    Type,
    /// `var` - 变量声明
    Var,

    // ========== 运算符和分隔符（47个）==========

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
