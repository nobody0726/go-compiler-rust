# 接口契约

## 1. 目的

本文件把端到端链路拆成若干边界。每条边界回答：

- 输入是什么；
- 输出是什么；
- 关键类型是什么；
- 关键入口在哪里；
- 重写时必须保持哪些不变量。

## 2. 边界总表

| # | 边界 | 输入 | 输出 |
|---|---|---|---|
| B1 | 源码 -> 语法树 | Go 源文件 | `syntax.File` |
| B2 | 语法树 -> 类型化 AST | `[]*syntax.File` | `types2.Package` + `types2.Info` |
| B3 | 类型化 AST -> Unified IR | `syntax` + `types2` | Unified IR 字节 |
| B4 | Unified IR -> compiler IR | Unified IR 字节 | `ir.Package` / `ir.Func` |
| B5 | compiler IR -> 优化后 IR | `ir.Func` | 优化后的 `ir.Func` |
| B6 | 优化后 IR -> walk 后 IR | `ir.Func` | 简化后的 `ir.Func` |
| B7 | IR -> SSA | `ir.Func` | `ssa.Func` |
| B8 | SSA -> obj.Prog | `ssa.Func` | `obj.Prog` / `obj.LSym` |
| B9 | obj.Prog -> goobj | `obj.LSym` + 机器码 | goobj/archive |
| B10 | goobj -> 链接器符号图 | 多个 goobj/archive | `loader.Sym` 图 |
| B11 | 链接器符号图 -> ELF | 段/节/重定位 | Linux ELF |

## 3. B1 源码 -> 语法树

输入：

- 单个 Go 源文件。

输出：

- `*syntax.File`。

关键入口：

- `syntax.Parse`
- `syntax.ParseFile`

关键类型：

- `syntax.Node`
- `syntax.File`
- `syntax.Decl`
- `syntax.Expr`
- `syntax.Stmt`

不变量：

- 语法树保留源码位置；
- `//go:` 指令通过 `PragmaHandler` 附加到声明；
- 解析错误通过 `ErrorHandler` 报告。

## 4. B2 语法树 -> 类型化 AST

输入：

- `[]*syntax.File`。

输出：

- `*types2.Package`
- `*types2.Info`

关键入口：

- `types2.NewChecker`
- `(*types2.Checker).Files`

关键类型：

- `types2.Config`
- `types2.Info`
- `types2.Type`
- `types2.Object`
- `types2.Named`
- `types2.Signature`
- `types2.Interface`
- `types2.TypeParam`

不变量：

- `Info.Types` 记录表达式类型和常量值；
- `Info.Defs` 和 `Info.Uses` 区分定义与使用；
- 泛型实例化信息记录在 `Info.Instances`；
- 错误可以多文件累积报告。

## 5. B3 类型化 AST -> Unified IR

输入：

- 类型检查结果。

输出：

- 当前包的 Unified IR 字节。

关键入口：

- `noder.writePkgStub`
- `noder.checkFiles`
- `pkgbits.PkgEncoder`

关键类型：

- `noder.pkgWriter`
- `noder.writer`
- `pkgbits.PkgEncoder`

不变量：

- 编码是分段和可惰性读取的；
- public root 与 private root 分开；
- 导出数据可以跨包读取。

## 6. B4 Unified IR -> compiler IR

输入：

- Unified IR 字节。

输出：

- `ir.Package`
- `ir.Func`
- `types.Type`

关键入口：

- `noder.unified`
- `noder.newPkgReader`
- `noder.readPackage`
- `noder.readBodies`

关键类型：

- `pkgbits.PkgDecoder`
- `noder.pkgReader`
- `noder.reader`
- `ir.Node`
- `ir.Func`
- `ir.Package`

不变量：

- 所有待编译函数都进入 `ir.Package.Funcs`；
- 包级声明进入 `ir.Package.Externs`；
- 函数在读取后必须通过类型检查状态检查；
- 泛型函数和字典按需展开。

## 7. B5 compiler IR -> 优化后 IR

输入：

- `ir.Package.Funcs`。

输出：

- 经过去虚拟化、内联、逃逸分析后的 `ir.Func`。

关键入口：

- `interleaved.DevirtualizeAndInlinePackage`
- `escape.Funcs`

关键类型：

- `ir.Func`
- `ir.CallExpr`
- `ir.Name`
- `ir.Node`

不变量：

