# 前端：syntax 与 types2

## 1. 职责

前端完成两件事：

1. 把单个 Go 源文件解析成语法树；
2. 对语法树做类型检查，得到带类型信息的对象和表达式类型。

编译器前端使用内部 `syntax` 包，而不是标准库 `go/parser`。类型检查使用内部 `types2` 包，它是 `go/types` 针对 `syntax.AST` 的移植版本。

## 2. 包位置

- `go-go1.27rc3/src/cmd/compile/internal/syntax`
- `go-go1.27rc3/src/cmd/compile/internal/types2`

## 3. syntax 关键接口

### 3.1 核心节点

`Node` 是语法树节点的统一接口：

- `go-go1.27rc3/src/cmd/compile/internal/syntax/nodes.go`

主要层级：

```text
Node
├── Decl
│   ├── ImportDecl
│   ├── ConstDecl
│   ├── TypeDecl
│   ├── VarDecl
│   └── FuncDecl
├── Expr
│   ├── Name
│   ├── BasicLit
│   ├── CompositeLit
│   ├── FuncLit
│   ├── CallExpr
│   ├── SelectorExpr
│   ├── IndexExpr
│   ├── SliceExpr
│   └── ...
└── Stmt
    ├── BlockStmt
    ├── AssignStmt
    ├── IfStmt
    ├── ForStmt
    ├── RangeClause
    ├── SwitchStmt
    ├── SelectStmt
    └── ...
```

文件级节点是：

```go
type File struct {
    Pragma    Pragma
    PkgName   *Name
    DeclList  []Decl
    EOF       Pos
    GoVersion string
    node
}
```

### 3.2 解析入口

`go-go1.27rc3/src/cmd/compile/internal/syntax/syntax.go`：

```go
func Parse(base *PosBase, src io.Reader, errh ErrorHandler, pragh PragmaHandler, mode Mode) (*File, error)

func ParseFile(filename string, errh ErrorHandler, pragh PragmaHandler, mode Mode) (*File, error)
```

关键配置：

- `Mode`：目前主要控制 `CheckBranches`。
- `ErrorHandler`：错误回调。
- `PragmaHandler`：处理 `//go:` 指令。
- `Pos`、`PosBase`：源码位置表示。

## 4. types2 关键接口

### 4.1 类型检查配置

`go-go1.27rc3/src/cmd/compile/internal/types2/api.go`：

```go
type Config struct {
    Context              *Context
    GoVersion            string
    IgnoreFuncBodies     bool
    FakeImportC          bool
    IgnoreBranchErrors   bool
    Trace                bool
    Error                func(err error)
    Importer             Importer
    Sizes                Sizes
    DisableUnusedImportCheck bool
    ErrorURL             string
}
```

`Info` 保存类型检查结果：

- `Types`：表达式到类型和常量值的映射。
- `Defs`：定义位置的标识符到对象。
- `Uses`：使用位置的标识符到对象。
- `Selections`：selector 到选择信息。
- `Scopes`：节点到作用域。
- `Implicits`：隐式对象。
- `Instances`：泛型实例化信息。

### 4.2 类型检查器入口

`go-go1.27rc3/src/cmd/compile/internal/types2/check.go`：

```go
func NewChecker(conf *Config, pkg *Package, info *Info) *Checker

func (check *Checker) Files(files []*syntax.File) error
```

编译器中的调用链：

```text
noder.LoadPackage
  -> noder.unified
     -> noder.writePkgStub
        -> noder.checkFiles
           -> types2.NewChecker(...)
           -> checker.Files(...)
```

## 5. types2 类型模型

主要类型对象：

| 类型 | 说明 |
|---|---|
| `Basic` | 预声明基础类型，如 `int`、`string` |
| `Named` | 命名类型，包括泛型实例化 |
| `Pointer` | `*T` |
| `Slice` | `[]T` |
| `Array` | `[N]T` |
| `Map` | `map[K]V` |
| `Chan` | `chan T` |
| `Struct` | `struct{...}` |
| `Interface` | `interface{...}` |
| `Signature` | 函数签名 |
| `Tuple` | 参数或返回值元组 |
| `TypeParam` | 泛型类型参数 |
| `Union` | 类型约束中的并集 |
| `Alias` | 类型别名 |

主要对象：

| 对象 | 说明 |
|---|---|
| `Const` | 常量 |
| `TypeName` | 类型声明 |
| `Var` | 变量 |
| `Func` | 函数 |
| `PkgName` | 导入的包名 |
| `Builtin` | 内建函数 |
| `Nil` | `nil` |

## 6. 边界输出

前端输出的不是完整独立产物，而是：

```text
[]*syntax.File
  + types2.Package
  + types2.Info
```

这三者随后被 `noder` 读取，转换为编译器自己的 `ir` 和 `types`。

## 7. 对重写的影响

- 语法树节点应尽量用 Rust 的 `enum` 表达。
- 类型检查结果需要与语法树节点建立双向关联，或者按节点 ID 做映射。
- `types2` 拥有自己的对象和类型图，不能直接等同于后续编译器内部 `types`。
- 位置信息需要支持 `-trimpath`、多文件定位和错误输出。
