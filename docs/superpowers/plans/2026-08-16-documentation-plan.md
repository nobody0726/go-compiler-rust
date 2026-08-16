# 代码文档生成计划

## 目标

为Go编译器项目的所有代码（Lexer、AST、Parser）生成详细的文档注释，解释：
1. 每个类型/结构的用途和在编译器中的角色
2. 每个方法/函数的功能、参数、返回值
3. 设计决策和实现细节
4. 使用示例

## 文档风格

- 使用中文撰写，面向不熟悉编译器的读者
- 解释"为什么"这样设计，而不仅仅是"是什么"
- 包含具体例子说明概念
- 引用编译原理术语并解释

## 任务列表

### Task 1: Lexer Crate 文档

**文件：**
- `crates/lexer/src/lib.rs` - crate级文档
- `crates/lexer/src/token.rs` - Token、TokenKind、Span文档
- `crates/lexer/src/cursor.rs` - Cursor文档
- `crates/lexer/src/keywords.rs` - 关键字查找文档
- `crates/lexer/src/lexer.rs` - Lexer主结构文档

**重点：**
- 词法分析在编译器中的位置
- 为什么需要Token、Span等概念
- UTF-8处理的必要性
- 错误恢复策略

### Task 2: AST Crate 文档

**文件：**
- `crates/ast/src/lib.rs` - crate级文档，解释AST概念
- `crates/ast/src/expr.rs` - 表达式节点文档
- `crates/ast/src/stmt.rs` - 语句节点文档
- `crates/ast/src/decl.rs` - 声明节点文档
- `crates/ast/src/file.rs` - 顶层文件结构文档

**重点：**
- 什么是AST，为什么需要它
- rustc风格的设计选择（枚举+外层包装）
- 各种节点类型的区别和用途
- AST在编译流程中的位置

### Task 3: Parser Crate 文档

**文件：**
- `crates/parser/src/lib.rs` - crate级文档
- `crates/parser/src/error.rs` - 错误处理文档
- `crates/parser/src/parser.rs` - Parser核心结构文档
- `crates/parser/src/expr.rs` - 表达式解析文档（重点：Pratt parsing）
- `crates/parser/src/stmt.rs` - 语句解析文档
- `crates/parser/src/decl.rs` - 声明解析文档

**重点：**
- 递归下降解析原理
- Pratt parsing如何处理优先级
- 错误恢复的同步点策略
- Parser如何消费Token并构建AST

## 文档模板

### 类型/结构文档模板

```rust
/// [类型名称]
///
/// ## 在编译器中的作用
/// [这个类型在编译流程中处于什么位置，解决什么问题]
///
/// ## 设计决策
/// [为什么这样设计，有哪些权衡]
///
/// ## 示例
/// ```
/// [代码示例]
/// ```
///
/// ## 相关概念
/// - [相关的编译原理术语]
/// - [与其他组件的关系]
```

### 方法文档模板

```rust
/// [方法功能简述]
///
/// ## 工作原理
/// [详细解释这个方法做了什么，如何做的]
///
/// ## 参数
/// - `param1`: [参数说明]
///
/// ## 返回值
/// [返回值说明，包括错误情况]
///
/// ## 示例
/// ```
/// [使用示例]
/// ```
///
/// ## 注意事项
/// [边界情况、性能考虑等]
```

## 实施步骤

每个Task的步骤：
1. 阅读现有代码，理解设计意图
2. 为每个公开类型添加详细文档
3. 为每个公开方法添加详细文档
4. 为重要的私有方法添加注释
5. 在crate级别添加整体说明和使用指南
6. 运行 `cargo doc --open` 验证文档
7. Commit

## 预期成果

- 完整的rustdoc文档
- 每个公开API都有中文说明
- 包含15-20个代码示例
- 解释了主要的编译器概念
- 可以通过 `cargo doc` 生成HTML文档供阅读
