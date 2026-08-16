# Go 编译器词法分析器设计文档

**项目名称**：go-compiler-rust  
**文档日期**：2026-08-16  
**文档版本**：v1.0  
**作者**：yhome  
**阶段**：Phase 1.1 - 词法分析器

---

## 1. 概述

### 1.1 目标

实现 Go 语言编译器的词法分析器（Lexer），将 Go 源代码字符流转换为 Token 流，为语法分析器提供输入。

### 1.2 功能范围

**包含的功能：**
- 识别 Go 1.27 规范的所有 token 类型（关键字、标识符、字面量、运算符、分隔符）
- 支持 Unicode 标识符（XID_Start/XID_Continue）
- 完整的数字字面量格式：十进制、十六进制（0x）、八进制（0o）、二进制（0b）、浮点数、科学计数法、虚数、下划线分隔符
- 字符串字面量：解释型字符串 `"..."`、原始字符串 `` `...` ``
- 字符字面量 `'...'`
- 跳过注释（行注释 `//`、块注释 `/* */`）
- 错误收集和恢复（error recovery）
- 位置追踪（字节偏移）

**不包含的功能（留给后续阶段）：**
- 转义序列的实际处理（词法阶段只识别，不解析）
- 数值的实际解析（词法阶段保存原始字符串）
- 注释附加到 AST 节点（godoc 支持）
- 编译指令注释（`//go:noinline` 等）
- SourceMap 和行列号计算（在 common crate 实现）

### 1.3 设计决策总结

| 决策点 | 选择 | 理由 |
|--------|------|------|
| Token 流生成 | Iterator-based 懒扫描 | 符合 Rust 惯用法，内存高效，与 Parser 配合良好 |
| 错误处理 | 收集所有错误并继续 | 现代编译器标准做法，用户体验好 |
| 位置信息 | 字节偏移 + 延迟计算行列 | 轻量级，rustc/Go 的做法 |
| 字面量存储 | Option<String> 按需存储 | 简单直接，Phase 1 保持简单 |
| Unicode 支持 | 完整支持（unicode-xid） | 符合 Go 规范，实现成本可接受 |
| 关键字识别 | 先扫描后查表 | 简单直接，性能足够 |
| 注释处理 | 完全跳过，不生成 token | Phase 1 不需要 godoc |
| 数字字面量 | 完整格式支持，不解析数值 | 词法阶段只验证格式 |
| 字符串处理 | 保存原始文本，不处理转义 | 转义处理留给语义分析 |

---

## 2. 架构设计

### 2.1 模块结构

```
crates/lexer/src/
├── lib.rs              // 公共 API 和模块声明
├── lexer.rs            // Lexer 主结构和 Iterator 实现
├── token.rs            // Token 和 TokenKind 定义
├── cursor.rs           // 字符迭代和向前看封装
└── keywords.rs         // 关键字映射表
```

### 2.2 核心数据结构

#### Token 结构

```rust
/// Token 类型
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,           // token 类型
    pub span: Span,                // 位置信息（字节偏移）
    pub literal: Option<String>,   // 原始文本（按需存储）
}

/// Token 在源文件中的位置（字节偏移）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,  // 起始字节偏移
    pub end: usize,    // 结束字节偏移
}
```

#### TokenKind 枚举

包含以下类别：
- **特殊 token**：`Eof`, `Illegal`
- **标识符和字面量**：`Ident`, `IntLit`, `FloatLit`, `ImagLit`, `CharLit`, `StringLit`
- **关键字（25 个）**：`Break`, `Case`, `Chan`, `Const`, `Continue`, `Default`, `Defer`, `Else`, `Fallthrough`, `For`, `Func`, `Go`, `Goto`, `If`, `Import`, `Interface`, `Map`, `Package`, `Range`, `Return`, `Select`, `Struct`, `Switch`, `Type`, `Var`
- **运算符和分隔符（47 个）**：`Plus`, `Minus`, `Star`, `Slash`, `Percent`, `And`, `Or`, `Caret`, `Shl`, `Shr`, `AndNot`, `PlusEq`, `MinusEq`, `StarEq`, `SlashEq`, `PercentEq`, `AndEq`, `OrEq`, `CaretEq`, `ShlEq`, `ShrEq`, `AndNotEq`, `AndAnd`, `OrOr`, `Arrow`, `PlusPlus`, `MinusMinus`, `Eq`, `Lt`, `Gt`, `Assign`, `Not`, `NotEq`, `LtEq`, `GtEq`, `Define`, `Ellipsis`, `LParen`, `LBrack`, `LBrace`, `Comma`, `Dot`, `RParen`, `RBrack`, `RBrace`, `Semicolon`, `Colon`

