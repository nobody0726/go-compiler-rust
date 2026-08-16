# 语言决策与 Rust 实现映射

## 1. 决策

本次重写的默认目标语言为 **Rust**。

如果最终改为 C++ 或 Zig，本文档需要重写，但前面 00 到 08 的接口和模块边界仍然有效。

## 2. 选择 Rust 的理由

### 2.1 适合编译器

- AST、IR、SSA 天然适合使用 Rust `enum` + `match`。
- 模式匹配能静态提示遗漏的节点类型。
- 类型系统有助于保持阶段边界清晰。

### 2.2 内存安全

- Go 编译器当前依赖 Go GC；用 C++ 重写需要手动管理大量 IR 图。
- Rust 可以通过 arena、索引和明确所有权减少悬空引用和双重释放。

### 2.3 工程化

- Cargo 的构建、测试、依赖管理适合长期项目。
- `cargo test`、`cargo doc`、`rustfmt`、`clippy` 能降低维护成本。

### 2.4 性能

- Rust 的性能接近 C++。
- 编译器性能主要取决于算法、分配策略和 IR 设计，而非语言本身。

## 3. Rust 的主要挑战

### 3.1 IR 图的所有权

原版 Go IR 大量使用共享指针。Rust 直接使用 `Rc<RefCell<Node>>` 会让代码复杂且性能下降。

建议：

- 使用 arena 分配节点；
- 节点之间用 ID 或索引引用；
- 将可变状态集中在 analysis context 或 pass state。

### 3.2 类型对象共享

原版 `types.Type` 是全局共享且带缓存的。Rust 中建议使用类型 interner 和 ID。

### 3.3 泛型和动态分发

Go 编译器广泛使用接口。Rust 可使用 trait 对象或泛型。架构相关代码特别适合 trait：

```rust
trait ArchCodegen {
    fn gen_value(&mut self, state: &mut State, value: &Value);
    fn gen_block(&mut self, state: &mut State, block: BlockId, next: Option<BlockId>);
}
```

## 4. Rust crate 映射建议

| 文档模块 | Rust crate 建议 | 对应 Go 包 |
|---|---|---|
| `support` | `compiler_support` | `cmd/internal/src`、`objabi`、`sys`、`buildcfg` |
| `compiler_frontend` | `compiler_frontend` | `syntax`、`types2` |
| `compiler_types` | `compiler_types` | `cmd/compile/internal/types` |
| `compiler_ir` | `compiler_ir` | `cmd/compile/internal/ir` |
| `compiler_unified_ir` | `compiler_unified_ir` | `noder`、`internal/pkgbits` |
| `compiler_middleend` | `compiler_middleend` | `inline`、`devirtualize`、`escape` |
| `compiler_walk` | `compiler_walk` | `walk` |
| `compiler_ssa` | `compiler_ssa` | `ssa` |
| `compiler_codegen` | `compiler_codegen` | `ssagen`、`objw`、`obj` |
| `object_format` | `object_format` | `goobj`、`archive` |
| `linker_loader` | `linker_loader` | `cmd/link/internal/loader` |
| `linker_core` | `linker_core` | `cmd/link/internal/ld` |
| `target_elf` | `target_elf` | `ld/elf.go` |

## 5. 数据结构映射

### 5.1 `syntax.Node`

Rust 可用递归 enum：

```rust
enum Expr {
    Name(Ident),
    BasicLit(BasicLit),
    Call(CallExpr),
    Selector(SelectorExpr),
    Index(IndexExpr),
    ...
}
```

### 5.2 `ir.Node`

原版 `ir.Node` 是接口 + Op + 具体结构。Rust 中可保留统一 `NodeId`，并用 `IrArena` 存储节点：

```rust
struct IrArena {
    nodes: Vec<IrNode>,
    types: TypeArena,
}
```

### 5.3 `types.Type`

建议使用 type interner：

```rust
type TypeId = u32;

enum TypeKind {
    Basic(BasicKind),
    Pointer(TypeId),
    Slice(TypeId),
    Named(NamedType),
    ...
}
```

### 5.4 `ssa.Value` / `ssa.Block`

SSA 天然适合 index + arena：

```rust
struct Func {
    blocks: Arena<Block>,
    values: Arena<Value>,
    entry: BlockId,
}
```

### 5.5 `obj.Prog`

可定义为普通结构体或指令编码器的输出：

```rust
struct Prog {
    asm: AsmOp,
    operands: Vec<Operand>,
    pos: SourcePos,
    sym: Option<SymbolId>,
}
```

### 5.6 `loader.Sym`

链接器符号建议使用全局索引：

```rust
type LinkerSym = u32;

struct Loader {
    names: Vec<String>,
    kinds: Vec<SymKind>,
    values: Vec<u64>,
    sections: Vec<SectionId>,
}
```

## 6. 所有权和生命周期策略

### 6.1 前端

- 源码字符串可只读共享；
- 语法树节点可借用源码位置；
- 类型检查结果可使用 arena + ID。

### 6.2 IR

- 所有 IR 节点由 `IrArena` 拥有；
- 中间端不拥有 IR，只修改 pass state；
- 函数间引用通过 `FuncId`，不通过裸指针。

### 6.3 SSA

- `Func` 拥有 block 和 value；
- 架构 codegen 接收 `&Func` 或 `&mut PassState`；
- 生成指令直接写入 `CodegenOutput`。

### 6.4 链接器

- loader 拥有全局符号表；
- 链接器核心只修改布局、重定位和生成结果；
- 输出格式层接收最终布局并编码字节。

## 7. Go 特性到 Rust 的转换

| Go 特性 | Rust 对应 |
|---|---|
| interface | trait object 或泛型 |
| type switch | enum + match |
| goroutine 并发 | Rayon / std::thread，必要时重设计 |
| GC | arena / index / `Box` / `Arc` |
| `defer` | RAII 或 scope guard |
| package init | 模块初始化函数或 build-time setup |
| `go:linkname` | 通常不需要，若需要则单独映射 |

## 8. 实现顺序建议

1. 先搭 `compiler_support`、`compiler_types` 和 `compiler_ir`。
2. 实现最小前端和 `compiler_unified_ir`。
3. 先跳过 Unified IR 的二进制兼容，使用内存 IR 直接连接。
4. 实现简单中间端和 walk。
5. 实现 amd64 SSA 和基础代码生成。
6. 输出最小对象文件。
7. 实现简单 loader、linker core 和 Linux ELF。
8. 逐步补充优化和测试。

## 9. 建议的验收路径

最短可验收目标：

```text
编译一个只包含 main 函数的 Go 文件
  -> 生成 ELF
  -> 运行后退出码或输出与官方 Go 一致
```

然后逐步扩展：

- 算术、变量和分支；
- 函数和调用约定；
- 复合类型；
- map、channel、interface、goroutine；
- 泛型；
- 调试信息；
- 标准库和 bootstrap。
