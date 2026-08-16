# Go 编译器端到端梳理文档

本目录用于梳理 Go 1.27rc3 工具链从源码到 Linux ELF 的完整编译/链接过程。

## 文档列表

| 文件 | 内容 |
|---|---|
| [00-overview.md](00-overview.md) | 目标、范围、端到端总图和术语 |
| [01-frontend.md](01-frontend.md) | syntax 与 types2 前端接口 |
| [02-ir.md](02-ir.md) | types、ir、noder 与 Unified IR |
| [03-middleend.md](03-middleend.md) | 去虚拟化、内联、逃逸分析和 walk |
| [04-ssa-codegen.md](04-ssa-codegen.md) | SSA 和机器码生成 |
| [05-object-format.md](05-object-format.md) | obj.Prog、goobj 和 archive |
| [06-link-elf.md](06-link-elf.md) | 链接器与 Linux ELF |
| [07-interface-contracts.md](07-interface-contracts.md) | 阶段边界和接口契约 |
| [08-module-boundaries.md](08-module-boundaries.md) | 语言无关的模块拆分 |
| [09-testing-strategy.md](09-testing-strategy.md) | 测试资产、分层和差分验证 |
| [10-language-decision-and-rust-mapping.md](10-language-decision-and-rust-mapping.md) | Rust 决策与模块映射 |

## 阅读顺序建议

1. 先读 [00-overview.md](00-overview.md)。
2. 按实现阶段读 01 到 06。
3. 重点看 [07-interface-contracts.md](07-interface-contracts.md)。
4. 开始重写前看 [08-module-boundaries.md](08-module-boundaries.md) 和 [09-testing-strategy.md](09-testing-strategy.md)。
5. 进入实现时看 [10-language-decision-and-rust-mapping.md](10-language-decision-and-rust-mapping.md)。