#### Cursor 字符迭代器

```rust
pub struct Cursor<'src> {
    source: &'src str,
    chars: CharIndices<'src>,
    current: Option<(usize, char)>,
    eof_pos: usize,
}
```

**关键方法：**
- `current()` - 获取当前字符
- `pos()` - 获取当前位置
- `bump()` - 前进一个字符
- `peek()` - 向前看一个字符（不移动）
- `peek_nth(n)` - 向前看第 n 个字符
- `source_slice(start, end)` - 获取源文件切片

#### Lexer 主结构

```rust
pub struct Lexer<'src> {
    cursor: Cursor<'src>,
    errors: Vec<LexError>,
}

pub struct LexError {
    pub span: Span,
    pub message: String,
}
```

### 2.3 工作流程

```
源代码字符串
    ↓
Cursor (UTF-8 字符迭代)
    ↓
Lexer::next() (Iterator)
    ↓
跳过空白和注释
    ↓
根据首字符分发到扫描方法
    ↓
- scan_identifier()
- scan_number()
- scan_string()
- scan_char()
- scan_operators()
    ↓
生成 Token
    ↓
Parser 消费
```

---

## 3. 详细设计

### 3.1 标识符和关键字

**扫描规则：**
- 起始字符：ASCII 字母、下划线、或 Unicode XID_Start
- 后续字符：ASCII 字母数字下划线、或 Unicode XID_Continue
- 扫描完成后查表判断是否是关键字

**关键字列表（25 个）：**
```
break, case, chan, const, continue,
default, defer, else, fallthrough, for,
func, go, goto, if, import,
interface, map, package, range, return,
select, struct, switch, type, var
```

**预定义标识符处理：**
- `true`, `false`, `nil`, `int`, `string` 等作为普通 `Ident` 处理
- 不在词法阶段识别为特殊 token
- 符合 Go 规范（它们可以被重新声明）

**Unicode 支持：**
- 使用 `unicode-xid` crate 判断合法 Unicode 标识符字符
- 支持中文、希腊字母等：`变量`, `π`

### 3.2 数字字面量

**支持的格式：**

| 格式 | 示例 | TokenKind |
|------|------|-----------|
| 十进制整数 | `42`, `1_000_000` | IntLit |
| 十六进制 | `0x2A`, `0X2a` | IntLit |
| 八进制 | `0o52`, `0O52` | IntLit |
| 二进制 | `0b101010`, `0B101010` | IntLit |
| 浮点数 | `3.14`, `0.5` | FloatLit |
| 科学计数法 | `1.5e10`, `1E-5` | FloatLit |
| 虚数 | `0i`, `3.14i` | ImagLit |

**下划线分隔符：**
- 支持 Go 1.13+ 的下划线分隔符：`1_000_000`
- literal 保存原始字符串（包括下划线）
- 后续阶段移除下划线再解析

**词法阶段职责：**
- 识别和验证格式合法性
- 检测基本错误（如 `0x` 后缺少数字）
- **不解析数值**（literal 保存原始字符串）
- 数值解析留给语义分析阶段

**特殊处理：**
- `0..10`：整数 `0` 后跟 `..` 运算符，不是浮点数 `0.`
- 需要向前看判断 `.` 后是否是 `.`

### 3.3 字符串和字符字面量

