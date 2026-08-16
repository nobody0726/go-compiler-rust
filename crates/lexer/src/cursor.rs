//! 字符游标（Cursor）- 支持前瞻的UTF-8字符迭代器
//!
//! ## Cursor的作用
//!
//! Cursor是词法分析器的"眼睛"，负责逐个读取源代码中的字符。
//! 它封装了复杂的UTF-8字符遍历逻辑，为Lexer提供简单的接口。
//!
//! ## 为什么需要Cursor？
//!
//! 直接使用字符串索引会遇到以下问题：
//! - **UTF-8复杂性**：一个字符可能占1-4个字节（如中文字符占3字节）
//! - **前瞻需求**：词法分析需要"向前看"（如区分`+`和`++`）
//! - **位置追踪**：需要同时知道字符和它的字节位置
//!
//! Cursor解决了这些问题，提供统一的字符遍历接口。
//!
//! ## 设计特点
//!
//! ### 1. UTF-8安全
//! 使用Rust的`CharIndices`迭代器，正确处理多字节字符：
//! ```text
//! 源代码: "hello世界"
//! 字节位置: 0 1 2 3 4 5    8    11
//!          h e l l o 世   界   (EOF)
//! ```
//!
//! ### 2. 前瞻功能
//! 支持向前查看字符而不消费：
//! - `current()`: 当前字符
//! - `peek()`: 下一个字符
//! - `peek_nth(n)`: 向前第n个字符
//!
//! ### 3. 位置追踪
//! 同时维护字符和字节位置，用于生成Span。
//!
//! ## 使用示例
//!
//! ```rust
//! # use lexer::cursor::Cursor;
//! let source = "abc";
//! let mut cursor = Cursor::new(source);
//!
//! // 读取第一个字符
//! assert_eq!(cursor.current(), Some('a'));
//! assert_eq!(cursor.pos(), 0);
//!
//! // 前进到下一个字符
//! cursor.bump();
//! assert_eq!(cursor.current(), Some('b'));
//! assert_eq!(cursor.pos(), 1);
//!
//! // 前瞻而不消费
//! assert_eq!(cursor.peek(), Some('c'));
//! assert_eq!(cursor.current(), Some('b')); // 仍然是'b'
//! ```

use std::str::CharIndices;

/// 字符游标 - 支持前瞻的UTF-8字符迭代器
///
/// ## 在编译器中的作用
///
/// Cursor为Lexer提供字符遍历能力，处理UTF-8编码的复杂性。
/// 它是Lexer和原始字符串之间的抽象层。
///
/// ## 内部状态
///
/// - `source`: 完整的源代码字符串（用于切片）
/// - `chars`: Rust的CharIndices迭代器（处理UTF-8）
/// - `current`: 当前字符及其字节位置
/// - `eof_pos`: 文件结束位置（源代码总字节数）
///
/// ## 设计决策
///
/// **为什么保存source引用？**
/// - 需要提取Token的原始文本（如标识符、字面量）
/// - 通过`source_slice(start, end)`高效获取子串
///
/// **为什么保存current？**
/// - 支持`peek()`而不消费
/// - 避免重复调用迭代器
///
/// **为什么是pub(crate)？**
/// - Cursor是内部实现细节，不暴露给外部用户
/// - 只有Lexer需要使用它
pub(crate) struct Cursor<'src> {
    source: &'src str,
    chars: CharIndices<'src>,
    current: Option<(usize, char)>,
    eof_pos: usize,
}

impl<'src> Cursor<'src> {
    /// 为给定的源代码创建新的Cursor
    ///
    /// ## 工作原理
    ///
    /// 1. 创建CharIndices迭代器
    /// 2. 立即读取第一个字符作为current
    /// 3. 记录源代码长度作为EOF位置
    ///
    /// ## 参数
    ///
    /// - `source`: 源代码字符串切片，生命周期为'src
    ///
    /// ## 示例
    ///
    /// ```rust
    /// # use lexer::cursor::Cursor;
    /// let cursor = Cursor::new("hello");
    /// assert_eq!(cursor.current(), Some('h'));
    /// ```
    pub(crate) fn new(source: &'src str) -> Self {
        let mut chars = source.char_indices();
        let current = chars.next();
        let eof_pos = source.len();

        Self {
            source,
            chars,
            current,
            eof_pos,
        }
    }

    /// 获取当前字符（不前进）
    ///
    /// ## 返回值
    ///
    /// - `Some(char)`: 当前字符
    /// - `None`: 已到达文件末尾
    ///
    /// ## 使用场景
    ///
    /// Lexer通过检查当前字符来决定如何扫描Token：
    /// ```text
    /// if cursor.current() == Some('+') {
    ///     // 扫描 +, +=, 或 ++
    /// }
    /// ```
    ///
    /// ## 示例
    ///
    /// ```rust
    /// # use lexer::cursor::Cursor;
    /// let cursor = Cursor::new("abc");
    /// assert_eq!(cursor.current(), Some('a'));
    /// // 多次调用返回相同结果（不消费）
    /// assert_eq!(cursor.current(), Some('a'));
    /// ```
    pub(crate) fn current(&self) -> Option<char> {
        self.current.map(|(_, ch)| ch)
    }

