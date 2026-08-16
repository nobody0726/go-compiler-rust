# 机器码与 Go 目标文件格式

## 1. 职责

本层把 SSA 生成出来的 `obj.Prog` 序列编码成真实机器指令，并写入 Go 工具链自己的目标文件。这个阶段仍然不是最终 ELF。

## 2. 核心包

- `go-go1.27rc3/src/cmd/internal/obj`
- `go-go1.27rc3/src/cmd/internal/obj/x86`
- `go-go1.27rc3/src/cmd/internal/obj/arm64`
- 其他 `cmd/internal/obj/<arch>`
- `go-go1.27rc3/src/cmd/internal/goobj`
- `go-go1.27rc3/src/cmd/internal/objabi`
- `go-go1.27rc3/src/cmd/internal/archive`

## 3. `obj.Link`

`obj.Link` 是写目标文件的上下文：

- `go-go1.27rc3/src/cmd/internal/obj/link.go`

关键字段：

```go
type Link struct {
    Headtype             objabi.HeadType
    Arch                 *LinkArch
    Flag_shared          bool
    Flag_dynlink         bool
    Pkgpath              string
    Imports              []goobj.ImportedPkg
    Text                 []*LSym
    Data                 []*LSym
    PosTable             src.PosTable
    InlTree              InlTree
    DebugInfo            func(...)
    GenAbstractFunc      func(...)
    ...
}
```

## 4. `obj.Prog`

`obj.Prog` 描述单条机器指令：

- `go-go1.27rc3/src/cmd/internal/obj/link.go`

关键字段：

```go
type Prog struct {
    Ctxt     *Link
    Link     *Prog
    From     Addr
    RestArgs []AddrPos
    To       Addr
    Pc       int64
    Pos      src.XPos
    Spadj    int32
    As       As
    Reg      int16
    RegTo2   int16
    ...
}
```

指令操作数由 `Addr` 表示：

```go
type Addr struct {
    Reg    int16
    Index  int16
    Scale  int16
    Type   AddrType
    Name   AddrName
    Class  int8
    Offset int64
    Sym    *LSym
    Val    any
}
```

## 5. `obj.LSym`

`obj.LSym` 是写入对象文件的符号：

- `go-go1.27rc3/src/cmd/internal/obj/link.go`

```go
type LSym struct {
    Name string
    Attribute
    Type objabi.SymKind
    Align int16
    Size int64
    Gotype *LSym
    P []byte
    R []Reloc
    Extra *any
    Pkg string
    PkgIdx int32
    SymIdx int32
}
```

其中 `Extra` 可以指向：

- `*FuncInfo`
- `*VarInfo`
- `*FileInfo`
- `*TypeInfo`
- `*ItabInfo`

函数符号的 `FuncInfo` 包含栈参数、局部变量、pcln、内联树、GC 数据等信息。

## 6. 架构抽象

`obj.LinkArch` 是架构定义：

- `go-go1.27rc3/src/cmd/internal/obj/link.go`

```go
type LinkArch struct {
    *sys.Arch
    Init           func(*Link)
    ErrorCheck     func(*Link, *LSym)
    Preprocess     func(*Link, *LSym, ProgAlloc)
    Assemble       func(*Link, *LSym, ProgAlloc)
    Progedit       func(*Link, *Prog, ProgAlloc)
    ...
}
```

架构相关实现分散在：

- `cmd/internal/obj/x86/asm6.go`
- `cmd/internal/obj/arm64/asm7.go`
- `cmd/internal/obj/arm/asm5.go`
- 其他架构子包

## 7. 写入对象文件

### 7.1 编译器侧

`gc.dumpobj` 写入 archive：

- `go-go1.27rc3/src/cmd/compile/internal/gc/obj.go`

它写两个成员：

- `__.PKGDEF`：导出数据，给后续编译使用。
- `_go_.o`：链接器目标文件，给链接器使用。

`dumpLinkerObj` 最终调用：

```go
obj.WriteObjFile(base.Ctxt, bout)
```

`WriteObjFile` 位于：

- `go-go1.27rc3/src/cmd/internal/obj/objfile.go`

### 7.2 Flushplist

`obj.Flushplist`：

- `go-go1.27rc3/src/cmd/internal/obj/plist.go`

它把 `obj.Prog` 列表按函数分组，转成 `obj.LSym`，并调用架构的 `Assemble` 完成指令编码。

## 8. goobj 格式

`goobj` 是 Go 自己的对象文件格式：

- `go-go1.27rc3/src/cmd/internal/goobj/objfile.go`

格式主要包含：

- Header；
- String table；
- Autolib；
- Package references；
- File table；
- Symbol definitions；
- Hashed definitions；
- Relocations；
- Auxiliary symbols；
- Data；
- RefNames 等调试工具所需信息。

核心类型：

- `goobj.Header`
- `goobj.ImportedPkg`
- `goobj.Sym`
- `goobj.SymRef`
- `goobj.Reloc`
- `goobj.Aux`
- `goobj.Writer`
- `goobj.Reader`

## 9. objabi

`objabi` 定义编译器、汇编器、链接器共享的常量：

- `go-go1.27rc3/src/cmd/internal/objabi`

包括：

- 重定位类型；
- 符号类型；
- 头类型；
- 函数 ID；
- ABI 相关常量；
- 平台路径处理。

## 10. archive

Go 目标文件通常放在 Unix archive 容器中：

- `go-go1.27rc3/src/cmd/internal/archive`

编译器写入两个 archive entry：

```text
!<arch>
__.PKGDEF
_go_.o
```

## 11. 边界接口

```text
obj.Prog
  -> obj.Flushplist
  -> obj.LSym + machine bytes + relocations
  -> obj.WriteObjFile
  -> goobj file inside archive
```

关键不变量：

- 每个函数对应一个 `STEXT` 类型的 `obj.LSym`；
- 重定位必须完整，链接器才能解析；
- 数据符号和函数符号通过 `obj.LSym` 统一表示；
- `obj.Prog` 经过 `Assemble` 后生成真实机器码。

## 12. 对重写的影响

- `obj` 和 `goobj` 应分别作为“指令编码”和“文件格式”两个模块。
- 如果不要求兼容原版 goobj，可以简化目标文件格式，但要保留重定位信息模型。
- `obj.LSym` 是编译器和链接器之间的核心契约，重写时应保持字段语义一致。
