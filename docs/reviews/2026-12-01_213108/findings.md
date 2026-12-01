# 全量审查问题清单

## P0

### FR-001：稳定工具链配置包含 nightly 专属组件

**范围：** `rust-toolchain.toml`、Miri 相关章节。

项目固定 stable 1.75.0，却在 components 中声明 `miri`。Miri 的安装和运行需要单独处理 nightly 工具链。此配置可能导致工具链初始化失败，Miri 章节命令与项目环境说明不一致。

**建议：** 明确 stable/nightly 分工，单独说明 Miri 工具链安装和运行，并同步修订章节命令。

### FR-002：Cargo Workspace 成员路径与仓库实际布局不一致

**范围：** 根 `Cargo.toml`、`README.md`、项目目录。

Workspace 声明的 `examples/...` 和 `projects/...` 路径与实际项目目录不匹配；README 的目录切换命令也引用不存在路径。根 Workspace 可能无法加载，仓库级命令和文档指引不可靠。

**建议：** 以仓库真实目录统一 members、exclude、项目路径和 README 命令，并用 cargo metadata 验证。

## P1

### FR-003：泛型、Trait 与生命周期章节内容不完整

031、032、033 相关章节只有提纲或极少内容，缺少支撑后续学习的系统讲解。泛型约束、Trait bound 和生命周期等核心抽象缺少基础教学，后续章节与项目出现知识断层。

**建议：** 补齐动机、规则、示例、常见错误和练习，并回查所有依赖章节。

### FR-004：内部可变性与同步章节存在语义及示例错误

Cell 并非只能存储 Copy 类型；RefCell 示例在借用仍存活时调用 borrow_mut；Condvar 示例 join 作用域错误；Mutex 可在满足约束时跨线程共享；WaitGroup 与 Semaphore 语义不同。

**影响与建议：** 读者会形成错误的类型约束、借用规则和同步原语模型。按真实 API 语义重写定义和示例，补充借用生命周期、共享约束和同步原语适用场景。

### FR-005：异步章节存在 Future、任务和取消语义错误

`tokio::spawn` 示例传入闭包而非 Future；丢弃 JoinHandle 不会自动取消任务；`tokio::try_select!` 不存在；select 取消安全解释不足；codec 路径应核对 `tokio_util::codec`。

**影响与建议：** 任务生命周期、取消行为和网络 API 可能被误解，部分示例无法编译。按明确的 Tokio/tokio-util 版本核对 API、依赖、导入和 cancellation safety。

### FR-006：过程宏章节示例与 Syn 2 API 不兼容

示例使用 `AttributeArgs`、`NestedMeta`、`name_value.lit` 等与 Syn 2 不兼容的 API；`parse_macro_input!` 错误处理方式不正确；过程宏 crate 限制描述不准确。

**建议：** 明确 Syn 主版本，按对应 API 更新示例，区分宏展开限制与普通辅助代码能力。

### FR-007：PhantomData 与 Unsafe 章节存在关键语义错误

MyVec Drop 示例调用未定义的 `pop()`；裸指针与 PhantomData 的 Send/Sync 解释不准确；union 读取不能简单断言必然 UB；`mem::forget` 会阻止析构并可能泄漏资源。

**建议：** 依据 Rust Reference/Rustonomicon 重写语义，逐项检查 unsafe 不变量、初始化、析构和所有权转移。

### FR-008：项目先修知识与实际要求不匹配

CLI、配置管理、data-pipeline、多线程文件处理器等项目提前要求 clap、serde、泛型、Trait、生命周期、零拷贝、工作窃取及额外库；部分项目仍引用旧章节编号。

**建议：** 建立项目先修矩阵，将必要知识前置教学，或在项目中显式补充，并更新章节引用。

### FR-009：PGO 示例使用非标准 Cargo profile 字段

性能章节把 `pgo = true` 写入 `[profile.release]`，这不是 Cargo 标准 profile 字段；`codegen-units = 1` 的加速编译建议也需重新核对。

**建议：** 区分 Cargo 字段与 rustc/PGO 工作流，解释采样、反馈和重新编译步骤及参数权衡。

## P2

### FR-010：章节编号、标题编号与引用路径不一致

存在章节编号跳跃、标题编号与文件编号不一致、旧章节引用未同步等问题，影响导航与定位。

**建议：** 建立唯一章节索引，并统一校验目录、标题和交叉引用。

### FR-011：部分主题重复讲解且章节边界不清

关联函数、Option/Result、错误传播和异步入门等主题在相邻章节重复出现，章节职责和递进关系不清晰。

**建议：** 为每章定义单一教学目标，区分引入、深化和回顾，重复内容链接到权威讲解。

### FR-012：基础心智模型表述过度简化

Move/Copy、类型推导、数组内存布局、Future/Pin 和 Atomic 内存序的部分表述混淆语言语义与实现细节。

**建议：** 标注类比边界，先解释语言保证，再介绍常见实现；补充可推演的内存序示例。

### FR-013：所有项目采用统一验收标准，未体现项目差异

不同规模项目统一要求固定覆盖率、集成测试、README/CHANGELOG、Miri、性能或部署评分，未区分项目性质和风险。

**建议：** 按 CLI、库、服务、Unsafe/并发项目分层制定验收标准。

## 验证状态

以上问题基于基线源码和配置静态审阅；本轮未执行完整构建、测试或逐例运行。修订时应在目标工具链和依赖版本下复核。