#### 解释型字符串 `"..."`

**特点：**
- 可以包含转义序列：`\n`, `\t`, `中`, `\"`, `\\`
- 不能包含未转义的换行符
- literal 保存原始文本（包括引号和转义序列）

**词法阶段处理：**
- 识别转义序列 `\`，跳过下一个字符
- 不解析转义序列（保留原始 `\n`）
- 检测未闭合和非法换行错误

**示例：**
```go
"hello\nworld"  → literal: Some("\"hello\\nworld\"")
```

#### 原始字符串 `` `...` ``

**特点：**
- 可以包含任意字符（包括换行）
- 没有转义序列
- literal 保存原始文本（包括反引号）

**示例：**
```go
`raw
string`  → literal: Some("`raw\nstring`")
```

#### 字符字面量 `'...'`

**特点：**
- 表示单个 Unicode 码点（rune）
- 可以包含转义序列：`'\n'`, `'中'`
- 不能包含未转义的换行符
- literal 保存原始文本（包括单引号）

**词法阶段检测：**
- 空字符字面量 `''` 是错误
- 未闭合是错误
- 多个字符是合法的（语义分析阶段检查）

**示例：**
```go
'a'     → literal: Some("'a'")
'\n'    → literal: Some("'\\n'")
'中'    → literal: Some("'中'")
```

### 3.4 运算符和分隔符

**分类和优先级：**

| 类别 | Token |
|------|-------|
| 单字符 | `+`, `-`, `*`, `/`, `%`, `&`, `\|`, `^`, `<`, `>`, `=`, `!`, `(`, `)`, `[`, `]`, `{`, `}`, `,`, `;`, `:`, `.` |
| 两字符 | `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `\|=`, `^=`, `<<`, `>>`, `&&`, `\|\|`, `<-`, `++`, `--`, `==`, `!=`, `<=`, `>=`, `:=`, `&^` |
| 三字符 | `<<=`, `>>=`, `&^=`, `...` |

**扫描策略：**
- 每个运算符家族一个方法（如 `scan_plus` 处理 `+`, `+=`, `++`）
- 使用向前看（`peek()`）判断多字符运算符
- 贪心匹配（最长匹配优先）

**复杂案例：**
- `&`：可能是 `&`, `&=`, `&&`, `&^`, `&^=`
- `<`：可能是 `<`, `<=`, `<<`, `<<=`, `<-`
- `...`：需要向前看两个字符

### 3.5 注释处理

**行注释 `// ...`：**
- 从 `//` 开始到行尾
- 完全跳过，不生成 token

**块注释 `/* ... */`：**
- 从 `/*` 开始到 `*/` 结束
- 可以嵌套换行
- 完全跳过，不生成 token
- 检测未闭合错误

**编译指令注释：**
- `//go:noinline`, `//go:build` 等
- Phase 1 作为普通注释跳过
- Phase 3+ 再支持

### 3.6 空白字符处理

**空白字符定义：**
- 使用 Rust 的 `char::is_whitespace()`
- 包括：空格、制表符、换行符、回车符等

**处理方式：**
- 完全跳过，不生成 token
- 作为 token 之间的分隔符

### 3.7 错误处理和恢复

**错误类型：**
- 非法字符：不能识别的字符
- 未闭合的字符串/字符/注释
- 字符串/字符中的非法换行
- 空字符字面量
- 十六进制/八进制/二进制缺少数字

**错误恢复策略：**
- 记录错误到 `errors: Vec<LexError>`
- 生成 `Illegal` token 或对应的字面量 token
- 继续扫描，不中断
- 允许一次编译发现多个问题

**示例：**
```go
package @ main
```
- 生成 token：`Package`, `Illegal`(@), `Ident`(main), `Eof`
- 记录 1 个错误：`illegal character: '@'`

---

## 4. 接口设计

### 4.1 公共 API

