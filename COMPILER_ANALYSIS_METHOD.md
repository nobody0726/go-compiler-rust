# Go 编译器端到端梳理方法

## 1. 目标

本文件总结“梳理 Go 语言编译器及相关工具链”的方法，用于后续重写编译器。

核心目标是：

- 不遗漏 Go 语言的关键语义；
- 不把当前编译器实现误认为语言设计；
- 能从需求推导出编译器模块边界；
- 能用测试和源码验证覆盖完整性。

## 2. 核心原则

不能从源码目录反推语言设计，也不能只扫描测试反推需求。

正确顺序是：

```text
官方规范
  -> 语言目标
  -> 语义模型
  -> 运行时与 ABI 契约
  -> 编译器职责
  -> 模块边界
  -> 具体实现
```

源码和测试不是需求源头，而是：

- 源码：证明当前 Go 如何实现某个需求；
- 测试：证明当前 Go 认为哪些行为是正确行为；
- 规范：定义语言“应该是什么”。

## 3. 需求来源分层

### 第 1 层：语言语义

权威来源：

- `go-go1.27rc3/doc/go_spec.html`
- `go-go1.27rc3/doc/go_mem.html`

对应在线文档：

- [The Go Programming Language Specification](https://go.dev/ref/spec)
- [The Go Memory Model](https://go.dev/ref/mem)

这层定义：

- 词法、语法；
- 类型、值、表达式、语句；
- 函数、方法、接口、泛型；
- 并发语义；
- 内存模型；
- 包初始化；
- 内建函数；
- unsafe、大小和对齐保证。

### 第 2 层：运行时与 ABI 契约

权威来源：

- `go-go1.27rc3/src/runtime/HACKING.md`
- `go-go1.27rc3/src/cmd/compile/abi-internal.md`
- `go-go1.27rc3/doc/asm.html`

这层定义：

- goroutine 和 G/M/P 调度模型；
- goroutine 栈增长；
- `nosplit` 函数；
- 写屏障和 GC 安全点；
- 栈 map 和 liveness；
- ABI0 与 ABIInternal；
- 参数和返回值传递；
- 同步和锁机制。

### 第 3 层：编译器实现约束

权威来源：

- `go-go1.27rc3/src/cmd/compile/README.md`
- `go-go1.27rc3/src/cmd/compile/internal/ssa/README.md`
- `go-go1.27rc3/src/cmd/compile/internal/noder/README.md`
- `go-go1.27rc3/src/cmd/compile/internal/types2/README.md`

这层说明当前编译器如何组织：

- 前端；
- IR 构造；
- 中间优化；
- SSA；
- 代码生成；
- 目标文件；
- 链接。

### 第 4 层：历史设计决策

权威来源：

- [Go design documents](https://go.dev/design)
- [Go proposals](https://github.com/golang/go/issues?q=is%3Aissue+label%3AProposal)
- Go release notes

这层用于理解“为什么这样设计”，尤其是：

- goroutine 和调度器；
- channel 和 select；
- GC 与写屏障；
- defer/panic/recover；
- 泛型；
- register ABI。

### 第 5 层：验证证据

验证来源：

- Go 编译器源码；
- `test/` 测试目录；
- `src/cmd/compile/internal/test/`；
- `src/internal/types/testdata/`；
- `src/cmd/internal/obj/*/` 测试；
- `src/cmd/link/` 测试；
- `src/runtime/` 测试；
- 标准库测试。

这一层不是需求来源，而是检查需求是否被实现和测试覆盖。

## 4. 需求追踪矩阵

每个功能点应进入追踪矩阵，而不是依赖人工记忆。

建议字段：

| 字段 | 说明 |
|---|---|
| 需求 ID | 稳定编号，例如 `SPEC-8.5-go` |
| 来源 | 官方文档章节、设计文档或提案 |
| 语义描述 | 该需求要求什么行为 |
| 编译器职责 | 编译器需要做什么 |
| Runtime 职责 | 运行时需要做什么 |
| 实现位置 | Go 源码中的主要文件和包 |
| 测试来源 | 对应测试文件或测试命令 |
| 是否实现细节 | 是语言语义，还是当前实现优化 |
| 覆盖状态 | 已覆盖、未覆盖、部分覆盖 |

示例：

| 需求 ID | 来源 | 语义描述 | 编译器职责 | Runtime 职责 | 实现位置 | 测试来源 |
|---|---|---|---|---|---|---|
| SPEC-8.5-go | Go spec §Go statements | `go f()` 创建并发执行 | 降低为 `runtime.newproc` 调用 | 调度新 goroutine | `walk`、`ssagen`、`runtime/proc.go` | `test/chan`、相关 fixedbugs |
| MEM-atomic | go_mem.html | atomic 操作提供同步语义 | 识别并降低 atomic 内建 | 提供原子操作 | `ssagen`、`runtime/atomic` | atomic 测试 |
| ABI-01 | abi-internal.md | 参数按寄存器或栈传递 | 生成符合 ABI 的代码 | 假设 ABI 布局 | `ssagen/abi.go` | `test/abi` |
| RT-GC-01 | runtime/HACKING.md | GC 必须知道栈上指针 | 生成 stack map 和 liveness | 扫描栈和堆 | `ssagen`、`liveness`、`runtime/mgc*` | GC 测试 |

## 5. 测试扫描与双向匹配

测试用例可以作为覆盖性证据，但不能单独作为需求来源。

### 5.1 测试资产范围

应扫描：

- `test/`：约 2732 个 Go 测试文件，包括 `fixedbugs`、`codegen`、`abi`、`dwarf`。
- `src/cmd/compile/internal/test/`：SSA、优化、常量折叠、内联、泛型等。
- `src/cmd/compile/internal/test/testdata/`：编译器测试数据。
- `src/internal/types/testdata/`：`go/types` 和 `types2` 共享测试。
- `src/cmd/internal/obj/*/`：指令编码测试。
- `src/cmd/link/` 和 `ld` 内部测试：链接、ELF、DWARF、死代码消除。
- `src/runtime/` 测试：channel、map、调度、GC、atomic、defer。

### 5.2 双向矩阵

第一张表：需求 -> 测试

| 需求 ID | 需求内容 | 相关测试文件/目录 |
|---|---|---|
| SPEC-8.5-go | `go` 语句语义 | `test/chan`、`test/fixedbugs/...` |
| MEM-atomic | atomic 内存模型 | `src/runtime/...`、相关 fixedbugs |
| ABI-01 | 参数寄存器分配 | `test/abi` |

第二张表：测试 -> 需求

| 测试文件/目录 | 期望覆盖的需求 | 是否实现细节 |
|---|---|---|
| `test/codegen/xxx.go` | 代码生成优化 | 是，可能不要求新编译器完全一致 |
| `test/fixedbugs/issue123.go` | 某个语言语义 bug | 否，必须保持一致 |
| `cmd/compile/internal/test/...` | SSA 行为 | 部分是实现细节 |

### 5.3 差异分析

完成双向匹配后，需要检查：

- 有需求但没有测试：高风险，需要补测试或深入源码验证。
- 有测试但没有需求：可能是遗漏的需求，也可能是实现细节。
- 测试只覆盖某个平台：需要标注平台差异。
- 测试只验证当前优化：不能作为语言正确性要求。

## 6. 为什么不能只靠测试保证完整覆盖

测试很重要，但不能单独作为完整覆盖依据，原因是：

1. 测试不是规范，它只描述具体输入和输出。
2. 测试集合是历史累积的，偏向 bug 回归和边界情况。
3. 有些关键契约，如 GC liveness、栈增长、preemption、race detector，普通测试可能无法完整覆盖。
4. 测试可能过度约束实现，例如要求某条汇编、某个内联或某个对象文件符号。

因此测试的作用是：

```text
规范定义需求
  -> 源码实现需求
  -> 测试固定需求
  -> 双向矩阵检查覆盖
```

## 7. 语言实现选择

默认目标语言：**Rust**。

原因：

- 代数类型和模式匹配适合 AST、IR、SSA；
- 内存安全适合大型编译器项目；
- 性能接近 C++；
- Cargo 的测试和工具链适合长期维护。

但需求分析和模块边界应保持语言无关。若最终改用 C++、Zig 或其他语言，只改变实现映射层。

## 8. 建议文档结构

```text
docs/compiler/
├── 00-official-sources.md
├── 01-language-goals.md
├── 02-semantic-model.md
├── 03-runtime-model.md
├── 04-requirements-to-compiler.md
├── 05-frontend.md
├── 06-ir-and-middleend.md
├── 07-ssa-and-codegen.md
├── 08-object-and-linker.md
├── 09-interface-contracts.md
├── 10-testing-strategy.md
└── 11-language-decision-and-rust-mapping.md
```

其中前四份是需求层，必须优先完成：

- `00-official-sources.md`：官方文档清单、章节映射和来源分层。
- `01-language-goals.md`：语言目标和非目标。
- `02-semantic-model.md`：类型、值、并发、内存、错误、泛型等语义。
- `03-runtime-model.md`：goroutine、GC、栈、channel、defer、调度器等运行时契约。
- `04-requirements-to-compiler.md`：需求追踪矩阵。

## 9. 执行步骤

建议按以下顺序执行：

1. 整理官方文档清单和章节编号。
2. 从语言规范和内存模型提取需求 ID。
3. 从 runtime/ABI 文档提取语言规范之外的需求。
4. 建立需求追踪矩阵。
5. 扫描编译器相关测试目录。
6. 建立“需求 -> 测试”和“测试 -> 需求”双向矩阵。
7. 找出未覆盖需求和实现细节型测试。
8. 再由需求推导编译器模块边界。
9. 最后生成面向实现和测试的文档。

## 10. 结论

完整覆盖功能不能只靠源码目录，也不能只靠测试扫描。

可靠的方法是：

```text
官方规范
  + 官方 ABI/runtime 文档
  + 编译器内部设计文档
  + 设计提案和历史决策
  + 全部编译器相关测试
  + 源码交叉验证
  = 高置信度的需求覆盖模型
```

其中：

- 规范负责“应该是什么”；
- 测试负责“当前版本认为什么是对的”；
- 源码负责“当前版本怎么实现”；
- 三者交叉，才能同时做到不遗漏语义、不过度绑定实现。
