# 全局一致性审查覆盖情况

## 1. 文档目的与状态

本文追踪本批次全局一致性审查的实际执行情况。

当前状态：**第一层领域职责边界、第二层知识对象归属和第三层跨主题关系审查均已完成；GCR-G01—GCR-G12 已完成（48/48 条关系），相关归档 PR #30—#37 均已合并。第四层 2.3.4 Phase 0—Phase 5 全部完成并归档，整体状态为 Completed。**

各审查层次和审查组分别维护状态。只有完成对应范围的检查并记录审查结论后，才能标记为 `Reviewed`。

## 2. 状态定义

| 状态 | 含义 |
|---|---|
| Not Reviewed | 尚未开始审查 |
| In Review | 正在审查 |
| Reviewed | 已完成检查并记录结论 |
| Deferred | 经确认后推迟审查，并记录原因 |
| Excluded | 经确认后排除审查，并记录原因 |

注意：

- `Reviewed` 只代表该范围已经检查并记录结论。
- `Reviewed` 不代表其中的关系必然正确。
- `Reviewed` 不代表相关 Finding 已经解决。
- `Deferred` 和 `Excluded` 必须记录理由，并经过确认。

## 3. 整体审查覆盖

| 审查层次 | 审查范围 | 状态 |
|---|---|---|
| 第一层：领域职责边界 | D01—D10 | Reviewed |
| 第二层：知识对象归属 | T01—T16，共 279 个对象 | Reviewed |
| 第三层：跨主题关系 | 本批次 48 条独立候选关系及审查组 | Reviewed |
| 第四层：全局一致性复核 | 领域、归属、关系、结论与问题闭环 | Reviewed |

第一层、第二层和第四层属于全局范围审查，可以分批呈现进度，但不因此建立额外的正式审查组。

第四层 2.3.4 的 Phase 0—Phase 5 均已完成并归档。Phase 3 的 3.1—3.14 全部完成，正式形成 GCR-F001（Resolved）、GCR-D001（Confirmed）和三项本批次后续 Pending；九项 O 类关系完整性候选全部 Resolved。Phase 4 完成判定及 Phase 5 最终归档均已完成，2.3.4 整体状态为 Completed。五维结论见 [phase-2-review.md](./phase-2-review.md)，Phase 3 汇总见 [findings.md](./findings.md) 与 [decisions-and-pending.md](./decisions-and-pending.md)，Phase 4 完成判定见 [phase-4-review.md](./phase-4-review.md)。

第三层按照 `review-inventory.md` 中确定的审查组逐组执行。

### 3.1 第四层 Phase 2：五个维度复核

| 维度 | 审查结论 | 阶段状态 |
|---|---|---|
| 领域一致性 | Consistent | Reviewed |
| 归属一致性 | Consistent | Reviewed |
| 关系完整性 | Pending Discussion | Reviewed（候选处理留待 Phase 3） |
| 结论一致性 | Adjustment Required | Reviewed（状态同步留待归档处理） |
| 问题闭环性 | Pending Discussion | Reviewed（待决事项处理留待 Phase 3） |

Phase 2 已完成并由用户确认。`Reviewed` 表示本维度复核及结论记录已完成，不表示相关问题均已解决。详见 [phase-2-review.md](./phase-2-review.md)。

## 4. 第三层审查组进度

| 审查组 | 主要审查范围 | 状态 |
|---|---|---|
| GCR-G01 | R001—R007 | Reviewed |
| GCR-G02 | R008、R012、R013、R015、R037 | Reviewed |
| GCR-G03 | R009—R011（R038 已并入 R010） | Reviewed |
| GCR-G04 | R016—R018 | Reviewed |
| GCR-G05 | R019—R023、R036、R041、R042 | Reviewed |
| GCR-G06 | R024、R034、R035、R039 | Reviewed |
| GCR-G07 | R025、R043、R044 | Reviewed |
| GCR-G08 | R014、R026、R029、R045 | Reviewed |
| GCR-G09 | R027、R028、R040 | Reviewed |
| GCR-G10 | R030、R047、R048 | Reviewed |
| GCR-G11 | R031、R032 | Reviewed |
| GCR-G12 | R033、R050、R051 | Reviewed |

