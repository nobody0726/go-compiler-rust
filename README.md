# Go Compiler in Rust

使用 Rust 从零开始重写 Go 语言编译器（基于 Go 1.27 规范）。

## 项目目标

- **学习目标**：通过实践深入学习编译器原理和实现技术
- **技术理解**：深入理解 Go 语言的语义模型、运行时机制和编译流程  
- **职业发展**：构建一个可展示的、有深度的技术项目

## 项目特点

- ✅ 传统多遍编译器架构，清晰展示各编译阶段
- ✅ 完全自主实现（不依赖 LLVM 等后端）
- ✅ 测试驱动开发（TDD）
- ✅ 完善的文档和学习笔记
- ✅ 跨平台设计，Linux/amd64 先行实现

## 项目状态

✅ **阶段 0（项目准备）已完成**

- [x] 需求设计文档
- [x] Rust workspace 结构
- [x] CI/CD 配置
- [x] 项目文档
- [x] 编译器原理学习笔记

## 架构概览

```
Go 源码
  ↓
[前端] 词法分析 → 语法分析 → 语义分析
  ↓
[中端] IR 构建 → 优化 → 降级
  ↓
[后端] SSA 构建 → 指令选择 → 寄存器分配 → 代码发射
  ↓
[链接] 目标文件生成 → 链接器 → ELF 生成
  ↓
可执行文件
```

## 快速开始

### 环境要求

- Rust 1.75.0 或更高版本
- Cargo（Rust 包管理器）
- Linux/amd64 系统（推荐）

### 安装 Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### 构建项目

```bash
# 克隆仓库
git clone https://github.com/nobody0726/go-compiler-rust.git
cd go-compiler-rust

# 构建所有 crate
cargo build

# 运行测试
cargo test

# 运行代码检查
cargo clippy

# 格式化代码
cargo fmt
```

## 项目结构

```
go-compiler-rust/
├── crates/              # Rust 代码模块
│   ├── common/         # 共享工具（诊断、符号表等）
│   ├── lexer/          # 词法分析
│   ├── parser/         # 语法分析
│   ├── ast/            # AST 定义
│   ├── sema/           # 语义分析
│   ├── hir/            # 高级 IR
│   ├── mir/            # 中级 IR
│   ├── ssa/            # SSA IR 和优化
│   ├── codegen/        # 代码生成
│   ├── objfile/        # 目标文件格式
│   ├── linker/         # 链接器
│   ├── runtime-glue/   # 运行时接口层
│   └── driver/         # 编译器驱动
├── tests/              # 测试用例
│   ├── unit/          # 单元测试
│   ├── integration/   # 集成测试
│   └── e2e/           # 端到端测试
├── docs/               # 项目文档
│   ├── learning/      # 编译器原理学习笔记
│   ├── implementation/# 实现总结
│   ├── compiler/      # Go 编译器分析文档
│   └── specs/         # 需求规格文档
└── scripts/            # 辅助脚本
```

## 文档

- [需求设计文档](docs/superpowers/specs/2026-08-16-go-compiler-rewrite-design.md) - 完整的项目需求和设计
- [架构设计](docs/architecture.md) - 系统架构说明
- [开发指南](docs/development.md) - 开发环境和工作流
- [Rust 环境搭建](docs/rust-setup.md) - 本地 Rust 开发环境安装步骤
- [CI/CD 配置说明](docs/ci-config.md) - GitHub Actions 工作流说明
- [编译器原理概览](docs/learning/00-overview.md) - 前端 / 中端 / 后端学习笔记
- [Go 编译器分析](docs/compiler/README.md) - Go 官方编译器的梳理文档

## 开发路线图

### 阶段 0：项目准备（2 周）
- [x] 创建项目结构
- [x] 配置 CI/CD
- [x] 编写基础文档

### 阶段 1：最小可行编译器（10 周）
- [ ] 词法分析器
- [ ] 语法分析器
- [ ] 语义分析器
- [ ] 简单后端（直接生成汇编）
- 🎯 **里程碑**：编译并运行 "Hello, World!"

### 阶段 2：完善前端和 IR（12 周）
- [ ] HIR 构建
- [ ] MIR 构建
- [ ] 初步优化
- 🎯 **里程碑**：编译包含 struct 和 method 的项目

### 阶段 3：SSA 和高级后端（12 周）
- [ ] SSA 构建
- [ ] SSA 优化
- [ ] 指令选择和寄存器分配
- [ ] 运行时集成
- 🎯 **里程碑**：编译使用 goroutine 的并发程序

### 阶段 4：高级特性（12 周）
- [ ] 泛型支持
- [ ] 反射支持
- [ ] 完善链接器
- 🎯 **里程碑**：编译使用泛型的程序

### 阶段 5：完善和优化（8 周）
- [ ] 错误信息优化
- [ ] 更多优化
- [ ] 测试覆盖率提升
- 🎯 **里程碑**：编译标准库子集

## 技术选型

- **实现语言**：Rust
- **目标平台**：Linux/amd64（初期）
- **运行时策略**：混合方案 - 复用官方 Go 运行时核心，自主实现简单组件
- **测试策略**：TDD + 混合测试（单元 + 集成 + 端到端 + 对比测试）

## 参考资料

### 编译器原理
- 《编译原理》（龙书）- Aho, Lam, Sethi, Ullman
- 《现代编译原理》（虎书）- Appel
- 《Engineering a Compiler》- Cooper & Torczon

### Go 语言
- [Go 语言规范](https://go.dev/ref/spec)
- [Go 内存模型](https://go.dev/ref/mem)
- [Go 编译器源码](https://github.com/golang/go/tree/master/src/cmd/compile)

### Rust
- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [rustc 开发指南](https://rustc-dev-guide.rust-lang.org/)

## 贡献

本项目目前为个人学习项目，暂不接受外部贡献。

## 许可证

MIT License

## 联系方式

- GitHub: [@nobody0726](https://github.com/nobody0726)
- 项目地址: https://github.com/nobody0726/go-compiler-rust

---

**注意**：本项目处于早期开发阶段，功能尚不完整。