```rust
// 创建词法分析器
pub fn Lexer::new(source: &str) -> Lexer

// Iterator 接口
impl Iterator for Lexer {
    type Item = Token;
    fn next(&mut self) -> Option<Token>;
}

// 获取错误
pub fn Lexer::errors(&self) -> &[LexError]
```

### 4.2 使用示例

```rust
use lexer::{Lexer, TokenKind};

let source = r#"
package main

func main() {
    x := 42
    println(x)
}
"#;

let mut lexer = Lexer::new(source);

// 方式 1：手动迭代
while let Some(token) = lexer.next() {
    if token.kind == TokenKind::Eof {
        break;
    }
    println!("{:?}", token);
}

// 方式 2：for 循环
for token in Lexer::new(source) {
    if token.kind == TokenKind::Eof {
        break;
    }
    println!("{:?}", token);
}

// 检查错误
for error in lexer.errors() {
    eprintln!("Error at {:?}: {}", error.span, error.message);
}
```

---

## 5. 测试策略

### 5.1 单元测试

**测试覆盖：**
- 关键字识别
- 标识符（ASCII 和 Unicode）
- 数字字面量（所有进制和格式）
- 字符串和字符字面量
- 运算符和分隔符（包括多字符）
- 注释跳过
- 错误恢复
- 边界条件（空文件、EOF 等）

**测试组织：**
```rust
#[cfg(test)]
mod tests {
    #[test] fn test_keywords() { ... }
    #[test] fn test_identifiers() { ... }
    #[test] fn test_unicode_identifiers() { ... }
    #[test] fn test_integers() { ... }
    #[test] fn test_floats() { ... }
    #[test] fn test_hex_oct_bin() { ... }
    #[test] fn test_strings() { ... }
    #[test] fn test_chars() { ... }
    #[test] fn test_operators() { ... }
    #[test] fn test_comments() { ... }
    #[test] fn test_error_recovery() { ... }
    #[test] fn test_edge_cases() { ... }
}
```

### 5.2 集成测试

**测试文件：**
- `tests/lexer/hello_world.go` - 简单 Hello World 程序
- `tests/lexer/all_tokens.go` - 包含所有 token 类型
- `tests/lexer/unicode.go` - Unicode 标识符测试
- `tests/lexer/numbers.go` - 各种数字格式
- `tests/lexer/strings.go` - 字符串和字符测试
- `tests/lexer/errors.go` - 错误恢复测试

**验证方式：**
- Golden test：对比 token 流与期望输出
- 错误数量和位置验证
- 与 Go 官方编译器对比（可选）

### 5.3 属性测试

**使用 proptest 或 quickcheck：**
- 随机生成合法 Go 代码片段
- 验证 lexer 不会 panic
- 验证所有输入都能生成 token 流（包括 Illegal）

---

## 6. 实现计划

### 6.1 实现步骤

**第 1 步：基础框架**
- 实现 `Token`, `TokenKind`, `Span` 定义
- 实现 `Cursor` 字符迭代器
- 实现 `Lexer` 基本结构和 Iterator trait
- 简单测试（空文件、单个 token）

**第 2 步：标识符和关键字**
- 实现 `scan_identifier()`
- 实现关键字映射表
- 添加 Unicode 支持（unicode-xid）
- 测试

**第 3 步：数字字面量**
- 实现 `scan_number()` 和各种进制
- 支持浮点数、科学计数法、虚数
- 支持下划线分隔符
- 测试

**第 4 步：字符串和字符**
- 实现 `scan_string()`, `scan_raw_string()`, `scan_char()`
- 转义序列识别（不解析）
- 错误检测
- 测试

**第 5 步：运算符和分隔符**
- 实现所有运算符扫描方法
- 处理多字符运算符的向前看
- 测试

**第 6 步：注释和空白**
- 实现注释跳过
- 完善空白处理
- 测试

**第 7 步：错误处理**
- 完善错误收集
- 测试错误恢复
- 边界条件测试

**第 8 步：集成测试**
- 编写集成测试文件
- Golden test
- 完善文档

### 6.2 时间估算