- 逃逸结果写回 `ir.Node.Esc()`；
- 内联后函数体可能包含 `ir.InlinedCallExpr` 或展开后的节点；
- 优化过程保持可观察的 Go 语义。

## 8. B6 优化后 IR -> walk 后 IR

输入：

- 优化后的 `ir.Func`。

输出：

- 已经排序和脱糖的 `ir.Func`。

关键入口：

- `walk.Walk`

关键文件：

- `walk/order.go`
- `walk/expr.go`
- `walk/stmt.go`
- `walk/builtin.go`

不变量：

- 复杂表达式被拆成简单语句；
- map、channel、slice、select、switch 等高级结构被降低；
- 求值顺序已经确定；
- 临时变量命名和生命周期确定。

## 9. B7 IR -> SSA

输入：

- `ir.Func`。

输出：

- `ssa.Func`。

关键入口：

- `ssagen.buildssa`

关键类型：

- `ir.Func`
- `ssa.Func`
- `ssa.Block`
- `ssa.Value`
- `ssagen.State`

不变量：

- 每个 SSA value 有一个唯一的 ID；
- 控制流由基本块和前驱/后继边表示；
- SSA 构造时处理 phis；
- `ir` 节点和 SSA value 之间存在前端映射关系，便于调试和位置信息。

## 10. B8 SSA -> obj.Prog

输入：

- `ssa.Func`。

输出：

- `obj.Prog` 列表和对应的 `obj.LSym`。

关键入口：

- `ssagen.Compile`
- `ssagen.genssa`

关键类型：

- `ssa.Func`
- `ssa.Value`
- `ssa.Block`
- `obj.Prog`
- `obj.LSym`
- `ssagen.ArchInfo`

不变量：

- SSA 已完成 lowering 和寄存器分配；
- 基本块已线性化；
- 每个 SSA value 通过架构回调生成一条或多条指令；
- 生成后的 `obj.Prog` 属于某个函数 `obj.LSym`。

## 11. B9 obj.Prog -> goobj

输入：

- `obj.Prog`、`obj.LSym`、重定位信息。

输出：

- goobj 文件或 archive entry。

关键入口：

- `obj.Flushplist`
- `obj.WriteObjFile`

关键类型：

- `obj.Link`
- `obj.LSym`
- `obj.Reloc`
- `obj.FuncInfo`
- `goobj.Writer`
- `goobj.Header`

不变量：

- 指令已经编码成字节；
- 重定位保留符号引用、偏移和类型；
- 函数和数据符号被正确分类；
- 对象文件头部、字符串表、符号表和重定位块格式正确。

## 12. B10 goobj -> 链接器符号图

输入：

- 多个 goobj 文件。

输出：

- 链接器全局符号空间。

关键入口：

- `loader.NewLoader`
- loader 的 object loading 逻辑。

关键类型：

- `loader.Loader`
- `loader.Sym`
- `goobj.Reader`
- `sym.Library`
- `sym.CompilationUnit`

不变量：

- 每个输入对象文件中的局部符号被映射为全局符号；
- 同一包和符号名的引用被合并；
- 可达性由 bitmap 表示；
- 重定位在最终地址确定后应用。

## 13. B11 链接器符号图 -> ELF

输入：

- 链接器符号图、段、节、重定位。

输出：

- Linux ELF 可执行文件。

关键入口：

- `ld.Main`
- `ctxt.layout`
- `ld.asmb`
- `ld.asmb2`
- `ld.asmbElf`

关键类型：

- `ld.Link`
- `ld.Target`
- `ld.Arch`
- `sym.Segment`
- `sym.Section`
- `loader.Sym`
- `ld.OutBuf`

不变量：

- 段有正确的文件偏移和虚拟地址；
- 节属于对应段；
- ELF header、program header 和 section header 保持一致；
- 重定位结果已写入最终文件；
- 入口点和动态链接信息正确。

## 14. 调试观察点

这些调试入口可以用于验证对应边界：

| 边界 | 可观察命令/机制 |
|---|---|
| B1 | 编译器 `-W` 输出语法树 |
| B2 | types2 错误信息、`go/types` 测试 |
| B3/B4 | `-d` Unified IR 相关 debug、`noder` dump |
| B5 | `-m` 输出内联和逃逸信息 |
| B6 | `-W` 输出 walk 前后 IR |
| B7 | `GOSSAFUNC=Func go build` |
| B8 | `go tool compile -S` |
| B9 | `go tool objdump`、`go tool nm` |
| B10/B11 | `readelf -h -S -l`、`objdump -d` |
