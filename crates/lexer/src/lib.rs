//! Go 语言词法分析器（Lexer）
//!
//! ## 词法分析在编译器中的作用
//!
//! 词法分析是编译器前端的第一个阶段。它的任务是将源代码（字符流）转换成标记（Token）流。
//! 可以把词法分析器想象成"切词器"：将连续的字符串切分成有意义的单元。
//!
//! **编译流程中的位置：**
//! ```text
//! 源代码 → [词法分析] → Token流 → [语法分析] → AST → [语义分析] → ...
//! "func main()" → [Lexer] → [Func, Ident("main"), LParen, RParen]
//! ```
//!
//! ## 为什么需要词法分析？
//!
//! 1. **简化后续处理**：Parser不需要处理空格、注释等细节
//! 2. **提前发现错误**：非法字符、格式错误的数字字面量等
//! 3. **性能优化**：Token比字符串更高效
//! 4. **关注点分离**：词法规则和语法规则分开处理
//!
//! ## 核心概念
//!
//! ### Token（标记）
//! Token是源代码的基本单元，如：
//! - 关键字：`func`, `if`, `package`
//! - 标识符：变量名、函数名
//! - 字面量：`42`, `"hello"`, `3.14`
//! - 运算符：`+`, `==`, `:=`
//! - 分隔符：`(`, `)`, `{`, `}`
//!
//! ### Span（位置信息）
//! 记录每个Token在源代码中的位置（字节偏移），用于：
//! - 错误报告（"第10行第5列有语法错误"）
//! - IDE功能（跳转到定义、高亮）
//!
//! ## 功能特性
//!
//! - **完整的Go 1.27支持**：25个关键字、47个运算符、所有字面量类型
//! - **Unicode标识符**：支持中文变量名（通过XID_Start/XID_Continue标准）
//! - **错误恢复**：遇到错误继续扫描，一次性报告所有错误
//! - **迭代器设计**：按需生成Token，内存高效
//! - **保留原始文本**：字面量保留原始形式（如`0x2A`保留为"0x2A"）
//!
//! ## 使用示例
//!
//! ### 基本用法
//!
//! ```rust
//! use lexer::{Lexer, TokenKind};
//!
//! let source = r#"
//! package main
//!
//! func main() {
//!     println("Hello, World!")
//! }
//! "#;
//!
//! // 创建词法分析器
//! let mut lexer = Lexer::new(source);
//!
//! // 遍历所有Token
//! for token in lexer.by_ref() {
//!     if token.kind == TokenKind::Eof {
//!         break;
//!     }
//!     println!("{:?} at {:?}", token.kind, token.span);
//! }
//!
//! // 检查是否有词法错误
//! for error in lexer.errors() {
//!     eprintln!("词法错误: {}", error.message);
//! }
//! ```
//!
//! ### 提取标识符和字面量
//!
//! ```rust
//! use lexer::{Lexer, TokenKind};
//!
//! let source = r#"var x int = 42"#;
//! let mut lexer = Lexer::new(source);
//!
//! while let Some(token) = lexer.next() {
//!     match token.kind {
//!         TokenKind::Ident => {
//!             println!("标识符: {}", token.literal.unwrap());
//!         }
//!         TokenKind::IntLit => {
//!             println!("整数字面量: {}", token.literal.unwrap());
//!         }
//!         TokenKind::Eof => break,
//!         _ => {}
//!     }
//! }
//! ```
//!
//! ## Token类型分类
//!
//! ### 1. 关键字（25个）
//! `package`, `import`, `func`, `var`, `const`, `type`, `struct`, `interface`,
//! `if`, `else`, `for`, `range`, `return`, `break`, `continue`, `switch`,
//! `case`, `default`, `defer`, `go`, `select`, `chan`, `map`, `fallthrough`, `goto`
//!
//! ### 2. 字面量
//! - **整数**：`42`（十进制）、`0x2A`（十六进制）、`0o52`（八进制）、`0b101010`（二进制）
//! - **浮点数**：`3.14`, `1e10`, `1.5e-3`
//! - **虚数**：`3i`, `1.5i`
//! - **字符串**：`"hello"`（解释型）、`` `raw` ``（原始字符串）
//! - **字符**：`'a'`, `'\n'`
//!
//! ### 3. 运算符（47个）
//! - 算术：`+`, `-`, `*`, `/`, `%`
//! - 位运算：`&`, `|`, `^`, `<<`, `>>`, `&^`
//! - 比较：`==`, `!=`, `<`, `>`, `<=`, `>=`
//! - 逻辑：`&&`, `||`, `!`
//! - 复合赋值：`+=`, `-=`, `*=`, 等
//! - 特殊：`=`, `:=`, `<-`, `++`, `--`, `...`
//!
//! ### 4. 分隔符
//! `(`, `)`, `[`, `]`, `{`, `}`, `,`, `.`, `;`, `:`
//!
//! ## 错误处理策略
//!
//! 词法分析器采用**错误恢复**策略：
//! 1. 遇到非法字符时，生成`Illegal` Token
//! 2. 记录错误信息（位置、描述）
//! 3. 跳过该字符，继续扫描
//! 4. 最终返回所有错误
//!
//! 这样做的好处：
//! - 一次性发现多个错误，减少编译迭代次数
//! - 更好的用户体验（显示多个错误而不是只显示第一个）
//! - 符合现代编译器的最佳实践
//!
//! ## 实现特点
//!
//! ### Iterator设计
//! Lexer实现了Rust的Iterator trait，支持惰性求值：
//! - 不会一次性扫描整个文件
//! - 按需生成Token
//! - 内存占用小，适合处理大文件
//!
//! ### UTF-8支持
//! - 使用`char_indices()`正确处理多字节字符
//! - 位置信息使用字节偏移（与rustc一致）
//! - 支持Unicode标识符（如中文变量名）
//!
//! ### 关键字识别
//! - 先扫描标识符
//! - 再查表判断是否是关键字
//! - 使用HashMap实现O(1)查找
//!
//! ## 下一步：语法分析
//!
//! 词法分析器的输出（Token流）会被语法分析器（Parser）消费：
//! ```text
//! Token流: [Func, Ident("add"), LParen, Ident("a"), ...]
//!    ↓
//! Parser解析为AST:
//! FuncDecl {
//!     name: "add",
//!     params: [Param { name: "a", ... }],
//!     ...
//! }
//! ```
//!
//! ## 相关文档
//!
//! - [`Token`] - Token结构定义
//! - [`TokenKind`] - Token类型枚举
//! - [`Span`] - 位置信息
//! - [`Lexer`] - 词法分析器主结构
//! - [`LexError`] - 词法错误类型

