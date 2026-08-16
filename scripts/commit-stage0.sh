#!/bin/bash
# 阶段 0 完成 - 提交脚本

cd /Users/yhome/workspace/source_code/go_compiler_cpp

# 清理可能的 git 锁文件
rm -f .git/index.lock .git/HEAD.lock

# 添加所有新文件
git add -A

# 提交
git commit -m "feat(stage0): complete project setup

完成阶段 0：项目准备

新增内容：
- Rust workspace 结构（13 个 crate）
- GitHub Actions CI/CD 配置
- 项目文档（README, 架构设计, 开发指南）
- 测试框架目录结构
- rust-toolchain 版本锁定

Crates:
- common: 共享工具和数据结构
- lexer: 词法分析
- parser: 语法分析
- ast: AST 定义
- sema: 语义分析
- hir: 高级 IR
- mir: 中级 IR
- ssa: SSA IR 和优化
- codegen: 代码生成
- objfile: 目标文件格式
- linker: 链接器
- runtime-glue: 运行时接口层
- driver: 编译器驱动

文档：
- docs/architecture.md: 架构设计文档
- docs/development.md: 开发指南
- README.md: 项目说明
- tests/README.md: 测试说明

CI/CD:
- .github/workflows/ci.yml: GitHub Actions 配置
  - 代码格式检查 (rustfmt)
  - 代码质量检查 (clippy)
  - 构建和测试
  - 代码覆盖率
  - 文档构建
"

# 推送到 GitHub
git push origin master

echo "✅ 阶段 0 完成并已推送到 GitHub"
