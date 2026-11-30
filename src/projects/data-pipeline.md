# 项目：通用数据处理库

**阶段**：阶段 2 - 核心抽象
**前置知识**：第 31-35 章
**规模**：~500 行
**工期**：~1-2 天

## 核心需求
1. `Processor<T>` Trait 定义处理接口
2. 泛型管道 `Pipeline<I, O, P: Processor<I, O>>`
3. 生命周期管理：零拷贝处理
4. 组合器：`map`、`filter`、`fold`
6. 单元测试：多种 Processor 实现

## 架构设计

```mermaid
graph TD
    A[输入数据] --> B[Pipeline]
    B --> C[Processor 1]
    C --> D[Processor 2]
    D --> E[输出结果]
```

## 模块划分

| 模块 | 职责 | 关键类型 |
|------|------|----------|
| `trait` | Processor Trait 定义 | `Processor<I, O>` |
| `pipeline` | 管道组合 | `Pipeline<I, O, P>` |
| `processors` | 内置处理器 | `map`/`filter`/`fold` |
| `collectors` | 结果收集 | `collect()` |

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