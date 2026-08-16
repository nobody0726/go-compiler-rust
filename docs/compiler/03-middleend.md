# 中间端：去虚拟化、内联、逃逸分析与 walk

## 1. 职责

在 IR 构造完成之后，`ssagen` 之前，编译器对 `ir.Func` 做多个优化和降级 pass。

本阶段的主要输入是 `ir.Package`，输出是已经排序、脱糖、适合转换到 SSA 的 `ir.Func`。

## 2. 主流程

`gc.Main` 中的关键调用顺序：

- `go-go1.27rc3/src/cmd/compile/internal/gc/main.go`

```text
bloop.Walk
interleaved.DevirtualizeAndInlinePackage
noder.MakeWrappers
loopvar.ForCapture
pkginit.MakeTask
symABIs.GenABIWrappers
deadlocals.Funcs
escape.Funcs
slice.Funcs
...
walk.Walk
```

## 3. 去虚拟化和内联

### 3.1 包位置

- `go-go1.27rc3/src/cmd/compile/internal/devirtualize`
- `go-go1.27rc3/src/cmd/compile/internal/inline`

### 3.2 统一入口

当前编译器把去虚拟化和内联放在一起执行：

- `go-go1.27rc3/src/cmd/compile/internal/inline/interleaved/interleaved.go`

入口：

```go
func DevirtualizeAndInlinePackage(pkg *ir.Package, profile *pgoir.Profile)
```

### 3.3 去虚拟化

核心函数：

```go
func StaticCall(s *State, call *ir.CallExpr)
```

位置：

- `go-go1.27rc3/src/cmd/compile/internal/devirtualize/devirtualize.go`

作用：

- 把静态可知的接口方法调用 `OCALLINTER` 转成具体方法调用；
- 支持 PGO 指导的条件去虚拟化。

### 3.4 内联

关键函数：

- `go-go1.27rc3/src/cmd/compile/internal/inline/inl.go`

```go
func CanInlineFuncs(funcs []*ir.Func, profile *pgoir.Profile)
func CanInline(fn *ir.Func, profile *pgoir.Profile)
```

内联时，`noder` 会通过 Unified IR 的 reader 读取被内联函数体：

- `go-go1.27rc3/src/cmd/compile/internal/noder/reader.go`

## 4. 逃逸分析

### 4.1 包位置

- `go-go1.27rc3/src/cmd/compile/internal/escape`

### 4.2 入口

```go
func Funcs(all []*ir.Func)
```

位置：

- `go-go1.27rc3/src/cmd/compile/internal/escape/escape.go`

逃逸分析把每个变量和分配点映射为 location，并在 location 之间建立带权重边。边权表示解引用次数与取地址次数的差。

输出通过 `ir.Node` 的 `Esc()` / `SetEsc()` 状态写回 IR。

## 5. walk

### 5.1 包位置

- `go-go1.27rc3/src/cmd/compile/internal/walk`

### 5.2 入口

```go
func Walk(fn *ir.Func)
```

位置：

- `go-go1.27rc3/src/cmd/compile/internal/walk/walk.go`

`Walk` 分为两件事：

1. `order(fn)`：保证求值顺序，把复杂表达式拆成带临时变量的简单语句。
2. `walkStmtList` / `walkExpr`：把 Go 高级结构脱糖为运行时调用或更简单 IR。

### 5.3 典型脱糖

| 原结构 | walk 后的表示 |
|---|---|
| `map[k] = v` | 调用 runtime mapassign |
| `<-ch` | 调用 runtime chanrecv |
| `ch <- v` | 调用 runtime chansend |
| `append` | 调用 runtime growslice/makeslice 等 |
| `make(chan T)` | runtime makechan |
| `make(map[K]V)` | runtime makemap |
| `switch` | 二分支、跳表或类型 switch 逻辑 |
| `select` | runtime selectgo 和 case 状态 |
| `range` | 不同容器的遍历或 runtime 调用 |

相关文件：

- `walk/builtin.go`
- `walk/expr.go`
- `walk/stmt.go`
- `walk/switch.go`
- `walk/select.go`
- `walk/range.go`
- `walk/order.go`

## 6. 其他相关 pass

- `bloop`：标记向后分支循环。
- `loopvar`：处理 `for` 循环变量捕获。
- `deadlocals`：移除未使用局部变量。
- `slice`：slice 相关处理。
- `pkginit`：生成包初始化任务。
- ABI wrapper：生成不同 ABI 之间的桥接函数。

## 7. 边界接口

```text
ir.Package.Funcs
  -> devirtualize + inline
  -> escape analysis
  -> walk
  -> simplified ir.Func
```

中间端的关键不变量：

- 所有函数仍是 `ir.Func`；
- 每个 `ir.Func` 在 `walk` 后应具有稳定的求值顺序；
- 高级语言结构应已消失或转成运行时调用；
- 逃逸信息已经写入 IR 节点。

## 8. 对重写的影响

- 中间端可以拆成多个独立 crate：`ir_opt`、`inline`、`escape`、`walk`。
- 逃逸分析依赖全局函数调用图和函数摘要，需要先设计 `FuncSummary` 接口。
- walk 是编译器 IR 到后端之间的关键收敛点，边界不变量应优先测试。