R046、R049 已确认不再作为独立关系，不计入审查关系覆盖率；其原始内容由 Inventory 中指定的替代关系承接，并保留追溯记录。

## 5. 覆盖率统计

覆盖率只计算已完成审查的范围，不以审查组启动、讨论次数或 Finding 关闭数量替代。

建议分别统计：

### 5.1 领域覆盖率

- 已审查领域数 / 纳入审查的领域数。
- Deferred 和 Excluded 单独统计，不计入已审查数。

### 5.2 知识对象覆盖率

- 已完成归属审查的对象数 / 纳入审查的对象数。
- 当前：279/279 个最终知识对象已完成主要归属与职责覆盖审查，并经用户确认。
- 以最终知识对象 ID 去重。
- 不将来源 ID、跟踪项或已降级子项重复计入。

### 5.3 关系覆盖率

- 已完成关系审查的关系数 / 纳入审查的关系数。
- 当前基准为 48 条独立候选关系；已完成审查 48 条（GCR-G01—GCR-G12），关系审查覆盖率为 48/48。R006、R021 的结论为 Not Applicable，但已完成审查，仍计入已审查数量。如后续确认新增、合并或退役关系，应先更新 Inventory，再同步调整分母。
- R038 作为已并入关系保留追溯，不重复计数；R046、R049 不作为独立关系计数。

### 5.4 Finding 处理率

Finding 的处理进度与审查覆盖率分开统计。

建议记录：

- 已确认 Finding 数。
- Fixed 数。
- Resolved 数。
- Accepted 数。
- Deferred 数。
- Rejected 数。
- Unverified 数。
- Open 数。

`Fixed` 必须经过验证后才能转为 `Resolved`。`Unverified` 不能视为已解决。

## 6. 审查组状态与历史

审查组状态变化应保留历史记录。

如果已完成的审查组因新发现的关系而需要重新检查：

1. 将状态从 `Completed` 调整为 `In Progress`。
2. 记录触发重新审查的关系或 Finding。
3. 记录受影响的原结论。
4. 完成重新检查后再次标记 `Completed`。
5. 保留原结论及本次变更原因。

不设置独立的 `Reopened` 状态。

## 7. 当前进度摘要

| 指标 | 当前值 |
|---|---:|
| 顶层知识领域 | 10 |
| 已审查领域 | 10 |
| 知识对象 | 279 |
| 已审查知识对象 | 279 |
| 独立候选关系 | 48 |
| 已合并关系（追溯项） | 1（R038 → R010） |
| 已退役独立关系（追溯项） | 2（R046、R049） |
| 正式审查组 | 12 |
| 已完成审查组 | 12 |
| 进行中审查组 | 0 |
| 尚未审查组 | 0 |
| 已确认 Finding | 1 |
| 已解决 Finding | 1 |

说明：第一至第三层审查均已完成；第四层 2.3.4 Phase 0—Phase 5 全部完成，整体状态为 Completed。Phase 3 正式 Finding 为 1 项（GCR-F001，Resolved），正式 Decision 为 1 项（GCR-D001，Confirmed），本批次后续 Pending 为 3 项；九项 O 类候选全部 Resolved。逐条关系结论见 [relationship-review.md](./relationship-review.md)，2.3.2 详细结论见 [object-ownership.md](./object-ownership.md)，Phase 4 完成判定见 [phase-4-review.md](./phase-4-review.md)，最终关闭核验见 [phase-5-review.md](./phase-5-review.md)。

## 8. 进度更新规则

- 只有实际开始审查后才能将状态更新为 `In Review`。
- 只有完成检查、记录结论后才能更新为 `Reviewed`。
- 只有经确认才能使用 `Deferred` 或 `Excluded`。
- 关系覆盖率和 Finding 处理率必须分别维护。
- 新增、合并、退役关系时，应同步核对 Inventory 与 Coverage 的统计口径。
- 不得为了提高覆盖率而将未实际检查的对象标记为已审查。
