# SSA 与代码生成

## 1. 职责

把已经完成 walk 的 `ir.Func` 转换成静态单赋值形式，执行机器无关和机器相关的优化，最终生成 `obj.Prog` 指令序列。

## 2. 核心包

- `go-go1.27rc3/src/cmd/compile/internal/ssagen`
- `go-go1.27rc3/src/cmd/compile/internal/ssa`
- `go-go1.27rc3/src/cmd/compile/internal/objw`

## 3. 架构抽象

`ssagen.ArchInfo` 是编译器后端与具体架构之间的接口：

- `go-go1.27rc3/src/cmd/compile/internal/ssagen/arch.go`

关键字段：

```go
type ArchInfo struct {
    LinkArch *obj.LinkArch

    REGSP     int
    MAXWIDTH  int64
    SoftFloat bool

    PadFrame func(int64) int64
    ZeroRange func(*objw.Progs, *obj.Prog, int64, int64, *uint32) *obj.Prog
    Ginsnop func(*objw.Progs) *obj.Prog
    SSAMarkMoves func(*State, *ssa.Block)
    SSAGenValue func(*State, *ssa.Value)
    SSAGenBlock func(s *State, b, next *ssa.Block)
    LoadRegResult func(s *State, f *ssa.Func, t *types.Type, reg int16, n *ir.Name, off int64) *obj.Prog
    SpillArgReg func(pp *objw.Progs, p *obj.Prog, f *ssa.Func, t *types.Type, reg int16, n *ir.Name, off int64) *obj.Prog
}
```

具体架构初始化在：

- `go-go1.27rc3/src/cmd/compile/internal/amd64`
- `go-go1.27rc3/src/cmd/compile/internal/arm64`
- `go-go1.27rc3/src/cmd/compile/internal/arm`
- 其他 `GOARCH` 子目录

## 4. ssagen 入口

### 4.1 初始化

```go
func InitConfig()
```

位置：

- `go-go1.27rc3/src/cmd/compile/internal/ssagen/ssa.go`

它创建共享的 `ssa.Config`、`ssa.Cache`，并注册大量 runtime 函数符号。

### 4.2 IR 到 SSA

```go
func buildssa(fn *ir.Func, worker int, isPgoHot bool) *ssa.Func
```

位置：

- `go-go1.27rc3/src/cmd/compile/internal/ssagen/ssa.go`

### 4.3 SSA 到 obj.Prog

```go
func Compile(fn *ir.Func, worker int, profile *pgoir.Profile)
```

位置：

- `go-go1.27rc3/src/cmd/compile/internal/ssagen/pgen.go`

`Compile` 完成：

1. 调用 `buildssa`；
2. 创建 `objw.NewProgs`；
3. 调用 `genssa` 把 SSA 转成 `obj.Prog`；
4. 调用 `pp.Flush()` 完成汇编和重定位准备。

## 5. SSA 核心数据结构

### 5.1 `ssa.Func`

- `go-go1.27rc3/src/cmd/compile/internal/ssa/func.go`

表示一个函数及其 SSA 控制流图：

```go
type Func struct {
    Config *Config
    Cache  *Cache
    Name   string
    Type   *types.Type
    Blocks []*Block
    Entry  *Block
    ...
    RegAlloc []Location
    NamedValues map[LocalSlot][]*Value
    RegArgs []Spill
    OwnAux *AuxCall
}
```

### 5.2 `ssa.Block`

- `go-go1.27rc3/src/cmd/compile/internal/ssa/block.go`

表示基本块：

```go
type Block struct {
    ID       ID
    Kind     BlockKind
    Succs    []Edge
    Preds    []Edge
    Controls [2]*Value
    Values   []*Value
    ...
}
```

### 5.3 `ssa.Value`

- `go-go1.27rc3/src/cmd/compile/internal/ssa/value.go`

表示 SSA 值：

```go
type Value struct {
    ID     ID
    Op     Op
    Type   *types.Type
    AuxInt int64
    Aux    Aux
    Args   []*Value
    Block  *Block
    Pos    src.XPos
    Uses   int32
}
```

### 5.4 `ssa.Config`

- `go-go1.27rc3/src/cmd/compile/internal/ssa/config.go`

保存目标架构和优化配置，包括：

- 字长、寄存器大小；
- 寄存器集合；
- 整数/浮点参数寄存器；
- ABI 配置；
- 架构特定的 lower 和 lateLower 函数。

## 6. SSA pass 流程

`ssa.Compile` 位于：

- `go-go1.27rc3/src/cmd/compile/internal/ssa/compile.go`

典型顺序包括：

1. 插入 phis；
2. 机器无关优化：常量折叠、死代码消除、CSE、证明、bounds check 优化等；
3. lowering；
4. 机器相关重写规则；
5. dead code、copy elimination、tighten、critical edge 处理；
6. 寄存器分配；
7. 栈槽分配；
8. 指令调度和最终布局。

相关重要文件：

- `ssa/opt.go`
- `ssa/deadcode.go`
- `ssa/cse.go`
- `ssa/prove.go`
- `ssa/nilcheck.go`
- `ssa/lower.go`
- `ssa/regalloc.go`
- `ssa/stackalloc.go`
- `ssa/schedule.go`
- `ssa/writebarrier.go`

架构相关重写规则由生成器生成：

- `ssa/rewriteAMD64.go`
- `ssa/rewriteARM64.go`
- `ssa/rewritegeneric.go`

## 7. 代码生成到 obj.Prog

`genssa` 在：

- `go-go1.27rc3/src/cmd/compile/internal/ssagen/ssa.go`

它遍历已调度的 SSA block/value，并通过 `ssagen.ArchInfo` 中的架构回调生成 `obj.Prog`。

`objw` 包提供中间辅助：

- `go-go1.27rc3/src/cmd/compile/internal/objw`

## 8. 阶段接口

```text
ir.Func
  -> ssagen.buildssa
  -> ssa.Func
  -> ssa.Compile
  -> scheduled ssa.Func
  -> ssagen.genssa
  -> obj.Prog / obj.LSym
```

关键不变量：

- `ssa.Func` 的控制流图在 lowering 前是架构无关的；
- lowering 后 `Value.Op` 变为架构相关 op；
- 寄存器分配后每个值有 `Location`；
- 生成 `obj.Prog` 后，控制流已经线性化。

## 9. 对重写的影响

- `ssa.Value` 和 `ssa.Block` 可以用 Rust 的 arena + index 表示。
- 大量重写规则适合用生成器生成 Rust 代码，而不是手写。
- `ArchInfo` 是天然的 trait/interface 边界。
- 需要保留 SSA pass 的顺序和阶段能力，便于测试和调试。
