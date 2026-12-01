# 审查设计（Review Design）

批次：FR-BATCH-2026-11-29_220406 | 阶段：阶段三 调用 brainstorming Skill 做审查前设计准备

## 1. 任务分类

本次任务属于有界（Bounded）路径：对仓库中已存在的 src/、SUMMARY.md、examples/、projects/、tests/ 做范围明确的改进分析（彻底梳理并重新编号）；现成流程可读；产出限于 docs/reviews/ 下的审查文档，不修改实际书籍内容。因此本阶段仅在对话中给出一份简短设计，写入 review-design.md，不写规格文件，不调用 writing-plans。

## 2. 项目定位与目标读者

| 维度 | 内容 |
| 项目定位 | 面向有其他编程语言经验的零基础 Rust 学习者的中文教程，以 Rust 官方文档为主，代码经过实际测试 |
| 目标读者 | 有 C/C++/Java/Python/Go 等其他语言经验，但 Rust 零基础的学习者 |
| 教学目标 | 帮助读者从零构建 Rust 完整知识体系，掌握所有权/借用/生命周期等核心机制，并能通过阶段性项目和毕业工程项目验证理解 |
| 书籍形态 | mdBook 可构建图书，src/ 为正文，SUMMARY.md 为目录导航 |
| 审查聚焦 | 编号混乱问题：src/ 书籍内容编号、SUMMARY.md 编号、以及 examples/ projects/ tests/ target/ 等下游同步编号，三者必须完全一致 |

## 3. 需要重点检查的教学设计问题

| 问题 | 依据 | 审查方法 |
| 文件名前缀编号 / 文件内标题章节编号 / SUMMARY 编号 三层完全脱节 | project-overview 第 3 章三层对照表，40+ 样本全部不一致 | 逐文件读取前 8 行标题，与 SUMMARY 编号、文件名前缀逐一核对 |
| 重复章节编号（第 37/50/51 章等） | project-overview 第 4 章 | 对比所有文件内第 N 章 标题，找出重复编号 |
| SUMMARY 缺失宏编程/FFI/性能分析 33 章 | project-overview 第 5 章 | 对比 find src 实际目录与 SUMMARY 条目 |
| SUMMARY 路径错误（阶段 2 链接缺 02- 前缀） | project-overview 第 5 章 | 直接检查 SUMMARY.md 第 31 行链接 |
| 专题库条目不全（缺 10 篇） | project-overview 第 5 章 | 对比 src/专题库/ 实际 20 篇与 SUMMARY 列出的 10 篇 |
| 下游目录 examples/projects/tests 与书籍章节对应关系不明 | README.md 项目结构说明 | 枚举 examples/、projects/、tests/ 文件，与 src/ 章节做内容映射 |

## 4. 审查范围确认

- 必须覆盖：src/ 所有 132 个 .md 文件（含 SUMMARY.md、附录、专题库、子项目索引），不得跳过；
- 必须同步更新（审查层面记录，不修改）：examples/、exercises/、projects/、tests/、target/，必要时建议重新组织以与 src/ 书籍内容对应；
- 不修改：任何实际书籍内容、docs/ 以外的项目文件；本阶段仅产出审查文档。

## 5. 潜在系统性风险

| 风险 | 影响 | 应对 |
| 重新编号后所有章节内交叉引用（如参见第 N 章）需要同步更新，否则链接失效 | 学习者点击章节内引用跳转错误 | 在 findings 中逐章记录内部交叉引用，在 full-review 中给出批量更新建议 |
| SUMMARY.md 路径错误（如 核心抽象/ 缺前缀）导致 mdBook 构建目录缺章 | 构建失败或目录不完整 | 检查所有 SUMMARY 链接是否指向存在的文件 |
| 下游 examples/projects/tests 文件名编号与书籍章节编号不一致 | 读者无法通过编号找到对应示例/项目 | 在 review-framework 中把下游同步列为必须验证项 |
| 工作区存在未提交修改，HEAD commit 不足以重建完整审查状态 | 基线不可复现 | 已在 review-manifest.md 明确记录基线限制 |

## 6. 审查思路

1. 以 src/ 文件内标题章节编号为 内容真理，以 SUMMARY.md 编号和文件名前缀为 待校准对象；
2. 逐章提取每个文件的实际章节号、所属阶段、前置/后续依赖，建立完整编号映射表；
3. 找出重复、冲突、缺失、路径错误，分级记录到 findings/；
4. 交叉验证章节内的交叉引用（前置要求/后续关联）是否指向正确编号；
5. 梳理下游 examples/projects/tests 与章节的对应关系，提出同步编号建议；
6. 生成 full-review.md 与 baseline.md，为后续 revision 重新编号提供可复现基线。

## 7. 产出文件清单（本批次目录）

- review-manifest.md（阶段一，已完成）
- project-overview.md（阶段二，已完成）
- review-design.md（阶段三，本文）
- review-framework.md（阶段四，下一步）
- findings/FR-*.md（阶段五，逐问题记录）
- cross-chapter-analysis.md（阶段六）
- full-review.md（阶段七）
- baseline.md（阶段八）