    /// 获取当前字节位置
    ///
    /// ## 返回值
    ///
    /// - 如果有当前字符：返回该字符的起始字节偏移
    /// - 如果已到达EOF：返回`eof_pos`（源代码总字节数）
    ///
    /// ## 用途
    ///
    /// 用于生成Token的Span：
    /// ```text
    /// let start = cursor.pos();  // 记录Token起始位置
    /// // ... 扫描Token ...
    /// let end = cursor.pos();    // 记录Token结束位置
    /// let span = Span { start, end };
    /// ```
    ///
    /// ## 示例
    ///
    /// ```rust
    /// # use lexer::cursor::Cursor;
    /// let mut cursor = Cursor::new("abc");
    /// assert_eq!(cursor.pos(), 0);
    /// cursor.bump();
    /// assert_eq!(cursor.pos(), 1);
    /// ```
    pub(crate) fn pos(&self) -> usize {
        self.current.map(|(pos, _)| pos).unwrap_or(self.eof_pos)
    }

    /// 前进到下一个字符
    ///
    /// ## 工作原理
    ///
    /// 1. 保存当前字符（即将被消费）
    /// 2. 从迭代器读取下一个字符更新current
    /// 3. 返回被消费的字符
    ///
    /// ## 返回值
    ///
    /// - `Some(char)`: 被消费的字符
    /// - `None`: 已经在EOF，无法前进
    ///
    /// ## 使用场景
    ///
    /// 每当Lexer确认要消费一个字符时调用：
    /// ```text
    /// if cursor.current() == Some('+') {
    ///     cursor.bump();  // 消费'+'
    ///     // 继续处理
    /// }
    /// ```
    ///
    /// ## 示例
    ///
    /// ```rust
    /// # use lexer::cursor::Cursor;
    /// let mut cursor = Cursor::new("abc");
    /// assert_eq!(cursor.bump(), Some('a'));
    /// assert_eq!(cursor.bump(), Some('b'));
    /// assert_eq!(cursor.bump(), Some('c'));
    /// assert_eq!(cursor.bump(), None); // EOF
    /// ```
    pub(crate) fn bump(&mut self) -> Option<char> {
        let ch = self.current.map(|(_, ch)| ch);
        self.current = self.chars.next();
        ch
    }

    /// 前瞻下一个字符（不消费）
    ///
    /// ## 工作原理
    ///
    /// 1. 克隆当前迭代器（克隆是廉价的，只复制指针）
    /// 2. 在克隆上前进一步
    /// 3. 返回字符，原迭代器不受影响
    ///
    /// ## 返回值
    ///
    /// - `Some(char)`: 下一个字符
    /// - `None`: 下一个位置是EOF
    ///
    /// ## 使用场景
    ///
    /// 区分需要前瞻的Token：
    /// ```text
    /// if cursor.current() == Some('+') {
    ///     if cursor.peek() == Some('+') {
    ///         // 是 ++
    ///     } else if cursor.peek() == Some('=') {
    ///         // 是 +=
    ///     } else {
    ///         // 是 +
    ///     }
    /// }
    /// ```
    ///
    /// ## 示例
    ///
    /// ```rust
    /// # use lexer::cursor::Cursor;
    /// let cursor = Cursor::new("abc");
    /// assert_eq!(cursor.current(), Some('a'));
    /// assert_eq!(cursor.peek(), Some('b'));
    /// assert_eq!(cursor.current(), Some('a')); // 未改变
    /// ```
    pub(crate) fn peek(&self) -> Option<char> {
        let mut clone = self.chars.clone();
        clone.next().map(|(_, ch)| ch)
    }

    /// 前瞻第n个字符（不消费）
    ///
    /// ## 参数
    ///
    /// - `n`: 从下一个字符开始的偏移（0表示下一个字符）
    ///
    /// ## 返回值
    ///
    /// - `Some(char)`: 第n个字符
    /// - `None`: 不够n个字符或到达EOF
    ///
    /// ## 使用场景
    ///
    /// 识别多字符序列（如`...`需要前瞻2个字符）：
    /// ```text
    /// if cursor.current() == Some('.') &&
    ///    cursor.peek() == Some('.') &&
    ///    cursor.peek_nth(1) == Some('.') {
    ///     // 是 ... 运算符
    /// }
    /// ```
    ///
    /// ## 注意
    ///
    /// 当前标记为`#[allow(dead_code)]`，保留供未来使用。
    /// 目前Lexer只需要前瞻1个字符。
    ///
    /// ## 示例
    ///
    /// ```rust
    /// # use lexer::cursor::Cursor;
    /// let cursor = Cursor::new("abcdef");
    /// assert_eq!(cursor.peek_nth(0), Some('b')); // 下一个
    /// assert_eq!(cursor.peek_nth(1), Some('c')); // 下下个
    /// assert_eq!(cursor.peek_nth(10), None);     // 超出范围
    /// ```
    #[allow(dead_code)] // Reserved for future use
    pub(crate) fn peek_nth(&self, n: usize) -> Option<char> {
        let mut clone = self.chars.clone();
        for _ in 0..n {
            clone.next()?;
        }
        clone.next().map(|(_, ch)| ch)
    }

