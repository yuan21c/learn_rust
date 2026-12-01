# 修订计划 B：异步、过程宏与性能示例

- 对应问题：FR-005、FR-006、FR-009；并处理 FR-012 在 Future/Pin 主题中的直接表述问题
- 前置批次：A；后续批次：C
- 状态：**待用户批准执行**

## 1. 目标

修正异步执行模型、Tokio API、任务句柄和取消安全说明；使过程宏示例与 Syn 2 API 一致；修复 PGO 与 Cargo profile 的概念混淆。

审查时的核对起点为 Rust 2021、Tokio 1.40、Syn 2.0。实际修订前必须重新检查仓库当前依赖和代码，不能仅凭计划假设版本未变化。

## 2. 计划修改文件

| 文件 | 修改目标 |
|---|---|
| src/05-阶段4-高级系统编程/051-FutureWaker执行器.md | 准确解释 Future::poll、Waker、Context、Pin 与执行器调度；区分概念模型和可运行实现 |
| src/05-阶段4-高级系统编程/052-asyncawait入门.md | 修复 async/await、Future 与运行时关系的基础说明，避免将 async 函数等同于线程 |
| src/05-阶段4-高级系统编程/054-深入async.md | 深化状态机、Pin、自引用约束、任务调度和取消语义 |
| src/05-阶段4-高级系统编程/056-创建异步任务.md | 修复 tokio::spawn 参数、任务生命周期、JoinHandle 丢弃和 abort 说明 |
| src/05-阶段4-高级系统编程/061-解析数据帧.md | 核对 tokio-util Codec API、路径、trait 实现和数据帧解析示例 |
| src/05-阶段4-高级系统编程/062-select多路复用.md | 移除不存在的 tokio::try_select! 用法；解释分支取消与取消安全 |
| src/06-阶段5-元编程与生态/066-过程宏简介与proc-macro-crate.md | 修正过程宏能力边界、crate 限制与示例入口 |
| src/06-阶段5-元编程与生态/068-自定义derive宏.md | 更新 Syn 2 AST 解析和生成示例，修复错误处理 |
| src/06-阶段5-元编程与生态/073-过程宏的crate组织与发布.md | 说明 proc-macro crate 组织、依赖和调用方结构 |
| src/09-阶段8-工程实践/095-编译优化LLVM-LTO-PGO.md | 删除非标准 profile 字段用法，准确描述 PGO 工作流及参数 |
| src/09-阶段8-工程实践/096-编译速度提升.md | 重新核对 codegen-units 等参数的编译时间/运行性能权衡 |

## 3. 实施步骤

1. 读取目标章节和实际 Cargo 配置，记录当前 Tokio、tokio-util、Syn、Rust edition/version。
2. 修订 051：解释 Future 的惰性、poll/wake 协作、Pin 的作用和限制；区分教学型执行器与生产运行时。
3. 修订 052、054：明确 async block/function 返回 Future；解释状态机、await 挂起与恢复；避免把 Pin 描述成“禁止移动所有字段”的简单规则。
4. 修订 056：将 tokio::spawn 示例改为传入 Future；解释 Send + 'static 等边界；说明 JoinHandle 表示任务结果句柄，丢弃句柄不等于取消任务；区分 abort、任务完成和运行时关闭。
5. 修订 061：核对 Decoder/Encoder 等 trait 所属 crate 和模块路径，按当前依赖版本调整 import、trait 签名和示例。
6. 修订 062：使用真实存在的 select API；解释分支竞争、未选中分支 future 的 drop、循环中的取消安全风险，并给出安全与非安全操作示例。
7. 修订 066、068、073：按 Syn 2 更新解析 API；用正确的 syn::Error/parse_macro_input! 模式处理错误；准确描述 proc-macro crate 的导出和组织限制。
8. 修订 095：移除把 pgo = true 当作 Cargo release profile 字段的写法；说明采集 profile、运行代表性工作负载、合并/使用 profile 数据及重新构建的流程，区分工具链参数和 Cargo profile 字段。
9. 修订 096：核对编译速度建议，明确 codegen-units、LTO 等对编译耗时、二进制体积和运行性能的权衡。
10. 检查跨章节术语、API 路径、代码和依赖版本，并执行适用验证。

## 4. 实施约束

- 不修改 Cargo.toml/Cargo.lock，不添加或升级依赖。
- 如果现有依赖无法支持计划中的 API，先记录版本冲突并暂停相关修改，向用户提出选择。
- Tokio 示例必须区分 runtime、task、Future 和 OS thread。
- 取消安全不能简化为“select 会取消其他任务”；应准确说明 future 被 drop 与 spawned task 生命周期的差别。
- 过程宏示例必须区分 proc-macro crate 与普通调用 crate 的职责。
- PGO 示例不得将工具链参数伪装成 Cargo profile 的合法字段。

## 5. 验收标准

- tokio::spawn 示例传入符合 API 的 Future，生命周期与 Send 约束准确。
- JoinHandle 丢弃、abort、任务结束及 runtime 关闭的语义无混淆。
- 不再出现不存在的 tokio::try_select! API。
- select 章节正确解释分支取消和取消安全。
- Codec 导入路径和 trait 签名与实际依赖版本一致。
- Syn 2 示例不再使用不兼容的旧 API，宏错误处理可编译。
- proc-macro crate 组织与限制描述准确。
- Cargo profile 不再包含伪造的 pgo = true 字段；PGO 步骤可按所述工具链执行。
- 编译优化建议准确描述参数权衡。
- 相关代码通过适当 cargo check/test 或独立示例编译验证；mdBook 构建结果有记录。

## 6. 验证

对异步示例执行与当前依赖匹配的 cargo check/test；用独立 proc-macro crate 和调用 crate 验证宏示例（不改项目依赖配置）；核对 PGO 命令和配置的工具链支持；运行链接检查和 mdBook build（环境允许时）。未运行的性能实验或平台相关步骤明确标记 Unverified。
