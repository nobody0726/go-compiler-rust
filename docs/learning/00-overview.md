# 编译器原理概览

本文档是对编译器基本原理的学习总结，为后续各阶段的深入学习奠定基础。

## 什么是编译器？

编译器是将一种编程语言（源语言）编写的程序转换为另一种语言（目标语言）的程序的软件。

**典型流程**：
```
源程序 → [编译器] → 目标程序
```

**关键特征**：
- **语义保持**：目标程序的行为与源程序一致
- **错误检测**：发现源程序中的错误
- **优化**：生成更高效的目标代码

## 编译器的结构

编译器通常分为两大部分：**前端（Frontend）** 和 **后端（Backend）**，中间通过 **中间表示（IR）** 连接。

```
源代码
  ↓
┌─────────────┐
│   前端      │  - 与源语言相关
│             │  - 分析源代码
│  · 词法分析 │
│  · 语法分析 │
│  · 语义分析 │
└──────┬──────┘
       ↓
   中间表示 (IR)
       ↓
┌──────────────┐
│    中端      │  - 语言无关的优化
│              │  - IR 到 IR 转换
│  · 优化      │
│  · 转换      │
└──────┬───────┘
       ↓
   优化后 IR
       ↓
┌──────────────┐
│    后端      │  - 与目标机器相关
│              │  - 生成机器码
│  · 指令选择  │
│  · 寄存器分配│
│  · 代码发射  │
└──────┬───────┘
       ↓
   目标代码
```

### 为什么需要这种结构？

**优点**：
1. **模块化**：每个阶段职责单一，便于开发和维护
2. **可重用性**：前端可以对接不同后端，后端可以对接不同前端
3. **优化空间**：在 IR 层面进行通用优化

**示例**：
- GCC 和 LLVM 都采用这种结构
- LLVM IR 可以被多种语言的前端使用（C/C++/Rust/Swift/...）
- LLVM 后端可以生成多种目标架构的代码（x86/ARM/RISC-V/...）

## 编译器的各个阶段

### 1. 词法分析（Lexical Analysis / Scanning）

**目标**：将字符流转换为 Token 流。

**输入**：源代码字符串
```go
func main() {
    x := 42
}
```

**输出**：Token 流
```
KEYWORD(func) IDENT(main) LPAREN RPAREN LBRACE
    IDENT(x) DEFINE INT(42)
RBRACE
```

**关键概念**：
- **Token**：词法单元，如关键字、标识符、字面量、运算符
- **词素（Lexeme）**：Token 的实际字符串值
- **模式（Pattern）**：Token 的规则描述（通常用正则表达式）

**常见实现方法**：
- 手写词法分析器（递归下降）
- 词法生成器（lex/flex）
- 有限自动机（DFA）

**我们的选择**：手写词法分析器，因为 Go 的词法规则相对简单，手写更灵活。

---

### 2. 语法分析（Syntax Analysis / Parsing）

**目标**：根据语法规则构建抽象语法树（AST）。

**输入**：Token 流

**输出**：AST（抽象语法树）
```
FuncDecl
├─ Name: "main"
├─ Params: []
└─ Body:
   └─ AssignStmt
      ├─ Lhs: Ident("x")
      └─ Rhs: IntLit(42)
```

**关键概念**：
- **语法规则（Grammar）**：定义语言的结构，通常用 BNF 或 EBNF 表示
- **语法树（Parse Tree）**：完全反映语法推导的树
- **抽象语法树（AST）**：去除语法细节，保留语义信息的树

**常见实现方法**：
- 递归下降解析器（手写，适合 LL 文法）
- 表驱动解析器（LR/LALR，适合复杂文法）
- 解析器生成器（yacc/bison）

**我们的选择**：递归下降解析器，因为：
- Go 语法适合递归下降
- 易于理解和实现
- 错误恢复更灵活

---

### 3. 语义分析（Semantic Analysis）

**目标**：检查程序的语义正确性，构建类型信息。

**主要任务**：
1. **名称解析（Name Resolution）**：将标识符绑定到其声明
2. **类型检查（Type Checking）**：验证类型使用是否正确
3. **作用域管理（Scope Management）**：处理变量作用域
4. **常量求值（Constant Evaluation）**：编译期计算常量表达式

**示例错误检测**：
```go
var x int = "hello"  // 类型错误
fmt.Println(y)       // 未定义的变量
```

**输出**：Typed AST（带类型信息的 AST）

**关键数据结构**：
- **符号表（Symbol Table）**：存储标识符及其属性
- **类型表（Type Table）**：存储类型信息
- **作用域链（Scope Chain）**：管理嵌套作用域

---

### 4. 中间表示（Intermediate Representation, IR）

**目标**：提供语言无关的程序表示，便于优化和代码生成。