    /// 检查是否到达文件末尾
    ///
    /// ## 返回值
    ///
    /// - `true`: 已到达EOF，无更多字符
    /// - `false`: 还有字符可读
    ///
    /// ## 等价于
    ///
    /// ```text
    /// cursor.is_eof() <==> cursor.current().is_none()
    /// ```
    ///
    /// ## 使用场景
    ///
    /// Lexer的主循环判断：
    /// ```text
    /// while !cursor.is_eof() {
    ///     // 扫描下一个Token
    /// }
    /// ```
    ///
    /// ## 示例
    ///
    /// ```rust
    /// # use lexer::cursor::Cursor;
    /// let mut cursor = Cursor::new("a");
    /// assert!(!cursor.is_eof());
    /// cursor.bump();
    /// assert!(cursor.is_eof());
    /// ```
    pub(crate) fn is_eof(&self) -> bool {
        self.current.is_none()
    }

    /// 获取源代码的切片
    ///
    /// ## 参数
    ///
    /// - `start`: 起始字节偏移（包含）
    /// - `end`: 结束字节偏移（不包含）
    ///
    /// ## 返回值
    ///
    /// 源代码中`[start..end)`区间的字符串切片
    ///
    /// ## 使用场景
    ///
    /// 提取Token的原始文本：
    /// ```text
    /// let start = cursor.pos();
    /// while is_identifier_char(cursor.current()) {
    ///     cursor.bump();
    /// }
    /// let end = cursor.pos();
    /// let ident_text = cursor.source_slice(start, end); // 获取标识符文本
    /// ```
    ///
    /// ## 注意事项
    ///
    /// - **必须**是有效的UTF-8边界，否则会panic
    /// - Cursor的`pos()`总是返回有效边界，所以安全
    ///
    /// ## 示例
    ///
    /// ```rust
    /// # use lexer::cursor::Cursor;
    /// let cursor = Cursor::new("hello");
    /// let slice = cursor.source_slice(0, 5);
    /// assert_eq!(slice, "hello");
    /// ```
    pub(crate) fn source_slice(&self, start: usize, end: usize) -> &'src str {
        &self.source[start..end]
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cursor_basic_iteration() {
        let source = "abc";
        let mut cursor = Cursor::new(source);

        assert_eq!(cursor.current(), Some('a'));
        assert_eq!(cursor.pos(), 0);

        assert_eq!(cursor.bump(), Some('a'));
        assert_eq!(cursor.current(), Some('b'));
        assert_eq!(cursor.pos(), 1);

        assert_eq!(cursor.bump(), Some('b'));
        assert_eq!(cursor.current(), Some('c'));

        assert_eq!(cursor.bump(), Some('c'));
        assert_eq!(cursor.current(), None);
        assert!(cursor.is_eof());
    }

    #[test]
    fn test_cursor_peek() {
        let source = "abc";
        let cursor = Cursor::new(source);

        assert_eq!(cursor.current(), Some('a'));
        assert_eq!(cursor.peek(), Some('b'));
        assert_eq!(cursor.peek_nth(1), Some('c'));
        assert_eq!(cursor.peek_nth(2), None);
        // Position unchanged
        assert_eq!(cursor.pos(), 0);
    }

    #[test]
    fn test_cursor_utf8() {
        let source = "Hello 世界";
        let mut cursor = Cursor::new(source);

        // 'H' at byte 0
        assert_eq!(cursor.current(), Some('H'));
        assert_eq!(cursor.pos(), 0);

        // Skip to space
        for _ in 0..5 {
            cursor.bump();
        }
        assert_eq!(cursor.current(), Some(' '));
        assert_eq!(cursor.pos(), 5);

        // '世' at byte 6 (multibyte character)
        cursor.bump();
        assert_eq!(cursor.current(), Some('世'));
        assert_eq!(cursor.pos(), 6);

        // '界' at byte 9
        cursor.bump();
        assert_eq!(cursor.current(), Some('界'));
        assert_eq!(cursor.pos(), 9);
    }

    #[test]
    fn test_cursor_source_slice() {
        let source = "hello";
        let cursor = Cursor::new(source);

        assert_eq!(cursor.source_slice(0, 5), "hello");
        assert_eq!(cursor.source_slice(1, 4), "ell");
    }

    #[test]
    fn test_cursor_empty_source() {
        let source = "";
        let cursor = Cursor::new(source);

        assert_eq!(cursor.current(), None);
        assert!(cursor.is_eof());
        assert_eq!(cursor.pos(), 0);
    }
}
