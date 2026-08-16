# Rust 环境搭建指南

本文档提供 macOS 上 Rust 开发环境的完整安装步骤。

## 安装 Rust

### 方法 1：使用 rustup（推荐）

rustup 是 Rust 官方的工具链管理器。

```bash
# 下载并安装 rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 安装过程中选择默认选项（按 1 然后回车）
```

安装完成后，需要重新加载环境变量：

```bash
# 加载 Rust 环境
source $HOME/.cargo/env

# 或者重启终端
```

### 验证安装

```bash
# 检查 Rust 编译器版本
rustc --version
# 应该输出：rustc 1.xx.x (hash date)

# 检查 Cargo 版本
cargo --version
# 应该输出：cargo 1.xx.x (hash date)

# 检查 rustup 版本
rustup --version
# 应该输出：rustup 1.xx.x (hash date)
```

## 安装必需组件

```bash
# 安装 rustfmt（代码格式化）
rustup component add rustfmt

# 安装 clippy（代码检查）
rustup component add clippy

# 安装 rust-analyzer（IDE 支持）
rustup component add rust-analyzer

# 验证安装
rustfmt --version
cargo clippy --version
rust-analyzer --version
```

## 设置项目使用的 Rust 版本

我们的项目锁定在 Rust 1.75.0：

```bash
cd /Users/yhome/workspace/source_code/go_compiler_cpp

# 安装指定版本
rustup install 1.75.0

# 项目会自动使用 rust-toolchain.toml 中指定的版本
```

## 验证项目编译

```bash
cd /Users/yhome/workspace/source_code/go_compiler_cpp

# 检查项目（快速检查语法）
cargo check

# 构建项目
cargo build

# 运行测试
cargo test

# 运行 clippy
cargo clippy

# 格式化代码
cargo fmt --check
```

### 预期结果

由于我们只创建了骨架代码，应该看到：

```
   Compiling common v0.1.0
   Compiling lexer v0.1.0
   Compiling parser v0.1.0
   ...
   Finished dev [unoptimized + debuginfo] target(s) in X.XXs
```

所有测试应该通过（每个 crate 都有一个占位测试）。

## 安装可选工具

### cargo-watch（自动重新编译）

```bash
cargo install cargo-watch

# 使用方式：在项目目录下
cargo watch -x check -x test
```

### cargo-nextest（更快的测试运行器）

```bash
cargo install cargo-nextest

# 使用方式
cargo nextest run
```

### cargo-tarpaulin（代码覆盖率）

```bash
cargo install cargo-tarpaulin

# 使用方式
cargo tarpaulin --out Html
```

### cargo-edit（管理依赖）

```bash
cargo install cargo-edit

# 使用方式
cargo add some-dependency      # 添加依赖
cargo rm some-dependency       # 删除依赖
cargo upgrade                  # 升级依赖
```

## 配置 VS Code（推荐）

如果使用 VS Code，安装以下插件：

```bash
# 打开 VS Code
code /Users/yhome/workspace/source_code/go_compiler_cpp

# 安装推荐插件：
# 1. rust-analyzer（Rust 语言支持）
# 2. CodeLLDB（调试支持）
# 3. Even Better TOML（TOML 文件支持）
# 4. Error Lens（错误高亮）
```

VS Code 配置文件（`.vscode/settings.json`）：

```json
{
    "rust-analyzer.check.command": "clippy",
    "editor.formatOnSave": true,
    "rust-analyzer.cargo.features": "all"
}
```

## 常见问题

### Q1: 安装脚本下载慢

**解决方案**：使用国内镜像

```bash
# 使用清华镜像
export RUSTUP_DIST_SERVER=https://mirrors.tuna.tsinghua.edu.cn/rustup
export RUSTUP_UPDATE_ROOT=https://mirrors.tuna.tsinghua.edu.cn/rustup/rustup

# 然后再运行安装命令
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Q2: cargo build 慢

**解决方案**：配置国内 crates.io 镜像

编辑 `~/.cargo/config.toml`（如果不存在则创建）：

```toml
[source.crates-io]
replace-with = 'tuna'

[source.tuna]
registry = "https://mirrors.tuna.tsinghua.edu.cn/git/crates.io-index.git"
```

### Q3: rust-analyzer 占用 CPU 高

**解决方案**：

1. 等待首次索引完成
2. 关闭不必要的特性：
   ```json
   {
       "rust-analyzer.cargo.buildScripts.enable": false
   }
   ```

## 完成检查清单

验证环境是否正确配置：

```bash
cd /Users/yhome/workspace/source_code/go_compiler_cpp

# 1. 检查版本
rustc --version    # 应该是 1.75.0 或更高
cargo --version
rustfmt --version
cargo clippy --version

# 2. 检查项目
cargo check        # 应该成功
cargo test         # 所有测试应该通过
cargo clippy       # 不应该有警告

# 3. 格式化检查
cargo fmt --check  # 应该没有需要格式化的文件

# 4. 构建
cargo build        # 应该成功
cargo build --release  # 发布版本应该成功
```

如果以上命令都成功，Rust 环境就配置好了！✅

## 下一步

环境搭建完成后：

1. **提交阶段 0 成果**：
   ```bash
   ./scripts/commit-stage0-final.sh
   ```

2. **开始阶段 1**：词法分析器开发

3. **参考文档**：
   - 开发指南：`docs/development.md`
   - 架构设计：`docs/architecture.md`
