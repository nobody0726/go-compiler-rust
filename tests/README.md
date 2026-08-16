# 测试目录说明

本目录包含 Go 编译器重写项目的所有测试。

## 目录结构

```
tests/
├── unit/           # 单元测试
├── integration/    # 集成测试
└── e2e/           # 端到端测试
```

## 测试类型

### 单元测试（Unit Tests）

位置：`tests/unit/` 和各 crate 的 `src/` 目录中

测试单个模块或函数的行为，与其他模块隔离。

示例：
- 词法分析器识别 token 的正确性
- 语法分析器构建 AST 节点
- 类型检查器验证类型兼容性

### 集成测试（Integration Tests）

位置：`tests/integration/`

测试多个模块组合的行为。

示例：
- 词法分析器 + 语法分析器
- 前端完整流程（lexer → parser → sema）
- IR 转换流程（AST → HIR → MIR → SSA）

### 端到端测试（End-to-End Tests）

位置：`tests/e2e/`

测试完整的编译流程：源码 → 可执行文件 → 运行验证。

示例：
- 编译并运行 Hello World
- 编译包含函数调用的程序
- 编译使用 struct 和 method 的程序

## 运行测试

```bash
# 运行所有测试
cargo test

# 运行特定类型的测试
cargo test --test integration
cargo test --test e2e

# 运行单个 crate 的测试
cargo test -p lexer

# 带详细输出
cargo test -- --nocapture
```

## 测试覆盖率

使用 `cargo-tarpaulin` 生成覆盖率报告：

```bash
cargo tarpaulin --out Html
```

## 测试约定

1. **命名规范**：测试函数使用 `test_` 前缀
2. **文档**：复杂的测试应该有注释说明测试目的
3. **隔离**：测试之间应该相互独立，不依赖执行顺序
4. **快速**：单元测试应该快速运行（< 100ms）
5. **确定性**：测试结果应该是确定的，不依赖外部状态
