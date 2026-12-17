# Rust 教程重构工作区

## 1. 项目说明

本目录用于保存 Rust 教程全面重构过程中的设计文档、讨论决策、知识研究和阶段性成果。

本次重构不以现有教程的章节结构为设计基础，而是从目标学习者和最终培养目标出发，重新设计知识体系、课程结构、学习路径和实践体系。

本目录中的文档是重构过程的持续记录。它们与实际教程内容分离，不直接构成教程章节。

## 2. 重构目标

面向具有基本编程经验、但没有 Rust 经验的学习者，建立一套从 Rust 入门到能够独立开展中等复杂度工程开发的完整教程。

教程需要帮助学习者：

- 理解 Rust 的核心语言机制和设计理念。
- 掌握类型系统、所有权、借用和生命周期。
- 理解内存安全、并发安全和异步编程模型。
- 熟练使用标准库、Cargo 和常见开发工具。
- 具备需求分析、模块设计、类型设计、测试、调试和工程交付能力。
- 能够进一步进入不同 Rust 应用领域开展专项学习。

## 3. 文档结构

| 文件 | 用途 |
|---|---|
| README.md | 工作区说明和文档索引 |
| principles.md | 已经确认的重构原则 |
| decisions.md | 讨论决策、理由、影响及状态 |
| project-blueprint.md | 八阶段总体蓝图、阶段依赖和设计治理机制 |
| work-plan.md | 八阶段详细执行流程、工作规范和质量门槛 |
| progress.md | 当前进度、阶段工作项状态、GitHub 基线和进度变更历史 |
| knowledge-map.md | 十个技术知识领域及其知识地图 |
| knowledge-mapping-candidate-v0.2.md | T01—T16 主题—领域映射总表、知识点级候选归属及交叉职责；当前仍为 Candidate |
| 主题审查记录 | [t01-review-record.md](t01-review-record.md)、[t02-review-record.md](t02-review-record.md)、[t03-review-record.md](t03-review-record.md)、[t04-review-record.md](t04-review-record.md)、[t05-review-record.md](t05-review-record.md)、[t06-review-record.md](t06-review-record.md)、[t07-review-record.md](t07-review-record.md)、[t08-review-record.md](t08-review-record.md)、[t09-review-record.md](t09-review-record.md)、[t10-review-record.md](t10-review-record.md)、[t11-review-record.md](t11-review-record.md)、[t12-review-record.md](t12-review-record.md)、[t13-review-record.md](t13-review-record.md)、[t14-review-record.md](t14-review-record.md)、[t15-review-record.md](t15-review-record.md)、[t16-review-record.md](t16-review-record.md) |
| global-knowledge-inventory.md | 全局知识盘点方法、范围、粒度、候选主题和验收规则 |
| global-knowledge-inventory-review.md | 全局知识盘点第一轮审查 G-01—G-18 的完整结论 |
| research/authoritative-sources.md | 权威资料核查记录 |

## 4. 文档状态

统一使用以下状态标记：

- **Draft**：讨论草案，尚未形成完整方案。
- **Candidate**：已经形成候选方案，但尚未完成审查或确认。
- **Confirmed**：已经获得明确确认。
- **Superseded**：已经被后续方案取代，保留历史记录。

状态描述的是文档或决策的确认程度，不代表 Git 文件是否已经提交。

## 5. 当前进度入口

当前阶段、工作重点、主题审查进度、阻塞项和进度变更历史统一维护在 [progress.md](progress.md)。

八阶段详细工作流程、阶段启动条件、交付物、质量检查和完成条件统一维护在 [work-plan.md](work-plan.md)。

总体阶段模型和治理机制以 [project-blueprint.md](project-blueprint.md) 为准。本文不复制动态进度，避免多个文档出现互相矛盾的状态。

## 6. 工作约束

- 原有教程只作为可复用素材，不作为新架构的设计基线。
- 知识地图应先建立足以支持课程设计的框架和初步内容，不要求在教程编写前达到穷尽和完美。
- 不把知识地图直接转换为章节目录。
- 已确认原则和决策应持续记录。
- 候选方案必须明确标注状态。
- 不得将尚未讨论的内容写成已确认结论。
- 任何仓库修改、提交或推送均须获得用户明确授权。

## 7. 文档维护

- principles.md 记录稳定的项目原则。
- decisions.md 记录讨论过程中的重要决策及状态变化。
- project-blueprint.md 记录总体阶段模型、阶段交付与验收、阶段依赖和设计治理规则。
- work-plan.md 记录八阶段的详细执行流程和统一工作管理规范。
- progress.md 记录动态进度、工作项状态、基线、阻塞项和进度变更历史。
- knowledge-map.md 维护十个技术知识领域及独立的应用领域矩阵；具体知识清单允许在后续工作中迭代完善，历史版本由 Git 管理。
- knowledge-mapping-candidate-v0.2.md 维护 T01—T16 的主题—领域映射总表、知识点级候选归属和交叉职责；全局复核完成前保持 Candidate。
- t01-review-record.md 至 t16-review-record.md 分别保存对应主题的职责、粒度和主题内部一致性审查记录。
- global-knowledge-inventory.md 维护全局知识盘点方法、候选主题、完整性审查、正式验收和后续校准记录。
- research/authoritative-sources.md 保存资料核查结果和参考来源。
- 主题审查和正式验收应保留独立记录，并关联对应知识地图版本及基线。
- 新增设计成果应根据职责放入独立文档，不应将所有内容堆积到 README 中。
