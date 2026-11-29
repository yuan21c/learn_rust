# 阶段性项目：CLI 参数解析器

**阶段**：阶段 0 - 入门基础
**前置知识**：第 1-6 章
**规模**：~300 行
**工期**：~1 天

## 核心需求
1. 支持子命令：`add`、`list`、`done`、`remove`
2. 参数验证、帮助信息
3. JSON/Pretty 输出选项
4. 配置文件支持 (`~/.config/todo.toml`)

## 架构设计

```mermaid
graph TD
    A[输入] --> B[解析器]
    B --> C[处理器]
    C --> D[输出]
```

## 模块划分

| 模块 | 职责 | 关键类型 |
|------|------|----------|
| `cli` | 参数解析 | `clap::Parser` |
| `parser` | 配置解析 | `serde::Deserialize` |
| `processor` | 核心逻辑 | 泛型 Trait |
| `output` | 结果输出 | `serde::Serialize` |

## 验收标准
- [ ] 编译通过：`cargo build --release`
- [ ] 单元测试 ≥80% 覆盖：`cargo test`
- [ ] 集成测试：端到端场景
- [ ] 文档完整：`README.md`、`CHANGELOG.md`
- [ ] 代码质量：`cargo clippy -D warnings`、`cargo fmt --check`
- [ ] Miri 通过 (含 unsafe)：`cargo miri test`

## 评分细则 (总分 100)

| 维度 | 权重 | 评分点 |
|------|------|--------|
| 架构设计 | 25% | 模块化、解耦、可扩展 |
| 代码质量 | 25% | 风格、类型安全、错误处理 |
| 测试覆盖 | 20% | 单元/集成/边界 |
| 文档 | 15% | README、注释、变更日志 |
| 性能/部署 | 15% | 基准、二进制大小、容器化 |