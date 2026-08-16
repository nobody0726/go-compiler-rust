# 开发指南

本文档提供 Go 编译器重写项目的开发环境设置和工作流指南。

## 环境准备

### 1. 安装 Rust

```bash
# 安装 Rust（推荐使用 rustup）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 配置当前 shell
source $HOME/.cargo/env

# 验证安装
rustc --version
cargo --version
```

### 2. 安装必需工具

```bash
# rustfmt - 代码格式化
rustup component add rustfmt

# clippy - 代码检查
rustup component add clippy

# rust-analyzer - LSP 支持（用于 IDE）
rustup component add rust-analyzer
```

### 3. 安装可选工具

```bash
# cargo-watch - 自动重新编译
cargo install cargo-watch

# cargo-nextest - 更快的测试运行器
cargo install cargo-nextest

# cargo-tarpaulin - 代码覆盖率
cargo install cargo-tarpaulin

# cargo-edit - 管理依赖
cargo install cargo-edit
```

### 4. 配置编辑器

#### VS Code

推荐插件：
- rust-analyzer
- CodeLLDB（调试）
- Error Lens
- Even Better TOML

#### Vim/Neovim

使用 coc.nvim + coc-rust-analyzer 或 nvim-lspconfig + rust-analyzer

#### IntelliJ IDEA

安装 Rust 插件

## 项目结构

```
go-compiler-rust/
├── crates/              # 所有 Rust 模块
│   ├── common/         # 共享工具
│   ├── lexer/          # 词法分析
│   ├── parser/         # 语法分析
│   └── ...
├── tests/              # 测试用例
├── docs/               # 文档
├── scripts/            # 辅助脚本
├── Cargo.toml          # Workspace 配置
└── rust-toolchain.toml # Rust 版本锁定
```

## 开发工作流

### 日常开发

```bash
# 1. 拉取最新代码
git pull origin master

# 2. 创建功能分支
git checkout -b feature/your-feature-name

# 3. 开发（使用 cargo-watch 自动重新编译）
cargo watch -x check -x test

# 4. 运行测试
cargo test

# 5. 代码检查
cargo clippy

# 6. 格式化代码
cargo fmt

# 7. 提交更改
git add .
git commit -m "feat(lexer): add token recognition"

# 8. 推送到远程
git push origin feature/your-feature-name
```

### 构建命令

```bash
# 开发构建（快速，包含调试信息）
cargo build

# 发布构建（优化，慢）
cargo build --release

# 构建特定 crate
cargo build -p lexer

# 清理构建产物
cargo clean
```

### 测试命令

```bash
# 运行所有测试
cargo test

# 运行特定 crate 的测试
cargo test -p lexer

# 运行单个测试
cargo test test_name

# 运行并显示输出
cargo test -- --nocapture

# 运行并显示详细信息
cargo test -- --show-output

# 使用 nextest（更快）
cargo nextest run
```

### 代码检查

```bash
# 运行 clippy
cargo clippy --all-targets --all-features

# 严格模式（将警告视为错误）
cargo clippy -- -D warnings

# 检查特定 crate
cargo clippy -p lexer
```

### 代码覆盖率

```bash
# 生成 HTML 报告
cargo tarpaulin --out Html

# 生成并在浏览器中打开
cargo tarpaulin --out Html && open tarpaulin-report.html
```

### 文档

```bash
# 构建文档
cargo doc

# 构建并在浏览器中打开
cargo doc --open

# 构建所有依赖的文档
cargo doc --no-deps
```

## Git 工作流

### 分支策略

- `master` - 稳定版本
- `develop` - 开发分支（可选）
- `feature/*` - 功能分支
- `bugfix/*` - 修复分支
- `docs/*` - 文档分支

### 提交规范

遵循 [Conventional Commits](https://www.conventionalcommits.org/) 规范：

```
<type>(<scope>): <subject>

<body>

<footer>
```

**类型（type）**：
- `feat`: 新功能
- `fix`: 修复 bug
- `docs`: 文档
- `style`: 代码格式（不影响功能）
- `refactor`: 重构
- `perf`: 性能优化
- `test`: 测试
- `chore`: 构建/工具配置

**示例**：
```
feat(lexer): add support for Unicode identifiers

Implement Unicode identifier recognition according to Go spec.

Closes #42
```

## 调试

### 使用 println!

```rust
println!("Debug: {:?}", value);
```

### 使用 dbg! 宏

```rust
let result = dbg!(some_expression);
```

### 使用 GDB/LLDB

```bash
# 构建带调试信息的版本
cargo build

# 使用 GDB
gdb target/debug/your-binary

# 使用 LLDB
lldb target/debug/your-binary
```

### 使用 VS Code 调试

在 `.vscode/launch.json` 中配置：

```json
{
    "version": "0.2.0",
    "configurations": [
        {
            "type": "lldb",
            "request": "launch",
            "name": "Debug unit tests",
            "cargo": {
                "args": [
                    "test",
                    "--no-run",
                    "--lib"
                ],
                "filter": {
                    "name": "lexer",
                    "kind": "lib"
                }
            },
            "args": [],
            "cwd": "${workspaceFolder}"
        }
    ]
}
```

## 性能分析

### 使用 perf（Linux）

```bash
# 构建发布版本
cargo build --release

# 收集性能数据
perf record target/release/your-binary

# 查看报告
perf report
```

### 使用 flamegraph

```bash
# 安装
cargo install flamegraph

# 生成火焰图
cargo flamegraph
```

## 常见问题

### 编译缓存问题

```bash
# 清理并重新构建
cargo clean
cargo build
```

### rust-analyzer 不工作

```bash
# 重启 rust-analyzer
# 在 VS Code 中：Ctrl+Shift+P -> "Reload Window"

# 重新生成元数据
cargo check
```

### 测试失败

```bash
# 单独运行失败的测试以获取更多信息
cargo test failing_test_name -- --nocapture
```

## 资源

### 官方文档
- [Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Cargo Book](https://doc.rust-lang.org/cargo/)

### 编译器开发
- [rustc Dev Guide](https://rustc-dev-guide.rust-lang.org/)
- [Crafting Interpreters](https://craftinginterpreters.com/)

### 社区
- [Rust Users Forum](https://users.rust-lang.org/)
- [r/rust](https://reddit.com/r/rust)
- [Rust Discord](https://discord.gg/rust-lang)

## 贡献检查清单

在提交 PR 之前，确保：

- [ ] 代码通过 `cargo test`
- [ ] 代码通过 `cargo clippy`
- [ ] 代码已格式化（`cargo fmt`）
- [ ] 添加了必要的测试
- [ ] 更新了相关文档
- [ ] 提交信息符合规范
- [ ] 没有未解决的 TODO 或 FIXME（除非有对应的 issue）

## 获取帮助

如果遇到问题：

1. 查阅本文档和项目文档
2. 搜索已有的 GitHub Issues
3. 在社区提问（Rust Users Forum、Discord）
4. 创建新的 GitHub Issue