**为什么需要 IR？**
- 分离前端和后端
- 便于进行通用优化
- 同一个 IR 可以生成多种目标代码

**常见 IR 形式**：
1. **高级 IR（HIR）**：接近源语言，保留高层语义
2. **中级 IR（MIR）**：三地址码，显式控制流
3. **低级 IR（LIR/SSA）**：接近目标机器，适合优化

**三地址码示例**：
```
// 源码: z = x + y * 2
t1 = y * 2
t2 = x + t1
z = t2
```

**SSA（Static Single Assignment）形式**：
- 每个变量只赋值一次
- 便于数据流分析和优化
- 使用 φ 函数合并不同控制流路径的值

---

### 5. 优化（Optimization）

**目标**：在保持语义的前提下，提高程序性能或减小代码体积。

**优化级别**：
1. **机器无关优化**：在 IR 层面，如常量折叠、死代码消除
2. **机器相关优化**：针对目标架构，如指令调度、寄存器分配

**常见优化技术**：

**局部优化**（单个基本块内）：
- 常量折叠：`x = 2 + 3` → `x = 5`
- 常量传播：已知变量值的传播
- 代数简化：`x * 1` → `x`

**全局优化**（整个函数）：
- 公共子表达式消除（CSE）
- 死代码消除（DCE）
- 复制传播

**过程间优化**：
- 内联：将函数调用替换为函数体
- 去虚拟化：将虚函数调用转为直接调用
- 逃逸分析：决定变量在栈还是堆分配

**循环优化**：
- 循环不变量外提
- 循环展开
- 强度削弱：`i * 4` → `i << 2`

---

### 6. 代码生成（Code Generation）

**目标**：将 IR 转换为目标机器代码。

**主要任务**：

#### 6.1 指令选择（Instruction Selection）
将 IR 指令映射到目标机器指令。

**示例**（x86-64）：
```
// IR: z = x + y
// 机器码:
mov rax, [x]
add rax, [y]
mov [z], rax
```

**方法**：
- 模式匹配（Tree pattern matching）
- 贪心算法（Maximal munch）
- 动态规划（BURS）

#### 6.2 寄存器分配（Register Allocation）
将无限的虚拟寄存器映射到有限的物理寄存器。

**挑战**：寄存器数量有限（x86-64 有 16 个通用寄存器）

**方法**：
- 线性扫描（Linear Scan）：快速但质量一般
- 图着色（Graph Coloring）：质量好但慢

**Spilling**：当寄存器不够时，将变量保存到内存（栈）

#### 6.3 代码发射（Code Emission）
生成最终的机器码或汇编代码。

**输出格式**：
- 汇编文本（.s 文件）
- 目标文件（.o 文件，包含机器码和元数据）

---

### 7. 链接（Linking）

**目标**：将多个目标文件组合成可执行文件。

**主要任务**：
1. **符号解析（Symbol Resolution）**：将引用绑定到定义
2. **重定位（Relocation）**：修正地址引用
3. **死代码消除（Dead Code Elimination）**：删除未使用的代码

**链接类型**：
- **静态链接**：所有代码嵌入可执行文件
- **动态链接**：运行时加载共享库

**Go 编译器**：通常使用静态链接，生成单个可执行文件。

---

## 数据流：从源码到可执行文件

让我们用一个完整的例子走一遍整个流程：

### 源代码
```go
package main

func main() {
    x := 40
    y := 2
    z := x + y
    println(z)
}
```

### 1. 词法分析 → Token 流
```
PACKAGE IDENT(main)
FUNC IDENT(main) LPAREN RPAREN LBRACE
    IDENT(x) DEFINE INT(40)
    IDENT(y) DEFINE INT(2)
    IDENT(z) DEFINE IDENT(x) PLUS IDENT(y)
    IDENT(println) LPAREN IDENT(z) RPAREN
RBRACE
```

### 2. 语法分析 → AST
```
Package(main)
└─ FuncDecl(main)
   └─ BlockStmt
      ├─ AssignStmt: x := 40
      ├─ AssignStmt: y := 2
      ├─ AssignStmt: z := x + y
      └─ ExprStmt: println(z)
```

### 3. 语义分析 → Typed AST
```
Package(main)
└─ FuncDecl(main) : () -> ()
   └─ BlockStmt
      ├─ AssignStmt: x:int := 40:int
      ├─ AssignStmt: y:int := 2:int
      ├─ AssignStmt: z:int := (x:int + y:int):int
      └─ ExprStmt: println(z:int)
```

### 4. IR 生成 → MIR
```
func main:
  BB0:
    x = 40
    y = 2
    t1 = x + y
    z = t1
    call println(z)
    ret
```

### 5. SSA 转换
```
func main:
  BB0:
    x_0 = 40
    y_0 = 2
    t1_0 = x_0 + y_0
    z_0 = t1_0
    call println(z_0)
    ret
```

