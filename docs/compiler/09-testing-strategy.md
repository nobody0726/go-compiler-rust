# 测试与差分验证策略

## 1. 目的

重写编译器最困难的是证明行为等价。本文件整理：

- 原仓库中可复用的测试资产；
- 按阶段分层的测试入口；
- 与原版 Go 工具链做差分测试的方法；
- 后续重写时可使用的验收矩阵。

## 2. 现有测试资产

### 2.1 顶层 `test` 目录

位置：

- `go-go1.27rc3/test/`

该目录包含约 2732 个 Go 测试文件，覆盖工具链和运行时。与编译器关系较密切的子目录：

- `test/fixedbugs`：大量历史回归测试。
- `test/codegen`：检查生成汇编模式的测试，对代码生成很有价值。
- `test/abi`：ABI 测试。
- `test/dwarf`：DWARF 调试信息测试。
- `test/chan`、`test/closure*`：语言特性测试。

运行方式：

```bash
go test cmd/internal/testdir
go test cmd/internal/testdir -run='Test/(file1.go|file2.go|...)'
```

### 2.2 编译器内部测试

位置：

- `go-go1.27rc3/src/cmd/compile/internal/test/`

包含 SSA、常量折叠、除法优化、接口、内联、泛型、栈布局等测试。测试数据在：

- `src/cmd/compile/internal/test/testdata/`

运行：

```bash
go test cmd/compile/internal/test
```

### 2.3 目标文件和汇编测试

位置：

- `go-go1.27rc3/src/cmd/internal/obj/`

各架构子包中有指令编码测试：

- `obj/x86/asm_test.go`
- `obj/arm64/asm_test.go`
- `obj/arm64/inst_test.go`
- `obj/riscv/asm_test.go`

### 2.4 链接器测试

位置：

- `go-go1.27rc3/src/cmd/link/`
- `go-go1.27rc3/src/cmd/link/internal/ld/*_test.go`
- `go-go1.27rc3/src/cmd/link/internal/loader/loader_test.go`
- `go-go1.27rc3/src/cmd/link/testdata/script/`

运行：

```bash
go test cmd/link/...
```

## 3. 测试分层

按实现进度分层运行：

| 层级 | 目标 | 测试来源 |
|---|---|---|
| T0 | 词法、语法、AST | `syntax` 测试、parser 测试 |
| T1 | 类型检查 | `types2` 测试、`src/internal/types/testdata` |
| T2 | IR 构造和中间优化 | `cmd/compile/internal/test`、`noder` 测试 |
| T3 | SSA 和代码生成 | `test/codegen`、`GOSSAFUNC`、`ssa` 测试 |
| T4 | 机器码和目标文件 | `cmd/internal/obj/*`、`objfile` 测试 |
| T5 | 链接和 ELF | `cmd/link` 测试、`readelf`、`objdump` |
| T6 | 端到端运行 | `test/fixedbugs`、标准库测试 |

建议每完成一个模块，先跑对应层级测试，再进入下一模块。

## 4. 官方调试和观察入口

原版工具链提供很多中间输出，可以作为 golden reference：

```bash
go tool compile -S                     # 打印汇编
go tool compile -W                     # 打印类型检查后的内部语法树
go tool compile -m=2                   # 打印内联和逃逸分析
GOSSAFUNC=Func go build                # 生成 ssa.html
go tool compile -d ssa/help            # 查看 SSA 调试阶段
go tool compile -bench=out.txt x.go    # 打印各阶段耗时
```

对应阶段：

| 阶段 | 观察方式 |
|---|---|
| 语法树 | `-W` |
| 逃逸分析/内联 | `-m` |
| SSA | `GOSSAFUNC`、`-d ssa/...` |
| 汇编 | `-S` |
| 目标文件 | `go tool objdump`、`go tool nm` |
| ELF | `readelf -h -S -l`、`objdump -d` |

## 5. 差分测试方法

### 5.1 基本思路

对同一份 Go 源码：

1. 用原版 Go 编译器处理；
2. 用重写后的实现处理；
3. 比较阶段输出或最终运行结果。

### 5.2 输出比较层级

从易到难：

1. **运行结果比较**：生成的可执行文件运行输出一致。
2. **汇编/机器码模式比较**：关键指令模式一致。
3. **符号和重定位比较**：符号、重定位语义一致。
4. **目标文件结构比较**：goobj 或自定义格式语义一致。
5. **ELF 结构比较**：section、segment、入口点、动态信息一致。

### 5.3 可字节比较与需要规范化

部分输出可能包含路径、时间戳、build id，需要规范化后再比较：

- 使用 `-trimpath` 归一化路径；
- 使用 `-buildid=` 固定 build id；
- 忽略可重定位地址差异，先比较重定位前的内容；
- 比较 ELF 时，可先比较 `readelf` 的结构摘要，而不是直接比较整个文件。

### 5.4 测试语料策略

建议从小到大扩展：

1. 手写的最小 Go 文件；
2. `test/codegen` 中的代表性用例；
3. `test/fixedbugs` 中的历史回归用例；
4. 标准库中的小包；
5. 标准库更大范围，最后做端到端 bootstrap。

## 6. 验收矩阵

| 模块 | 官方测试入口 | 对照输出 | 是否可字节比较 | 当前状态 |
|---|---|---|---|---|
| 前端/解析 | `testdir`、`types2` 测试 | AST / 错误 | 部分 | 未开始 |
| IR 构造 | compiler tests | IR dump | 需规范化 | 未开始 |
| 中间优化 | escape/inline tests | `-m` 输出 | 需规范化 | 未开始 |
| SSA | SSA tests、`GOSSAFUNC` | SSA dump | 需规范化 | 未开始 |
| 代码生成 | `test/codegen` | 汇编 | 模式匹配 | 未开始 |
| 目标文件 | obj tests | goobj | 需规范化 | 未开始 |
| 链接 ELF | ld tests、`readelf` | ELF | 部分可比较 | 未开始 |
| 端到端 | `test/fixedbugs`、stdlib | 运行结果 | 不要求 | 未开始 |

## 7. 测试基础设施建议

后续重写实现时，建议建立：

- 一个共享测试语料库；
- 一个“原版 Go 工具链 runner”；
- 一个“重写编译器 runner”；
- 一个规范化器，用于去除路径、时间戳、build id 等不必要差异；
- 一个差分报告器，按阶段输出差异。

这样后续 AI agent 或开发者可以持续用同一套测试验证每一层实现。
