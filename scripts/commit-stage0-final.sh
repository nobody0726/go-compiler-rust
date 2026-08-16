#!/bin/bash
# 阶段 0 完成 - 最终提交脚本

cd /Users/yhome/workspace/source_code/go_compiler_cpp

# 清理可能的 git 锁文件
rm -f .git/index.lock .git/HEAD.lock

# 添加所有新文件
git add -A

# 提交
git commit -m "feat(stage0): complete project setup with learning materials

完成阶段 0：项目准备

新增内容：
✅ Rust workspace 结构（13 个 crate）
✅ GitHub Actions CI/CD 配置
✅ 项目文档（README, 架构设计, 开发指南）
✅ 测试框架目录结构
✅ 编译器原理学习笔记

Crates（13 个模块）:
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

文档（5 个主要文档）:
- README.md: 项目说明和快速开始
- docs/architecture.md: 完整架构设计文档
- docs/development.md: 开发环境和工作流指南
- docs/learning/00-overview.md: 编译器原理概览学习笔记
- tests/README.md: 测试说明

CI/CD:
- .github/workflows/ci.yml: GitHub Actions 配置
  - 代码格式检查 (rustfmt)
  - 代码质量检查 (clippy)
  - 构建和测试（stable + 1.75.0）
  - 代码覆盖率 (tarpaulin + codecov)
  - 文档构建

配置文件:
- Cargo.toml: Workspace 配置
- rust-toolchain.toml: Rust 版本锁定（1.75.0）
- .gitignore: 排除 go-go1.27rc3 和构建产物

辅助脚本:
- scripts/create-crates.sh: 批量创建 crate 的脚本
- scripts/commit-stage0.sh: 提交脚本

测试结构:
- tests/unit/: 单元测试目录
- tests/integration/: 集成测试目录
- tests/e2e/: 端到端测试目录

学习成果:
- 完成编译器原理概览学习
- 理解编译器的前端-中端-后端结构
- 了解各编译阶段的作用和实现方法
- 掌握 IR、AST、SSA 等核心概念

下一步: 阶段 1 - 实现最小可行编译器（MVP）
"

# 推送到 GitHub
git push origin master

echo ""
echo "✅ 阶段 0 完成！"
echo ""
echo "已完成的任务："
echo "  ✓ Rust workspace 结构"
echo "  ✓ GitHub Actions CI/CD"
echo "  ✓ 项目文档"
echo "  ✓ 测试框架"
echo "  ✓ 编译器原理学习笔记"
echo ""
echo "项目统计："
echo "  - 13 个 Rust crate"
echo "  - 5 个主要文档"
echo "  - 1 个 CI/CD 配置"
echo "  - 3 个测试目录"
echo ""
echo "GitHub 仓库: https://github.com/nobody0726/go-compiler-rust"
echo ""
echo "下一步: 阶段 1 - 词法分析器"
