# 链接器与 Linux ELF 生成

## 1. 职责

`cmd/link` 读取多个 Go object file / archive，进行符号解析、重定位、死代码消除、地址布局和段生成，最终输出可执行文件。Linux 上输出 ELF，macOS 输出 Mach-O，Windows 输出 PE。

## 2. 核心包

- `go-go1.27rc3/src/cmd/link`
- `go-go1.27rc3/src/cmd/link/internal/ld`
- `go-go1.27rc3/src/cmd/link/internal/loader`
- `go-go1.27rc3/src/cmd/link/internal/sym`
- `go-go1.27rc3/src/cmd/link/internal/amd64`
- `go-go1.27rc3/src/cmd/link/internal/arm64`
- 其他架构子包
- `go-go1.27rc3/src/cmd/link/internal/loadelf`
- `go-go1.27rc3/src/cmd/link/internal/loadmacho`
- `go-go1.27rc3/src/cmd/link/internal/loadpe`
- `go-go1.27rc3/src/cmd/link/internal/loadxcoff`

## 3. 链接器入口

### 3.1 顶层入口

- `go-go1.27rc3/src/cmd/link/main.go`

根据 `GOARCH` 选择 `ld.Arch`，然后调用：

```go
ld.Main(arch, theArch)
```

### 3.2 `ld.Main`

- `go-go1.27rc3/src/cmd/link/internal/ld/main.go`

`ld.Main` 完成整个链接过程。简化后的流程：

```text
linknew
loadlib
inittasks
deadcode
linksetup
dostrdata
dwarfGenerateDebugInfo
callgraph
doStackCheck
mangleTypeSym
doelf / domacho / dope / doxcoff
textbuildid
addexport
textaddress
buildinfo
pclntab
findfunctab
dwarfGenerateDebugSyms
symtab
dodata
address
dwarfcompress
layout
asmb
asmb2
hostlink
```

## 4. `ld.Link`

`ld.Link` 是链接器全局上下文：

- `go-go1.27rc3/src/cmd/link/internal/ld/link.go`

```go
type Link struct {
    Target
    ErrorReporter
    ArchSyms
    Out *OutBuf
    Loaded bool
    Libdir []string
    Library []*sym.Library
    LibraryByPkg map[string]*sym.Library
    Textp []loader.Sym
    Moduledata loader.Sym
    loader *loader.Loader
    datap []loader.Sym
    dynexp []loader.Sym
    ...
}
```

## 5. `ld.Target`

`ld.Target` 保存目标平台配置：

- `go-go1.27rc3/src/cmd/link/internal/ld/target.go`

```go
type Target struct {
    Arch *sys.Arch
    HeadType objabi.HeadType
    LinkMode LinkMode
    BuildMode BuildMode
    IsELF bool
}
```

它提供：

- `IsLinux`
- `IsDarwin`
- `IsWindows`
- `IsAMD64`
- `IsARM64`
- `UseRelro`
- 等平台判断方法。

## 6. 架构抽象 `ld.Arch`

`ld.Arch` 在：

- `go-go1.27rc3/src/cmd/link/internal/ld/lib.go`

关键函数字段：

- `Archinit`
- `Adddynrel`
- `Archreloc`
- `Archrelocvariant`
- `Trampoline`
- `Asmb`
- `Asmb2`
- `Extreloc`
- `Gentext`
- `AssignAddress`

还包含 ELF 相关配置：

```go
ELF ELFArch
```

架构包通过 `Init()` 返回 `(*sys.Arch, ld.Arch)`。

## 7. loader 符号模型

`loader` 把每个对象文件的局部符号索引映射到全局符号索引：

- `go-go1.27rc3/src/cmd/link/internal/loader/loader.go`

核心类型：

```go
type Sym = sym.LoaderSym
type Loader struct {
    objs        []*oReader
    extStart    Sym
    builtinSyms []Sym
    symsByName  [2]map[string]Sym
    values      []int64
    sects       []*sym.Section
    symSects    []uint16
    align       []uint8
    attrReachable Bitmap
    ...
}
```

链接器符号不再是一个大结构体，而是通过全局索引访问多个并行数组和 bitmap。这样能减少内存占用，并支持并发。

## 8. 链接器段和节

`sym.Segment` 和 `sym.Section`：

- `go-go1.27rc3/src/cmd/link/internal/sym/segment.go`

```go
type Segment struct {
    Rwx      uint8
    Vaddr    uint64
    Length   uint64
    Fileoff  uint64
    Filelen  uint64
    Sections []*Section
}

type Section struct {
    Rwx     uint8
    Name    string
    Vaddr   uint64
    Length  uint64
    Seg     *Segment
    ...
}
```

链接器先建立内部段/节模型，再由 `ld/elf.go` 转换为 ELF program header 和 section header。

## 9. Linux ELF 生成

### 9.1 写出流程

`ld/asmb.go` 的 `asmb2` 根据 `HeadType` 分发：

- `go-go1.27rc3/src/cmd/link/internal/ld/asmb.go`

Linux 等 ELF 系统调用：

```go
asmbElf(ctxt)
```

`asmbElf` 位于：

- `go-go1.27rc3/src/cmd/link/internal/ld/elf.go`

### 9.2 ELF 内容

`asmbElf` 负责：

- 设置 ELF header 的 machine；
- 构建 program header；
- 设置 interpreter（动态链接器）；
- 创建 ELF sections；
- 写符号表；
- 处理动态重定位；
- 生成 `.note.go.buildid` 等 Go 特定 note section。

ELF 相关类型和 helper：

- `ld/elf.go` 内部 `ElfEhdr`、`ElfPhdr`、`ElfShdr`。

## 10. 对象文件加载

Go object 文件由 `loader` 加载。外部系统对象或共享库则由平台加载器读取：

- `loadelf`：ELF 外部对象；
- `loadmacho`：Mach-O 外部对象；
- `loadpe`：PE 外部对象；
- `loadxcoff`：XCOFF 外部对象。

## 11. 边界接口

```text
goobj/archive 文件
  -> loader 全局符号空间
  -> deadcode / reloc / layout
  -> sym.Segment / sym.Section
  -> ld/asmbElf
  -> Linux ELF
```

关键不变量：

- 所有输入符号先映射到全局 `loader.Sym`；
- 重定位在符号地址确定后应用；
- 段和节分别描述“如何加载到内存”和“如何呈现给调试器”；
- ELF 输出是段/节模型的编码结果。

## 12. 对重写的影响

- loader 是链接器的核心数据层，建议独立为 `linker_loader`。
- 段/节布局独立于 ELF 编码，便于支持其他目标格式。
- ELF 输出可以抽象为 `TargetFormat` trait，Mach-O 和 PE 作为其他实现。
- 若只做 Linux ELF，初期可以忽略 `loadmacho`、`loadpe` 等外部加载器。
