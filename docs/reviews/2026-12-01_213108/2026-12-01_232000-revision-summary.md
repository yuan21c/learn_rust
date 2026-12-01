# B 批修订总结：异步、过程宏与性能示例

- 修订批次：B
- 所属全量审查批次：2026-12-01_213108
- 来源报告：[full-review.md](./full-review.md)
- 来源问题：[findings.md](./findings.md)
- 执行计划：[revision-plan-B.md](./revision-plan-B.md)
- 修订时间：2026-12-01_232000（Asia/Shanghai）

## 1. 用户批准与执行条件

用户已批准 A–D 分批修订计划，并明确授权通过 GitHub API 创建提交、更新 master，作为 revision Skill Git 只读限制的特例。

用户本轮明确要求：需要 Rust 工具链环境的验证先全部跳过。本批因此只执行文件读取、源码静态复核、Markdown 结构检查和 GitHub 变更范围检查；未执行编译、Cargo 测试、Miri、Clippy、mdBook 构建或 PGO 性能实验。

## 2. 实际修改

### 051 Future、Waker 与执行器

重新组织 Future、poll、Pending、Context、Waker、Executor、Runtime 和 Task 的职责。将“零运行时开销”等绝对化表述改为更准确的协作模型。定时器 Future 只在首次 poll 启动后台线程，并保存最新 Waker；移除不可用的伪代码执行器实现。

### 052 async/await 入门

修正 async 与线程、并发与并行的混淆；使用标准库 Poll；解释 await 挂起的是当前任务，不是阻塞整个运行时线程；明确 Tokio main 宏的作用和所需 features。

### 054 深入 async

修正“每个 await 恰好一个状态”“每个 Future 必然自引用/!Unpin”等过度简化。分别解释跨 await 保存的局部变量、Pin/Unpin、Send 与 'static，并补充 Future 被 drop 不会回滚外部副作用。

### 056 创建异步任务

将 tokio::spawn 的错误闭包参数改为 async Future；准确解释 Send + 'static；纠正 JoinHandle 被 drop 会取消任务的错误说法：drop 会分离任务；使用 abort() 请求取消，并 await 观察结果。

### 061 解析数据帧

将错误的 `tokio::util::codec` 路径改为 `tokio_util::codec`；补充 StreamExt、SinkExt 和独立示例所需依赖；修订 Decoder/Encoder 示例；补充半包、粘包、UTF-8 错误和最大帧长度边界。

### 062 select 多路复用

删除不存在的 tokio::try_select! API 用法；改用真实 tokio::select! 分支处理 Result。解释分支 Future 被 drop 与 spawned task 的区别、JoinHandle drop/abort 行为、取消安全、默认公平性和 biased 模式。修正通道关闭时循环退出逻辑。

### 066 过程宏简介与 proc-macro-crate

修正过程宏 crate 的公共导出边界说明；明确私有辅助模块和普通依赖仍可使用；修正属性宏返回 TokenStream 的示例；补充 proc-macro-crate 处理依赖重命名的机制。

### 068 自定义 derive 宏

修正 Syn 2 的 parse_macro_input! 错误处理：该宏解析失败时会生成编译错误 token 并提前返回，不返回 Result。补充泛型与 where 子句处理、split_for_impl、syn::Error 语义错误诊断和 proc-macro-crate 依赖路径解析。

### 073 过程宏 crate 组织与发布

修正“proc-macro crate 不能包含普通代码”和“依赖受限于少数 crate”的错误描述；解释公共导出边界。将三 crate 模式调整为 trait/API crate + derive crate 的常见两 crate 方案，internals crate 改为按复用和测试需求可选。修正重导出与使用方结构。

### 095 编译优化、LTO 与 PGO

删除非法的 `[profile.release] pgo = true`；改为 rustc profile-generate/profile-use 参数工作流，补充代表性工作负载、llvm-profdata 合并和工具链兼容性说明。

### 096 提升编译速度

修正 codegen-units 的权衡：减少单元可能降低并行度并延长开发构建，而不是普遍加速。区分 dev 与 release profile，说明 LTO 通常增加构建成本。

## 3. 路径核对差异

原计划中 066、068、073、095、096 的目录前缀与当前 master 目录树不一致。当前仓库实际把这 11 个目标章节都放在 `src/05-阶段4-高级系统编程/`。本批只修改相同章节文件的实际路径，没有移动文件，也没有扩展章节范围。

## 4. 问题状态

| 问题 | 本批结果 | 当前状态 |
|---|---|---|
| FR-005 | Future/Waker、Pin、spawn、JoinHandle、Codec、select 和取消语义已修订 | Fixed，待工具链验证及后续审查 |
| FR-006 | Syn 2 解析、错误处理和 proc-macro crate 组织已修订 | Fixed，待示例编译及后续审查 |
| FR-009 | 移除非标准 PGO profile 字段，修订 PGO 工作流 | Fixed，待工具链/平台验证 |
| FR-012 | 修订 Future/Pin 相关错误表述 | 部分处理；其余项仍按原计划待后续处理 |

Fixed 表示修改已写入，不代表已经通过编译或独立审查；本批按用户要求跳过工具链验证，因此不将这些问题标记为 Resolved。

## 5. 验证结果

静态检查和跳过项详见 [2026-12-01_232000-verification.md](./2026-12-01_232000-verification.md)。

## 6. 范围控制

- 仅修改计划中的 11 个章节文件。
- 另新增本批验证记录和修订总结。
- 未修改 Cargo.toml、Cargo.lock、rust-toolchain.toml、README、项目代码、CI、Agent 配置或 Skill 文件。
- 未添加或升级依赖。
- 未执行计划外重构。
- A 批此前未执行的工具链验证仍保持跳过状态；未将其混入 B 批结论。