#![warn(missing_docs)]
#![warn(clippy::all)]

pub mod cursor;
pub mod keywords;
mod lexer;
mod token;

pub use lexer::{LexError, Lexer};
pub use token::{Span, Token, TokenKind};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_public_api() {
        let source = "";
        let mut lexer = Lexer::new(source);
        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::Eof);
        assert_eq!(lexer.errors().len(), 0);
    }

    #[test]
    fn test_hello_world_program() {
        let source = r#"
package main

func main() {
    println("Hello, World!")
}
"#;
        let mut lexer = Lexer::new(source);

        let expected = vec![
            TokenKind::Package,
            TokenKind::Ident, // main
            TokenKind::Func,
            TokenKind::Ident, // main
            TokenKind::LParen,
            TokenKind::RParen,
            TokenKind::LBrace,
            TokenKind::Ident, // println
            TokenKind::LParen,
            TokenKind::StringLit, // "Hello, World!"
            TokenKind::RParen,
            TokenKind::RBrace,
            TokenKind::Eof,
        ];

        for expected_kind in expected {
            let token = lexer.next().unwrap();
            assert_eq!(token.kind, expected_kind);
        }

        assert_eq!(lexer.errors().len(), 0);
    }

    #[test]
    fn test_variable_declaration() {
        let source = "var x int = 42";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::Var);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Ident); // x
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Ident); // int
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Assign);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::IntLit);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Eof);
    }

    #[test]
    fn test_complex_expression() {
        let source = "x := (a + b) * 2 - 3";
        let mut lexer = Lexer::new(source);

        let expected = vec![
            TokenKind::Ident,  // x
            TokenKind::Define, // :=
            TokenKind::LParen,
            TokenKind::Ident, // a
            TokenKind::Plus,
            TokenKind::Ident, // b
            TokenKind::RParen,
            TokenKind::Star,
            TokenKind::IntLit, // 2
            TokenKind::Minus,
            TokenKind::IntLit, // 3
            TokenKind::Eof,
        ];

        for expected_kind in expected {
            assert_eq!(lexer.next().unwrap().kind, expected_kind);
        }
    }

    #[test]
    fn test_all_token_types() {
        let source = r#"
// Keywords
package import func var const type struct interface
if else for range return break continue switch case default
defer go select chan map

// Identifiers
myVar _private true false nil

// Numbers
42 0x2A 0o52 0b101010 3.14 1e10 1_000_000 0i

// Strings and chars
"string" `raw` 'a'

// Operators
+ - * / % & | ^ << >> &^
+= -= *= /= %= &= |= ^= <<= >>= &^=
&& || <- ++ --
== != < > <= >=
= ! := ...

// Delimiters
( ) [ ] { } , . ; :
"#;

        let mut lexer = Lexer::new(source);
        let mut token_count = 0;

        loop {
            let token = lexer.next().unwrap();
            if token.kind == TokenKind::Eof {
                break;
            }
            token_count += 1;
        }

        // Should have scanned many tokens without errors
        assert!(token_count > 50);
        assert_eq!(lexer.errors().len(), 0);
    }
}