| 步骤 | 预计时间 | 说明 |
|------|---------|------|
| 基础框架 | 0.5 天 | Token 定义、Cursor、Lexer 结构 |
| 标识符和关键字 | 0.5 天 | 包括 Unicode 支持 |
| 数字字面量 | 1 天 | 各种进制、浮点数、虚数 |
| 字符串和字符 | 0.5 天 | 三种字面量类型 |
| 运算符和分隔符 | 0.5 天 | 47 个运算符 |
| 注释和空白 | 0.5 天 | 两种注释 |
| 错误处理 | 0.5 天 | 错误收集和恢复 |
| 集成测试和文档 | 1 天 | Golden test、文档 |
| **总计** | **5 天** | |

---

## 7. 依赖关系

### 7.1 外部依赖

```toml
[dependencies]
unicode-xid = "0.2"  # Unicode 标识符判断
```

### 7.2 内部依赖

- **当前阶段**：无内部依赖（lexer 是第一个实现的模块）
- **后续阶段**：
  - `common` crate 提供 `DiagnosticEngine`（替换当前的 `Vec<LexError>`）
  - `common` crate 提供 `SourceMap`（字节偏移 → 行列号转换）

---

## 8. 性能考虑

### 8.1 性能目标

**Phase 1 目标：**
- 正确性优先，性能其次
- 能够在合理时间内扫描小型到中型文件（<10,000 行）

**后续优化方向：**
- 数字扫描可以改为直接操作字节（避免 UTF-8 解码开销）
- 使用 `&str` 引用代替 `String`（零拷贝）
- 字符串池（String Interning）

### 8.2 内存使用

**当前设计：**
- 每个 Token 约 40-80 字节（取决于 literal 长度）
- Iterator-based 不会一次性存储所有 token
- 内存使用与当前扫描位置相关，而非文件大小

**优化方向：**
- 零拷贝：Token.literal 使用 `&'src str` 引用源文件
- 字符串池：复用相同字面量的存储

---

## 9. 未来扩展

### 9.1 Phase 2+ 功能

- **注释附加到 AST**：支持 godoc 文档生成
- **编译指令注释**：`//go:noinline`, `//go:build` 等
- **SourceMap 集成**：与 `common` crate 集成，提供行列号查询
- **零拷贝优化**：Token.literal 使用 `&'src str`
- **字符串池**：使用 Symbol 代替 String

### 9.2 工具支持

- **Token 格式化输出**：用于调试和可视化
- **Token 流序列化**：保存和加载 token 流
- **LSP 集成**：为编辑器提供语法高亮支持

---

## 10. 参考资料

### 10.1 Go 语言规范

- [Go 语言规范 - 词法元素](https://go.dev/ref/spec#Lexical_elements)
- [Go 语言规范 - 标识符](https://go.dev/ref/spec#Identifiers)
- [Go 语言规范 - 字面量](https://go.dev/ref/spec#Literals)

### 10.2 参考实现

- **Go 官方编译器**：`src/cmd/compile/internal/syntax/scanner.go`
- **Rust 编译器**：`compiler/rustc_lexer/src/lib.rs`
- **TypeScript 编译器**：`src/compiler/scanner.ts`

### 10.3 相关标准

- [Unicode Standard Annex #31](https://unicode.org/reports/tr31/) - Unicode 标识符和模式语法
- [unicode-xid crate](https://docs.rs/unicode-xid/) - XID_Start/XID_Continue 实现

---

## 11. 总结

本设计文档描述了 Go 编译器词法分析器的完整实现方案，采用：

- **Iterator-based 架构**：懒扫描，符合 Rust 惯用法
- **完整的 Go 1.27 支持**：所有 token 类型、Unicode、各种字面量格式
- **错误恢复**：收集所有错误，不中断扫描
- **清晰的模块划分**：职责单一，易于测试和维护
- **渐进式优化**：Phase 1 保持简单，后续阶段优化性能

**下一步：** 使用 `writing-plans` skill 创建详细的实现计划。

---

**文档状态**：✅ 完成，待审核
