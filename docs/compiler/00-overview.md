# Go 编译器端到端梳理：概览

## 1. 目标

本文档集用于梳理 Go 1.27rc3 工具链中“把 Go 源码编译成可执行文件”的完整链路，重点不是逐行复述源码，而是整理：

- 各阶段职责和边界；
- 阶段间传递的核心数据结构；
- 关键入口函数和源码位置；
- 目标文件格式和 Linux ELF 生成路径；
- 面向后续重写时的模块划分和测试策略。

## 2. 目标实现语言

本次梳理默认的后续重写语言为 **Rust**。

选择原因：

- 代数类型和模式匹配适合表达 AST、IR、SSA；
- 内存安全降低大型编译器重写的维护风险；
- 性能和 C++ 同一量级；
- Cargo 的构建、测试和文档工具链更适合长期演进。

但 `00` 到 `08` 文档保持语言无关。若最终改用 C++、Zig 或其他语言，主要修改 `10-language-decision-and-rust-mapping.md`。

## 3. 梳理范围

### 3.1 核心范围

- `go-go1.27rc3/src/cmd/compile`：Go 编译器。
- `go-go1.27rc3/src/cmd/internal/obj`：机器码编码和目标文件写入。
- `go-go1.27rc3/src/cmd/internal/goobj`：Go object file 格式。
- `go-go1.27rc3/src/cmd/internal/objabi`：对象文件、ABI、重定位等共享定义。
- `go-go1.27rc3/src/cmd/link`：链接器和最终 ELF/Mach-O/PE 输出。
- `go-go1.27rc3/src/cmd/internal/archive`：archive 容器。
- `go-go1.27rc3/src/cmd/internal/dwarf`：DWARF 调试信息。
- `go-go1.27rc3/src/cmd/internal/buildid`：build id。
- `go-go1.27rc3/src/cmd/internal/sys`：架构描述。

### 3.2 暂不深挖

- `runtime` 内部实现；
- `cmd/go` 的构建调度逻辑；
- `cmd/asm` 的汇编源码前端；
- 每个非 amd64 架构的全部指令编码细节。

架构相关内容以 Linux/amd64 为主线展开，其他架构只梳理共同接口和差异。

## 4. 端到端主链路

```mermaid
flowchart LR
    SRC["Go 源码"] --> PARSER["syntax 词法/语法分析"]
    PARSER --> TYPES2["types2 类型检查"]
    TYPES2 --> UNIFIED["Unified IR 编码/解码"]
    UNIFIED --> IR["ir / types 编译器 IR"]
    IR --> MIDDLE["devirtualize / inline / escape / walk"]
    MIDDLE --> SSA["ssagen -> ssa.Func"]
    SSA --> OBJ["cmd/internal/obj: obj.Prog / LSym"]
    OBJ --> GOOBJ["goobj 文件 + export data"]
    GOOBJ --> LINK["cmd/link loader / symbol / relocation"]
    LINK --> ELF["ld/elf.go: Linux ELF"]
```

对应阶段表：

| 阶段 | 负责代码 | 输入 | 输出 |
|---|---|---|---|
| 解析 | `cmd/compile/internal/syntax` | Go 源文件 | `syntax.File` |
| 类型检查 | `cmd/compile/internal/types2` | `syntax.File` | 类型化 AST |
| IR 构造 | `cmd/compile/internal/noder` | 类型化 AST | `ir.Package` / `ir.Func` |
| 中间优化 | `inline`、`devirtualize`、`escape` | `ir.Func` | 优化后的 `ir.Func` |
| 降级 | `walk` | 优化后 IR | 简化后的 IR |
| SSA | `ssagen`、`ssa` | `ir.Func` | `ssa.Func` |
| 机器码/目标文件 | `cmd/internal/obj`、`goobj` | `ssa.Func` -> `obj.Prog` | goobj/archive |
| 链接 | `cmd/link` | 多个 goobj/archive | 链接器符号图 |
| ELF 输出 | `cmd/link/internal/ld/elf.go` | 链接器段/节 | Linux ELF |

## 5. 编译器入口与主流程

编译器入口：

- `go-go1.27rc3/src/cmd/compile/main.go`
  - 根据 `GOARCH` 选择架构初始化函数。
  - 调用 `gc.Main(archInit)`。

`gc.Main` 位于：

- `go-go1.27rc3/src/cmd/compile/internal/gc/main.go`

主要顺序如下：

1. 初始化 `obj.Link`、架构信息、伪包和类型系统。
2. `noder.LoadPackage` 解析并类型检查输入。
3. `ssagen.InitConfig` 初始化 SSA 配置。
4. `interleaved.DevirtualizeAndInlinePackage` 做去虚拟化和内联。
5. `noder.MakeWrappers`、ABI wrapper、dead locals、escape analysis 等中间处理。
6. `reflectdata.WriteRuntimeTypes` 和顶层声明处理。
7. `compileFunctions` 对每个 `ir.Func` 调用 `ssagen.Compile`。
8. `dumpdata` 和 `dumpobj` 写导出数据与 goobj 文件。

## 6. 关键术语

- **gc**：Go compiler，与垃圾回收 GC 无关。
- **Unified IR**：当前编译器导入/导出和 IR 构造使用的统一序列化表示。
- **goobj**：Go 工具链自己的对象文件格式。
- **obj.Prog**：`cmd/internal/obj` 中描述单条机器指令的中间表示。
- **obj.LSym**：写入对象文件的链接器符号。
- **loader.Sym**：`cmd/link` 内部全局符号索引。
- **ELF**：Linux 和其他 ELF 系统使用的可执行文件格式。

## 7. 文档结构

- [01-frontend.md](01-frontend.md)
- [02-ir.md](02-ir.md)
- [03-middleend.md](03-middleend.md)
- [04-ssa-codegen.md](04-ssa-codegen.md)
- [05-object-format.md](05-object-format.md)
- [06-link-elf.md](06-link-elf.md)
- [07-interface-contracts.md](07-interface-contracts.md)
- [08-module-boundaries.md](08-module-boundaries.md)
- [09-testing-strategy.md](09-testing-strategy.md)
- [10-language-decision-and-rust-mapping.md](10-language-decision-and-rust-mapping.md)

## 8. 路径约定

除非另有说明，本文档中的相对路径均以仓库根目录 `go_compiler_cpp/` 为基准。

例如：

```text
go-go1.27rc3/src/cmd/compile/internal/ir/node.go
```

对应绝对路径：

```text
/Users/yhome/workspace/source_code/go_compiler_cpp/go-go1.27rc3/src/cmd/compile/internal/ir/node.go
```