### 6. 优化（常量折叠 + 传播）
```
func main:
  BB0:
    call println(42)  // x + y = 40 + 2 = 42
    ret
```

### 7. 代码生成 → x86-64 汇编
```asm
main:
    push rbp
    mov rbp, rsp
    mov edi, 42      ; println 参数
    call println
    pop rbp
    ret
```

### 8. 链接 → ELF 可执行文件
```
ELF Header
Program Headers
.text section (机器码)
.data section (数据)
Symbol Table
...
```

---

## 关键概念总结

### 语法树的类型

1. **具体语法树（CST/Parse Tree）**：完整反映语法推导
2. **抽象语法树（AST）**：去除语法细节，保留语义
3. **类型化 AST（Typed AST）**：附带类型信息的 AST

### IR 的类型

1. **高级 IR（HIR）**：接近源语言，保留结构信息
2. **中级 IR（MIR）**：三地址码，显式控制流
3. **SSA IR**：静态单赋值，便于优化
4. **低级 IR（LIR）**：接近机器码

### 基本块和控制流图

**基本块（Basic Block）**：
- 只有一个入口（第一条指令）
- 只有一个出口（最后一条指令）
- 顺序执行，无分支

**控制流图（CFG）**：
- 节点是基本块
- 边是控制流转移
- 用于优化和分析

### 数据流分析

在 IR 上进行的分析，用于优化和错误检测：
- **到达定值分析**：哪些赋值可能到达某个使用点
- **活跃变量分析**：哪些变量在某点之后还会被使用
- **可用表达式分析**：哪些表达式的值仍然有效

---

## 编译器设计的权衡

### 编译速度 vs 代码质量
- **快速编译**：少量优化，适合开发阶段
- **高质量代码**：大量优化，适合生产环境

**Go 的选择**：快速编译，生产环境也能快速迭代

### 单遍 vs 多遍
- **单遍**：快，但限制语言设计（不能前向引用）
- **多遍**：慢，但更灵活

**我们的选择**：多遍，支持前向引用

### 手写 vs 生成器
- **手写**：灵活，可以优化错误恢复
- **生成器**：快速，适合复杂文法

**我们的选择**：手写前端，学习价值更高

---

## 参考编译器架构

### Go 官方编译器
- **前端**：cmd/compile/internal/syntax（词法、语法）
- **中端**：cmd/compile/internal/gc（类型检查、IR）
- **后端**：cmd/compile/internal/ssa（SSA 优化）、cmd/compile/internal/[arch]（代码生成）

### GCC
- **前端**：多种语言前端（C/C++/Fortran/...）
- **中端**：GIMPLE（高级 IR）+ RTL（寄存器传输语言）
- **后端**：多种目标架构

### LLVM
- **前端**：Clang（C/C++）、rustc（Rust）等
- **中端**：LLVM IR + 优化 pass
- **后端**：多种目标架构

---

## 学习资源

### 经典教材
1. **《编译原理》（龙书）**：系统全面，理论深入
2. **《现代编译原理》（虎书）**：侧重实现，ML 语言
3. **《Engineering a Compiler》**：工程实践，现代技术

### 在线资源
1. **Crafting Interpreters**：从零实现解释器，易懂
2. **Stanford CS143**：斯坦福编译原理课程
3. **rustc Dev Guide**：Rust 编译器开发指南

### 参考实现
1. **Go 官方编译器**：src/cmd/compile
2. **TinyGo**：简化版 Go 编译器
3. **Cranelift**：Rust 编写的代码生成器

---

## 下一步

完成概览学习后，按照开发计划：

1. **阶段 1.1：词法分析**
   - 学习词法分析原理（正则表达式、DFA）
   - 实现 Go 词法分析器
   - 编写学习笔记：`01-lexical-analysis.md`

2. **阶段 1.2：语法分析**
   - 学习语法分析原理（递归下降、LL/LR）
   - 实现 Go 语法分析器
   - 编写学习笔记：`02-parsing.md`

3. **继续后续阶段...**

---

**学习检查点**：

- [ ] 理解编译器的整体结构（前端-中端-后端）
- [ ] 能够解释每个编译阶段的作用
- [ ] 理解 IR 的作用和不同层次
- [ ] 理解基本块和控制流图的概念
- [ ] 了解常见的优化技术
- [ ] 知道如何在实现中应用这些概念

---

**参考文献**：
- Aho, A. V., et al. "Compilers: Principles, Techniques, and Tools" (龙书)
- Appel, A. W. "Modern Compiler Implementation in ML" (虎书)
- Cooper, K. D., & Torczon, L. "Engineering a Compiler"
- Go 语言规范：https://go.dev/ref/spec
- Go 编译器设计：src/cmd/compile/README.md
