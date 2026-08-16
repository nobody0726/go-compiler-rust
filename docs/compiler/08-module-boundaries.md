# 语言无关的模块边界

## 1. 目的

本文件不绑定 Rust、C++ 或 Zig，只描述重写时应如何拆分模块、模块之间如何依赖，以及关键数据归谁所有。

## 2. 模块总览

建议按以下模块拆分：

```text
compiler_frontend
compiler_types
compiler_ir
compiler_unified_ir
compiler_middleend
compiler_walk
compiler_ssa
compiler_codegen
object_format
linker_loader
linker_core
target_elf
support
```

## 3. 各模块职责

| 模块 | 对应 Go 代码 | 主要职责 |
|---|---|---|
| `compiler_frontend` | `syntax`、`types2` | 词法、语法、类型检查 |
| `compiler_types` | `cmd/compile/internal/types` | 编译器内部类型 |
| `compiler_ir` | `cmd/compile/internal/ir` | 编译器 IR |
| `compiler_unified_ir` | `noder`、`internal/pkgbits` | Unified IR 编码/解码 |
| `compiler_middleend` | `inline`、`devirtualize`、`escape` 等 | 中间优化 |
| `compiler_walk` | `walk` | 求值顺序和脱糖 |
| `compiler_ssa` | `ssa` | SSA 优化 |
| `compiler_codegen` | `ssagen`、`objw`、`obj` | IR/SSA 到机器码 |
| `object_format` | `goobj`、`archive` | 目标文件格式 |
| `linker_loader` | `cmd/link/internal/loader` | 加载对象文件、全局符号 |
| `linker_core` | `cmd/link/internal/ld` | 符号解析、重定位、布局 |
| `target_elf` | `ld/elf.go` | ELF 编码 |
| `support` | `objabi`、`sys`、`src`、`buildcfg` | 平台、位置、共享定义 |

## 4. 依赖方向

```mermaid
flowchart TD
    FE["compiler_frontend"] --> TYPES["compiler_types"]
    FE --> UIR["compiler_unified_ir"]
    UIR --> IR["compiler_ir"]
    IR --> MIDDLE["compiler_middleend"]
    MIDDLE --> WALK["compiler_walk"]
    WALK --> SSA["compiler_ssa"]
    SSA --> CODEGEN["compiler_codegen"]
    CODEGEN --> OBJFMT["object_format"]
    OBJFMT --> LOADER["linker_loader"]
    LOADER --> LINKCORE["linker_core"]
    LINKCORE --> ELF["target_elf"]
    SUPPORT["support"] --> FE
    SUPPORT --> CODEGEN
    SUPPORT --> LINKCORE
```

关键原则：

- 前端不依赖后端。
- IR 模块不知道 SSA。
- 代码生成只输出 `object_format` 数据，不直接知道 ELF。
- 链接器核心通过 `target_elf` 输出 ELF。
- `support` 是基础层，所有模块可以依赖。

## 5. 模块间接口

### 5.1 frontend -> unified_ir

输入：

- 源码文件和配置。

输出：

- 类型化语法树或 Unified IR 编码结果。

依赖：

- `compiler_types` 可作为中间表示，但注意不能与后续 IR 混淆。

### 5.2 unified_ir -> compiler_ir

输入：

- Unified IR 字节。

输出：

- `ir.Func`、`ir.Package`、内部类型。

### 5.3 compiler_ir -> middleend/walk

输入：

- `ir.Func`。

输出：

- 优化和降级后的 `ir.Func`。

### 5.4 walk -> compiler_ssa

输入：

- 简化后的 `ir.Func`。

输出：

- `ssa.Func`。

### 5.5 ssa -> codegen

输入：

- 已完成寄存器分配的 `ssa.Func`。

输出：

- 线性化的指令列表和符号/重定位信息。

### 5.6 codegen -> object_format

输入：

- 机器码、符号、重定位。

输出：

- goobj 或自定义目标文件格式。

### 5.7 object_format -> linker_loader

输入：

- 目标文件。

输出：

- 全局符号表。

### 5.8 linker_core -> target_elf

输入：

- 链接器段/节模型。

输出：

- ELF 文件字节。

## 6. 数据所有权建议

### 6.1 源码和位置信息

`support` 层统一管理源码位置：

- 文件路径；
- 行号、列号；
- 归一化后的 `-trimpath` 文件名；
- 多文件位置表。

### 6.2 类型对象

`compiler_types` 中类型对象应是共享的。建议用 arena 或全局类型表，避免跨模块多次复制。

### 6.3 IR 节点

IR 节点由 `compiler_ir` 创建和拥有。中间端只修改节点状态，不拥有源码 AST。

### 6.4 SSA 值

SSA 值属于 `compiler_ssa`，通过 ID 或索引引用，不直接引用 IR 节点；只保留位置和前端调试信息。

### 6.5 目标文件符号

`object_format` 负责把编译器生成的逻辑符号编码到目标文件。链接器 loader 重新建立自己的符号空间，不能复用编译器内部对象指针。

### 6.6 链接器符号

链接器符号由 `linker_loader` 统一分配全局 ID，相关元数据用并行数组或索引表存储。

## 7. 重写顺序建议

1. `support`：平台描述、位置信息、诊断接口。
2. `compiler_frontend`：先实现能解析简单 Go 子集。
3. `compiler_ir` + `compiler_types`：定义内部 IR 和类型。
4. `compiler_middleend` + `compiler_walk`：先保持简单，不追求所有优化。
5. `compiler_ssa` + `compiler_codegen`：先支持 amd64 基础指令。
6. `object_format`：输出最小目标文件。
7. `linker_loader` + `linker_core` + `target_elf`：生成简单 ELF。
8. 逐步扩大语法、优化和格式覆盖。

## 8. 与文档其他部分的关系

- 具体类型和入口见 [07-interface-contracts.md](07-interface-contracts.md)。
- 测试策略见 [09-testing-strategy.md](09-testing-strategy.md)。
- Rust 映射建议见 [10-language-decision-and-rust-mapping.md](10-language-decision-and-rust-mapping.md)。
