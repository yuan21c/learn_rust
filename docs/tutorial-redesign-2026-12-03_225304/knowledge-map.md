# Rust 教程知识地图

> **状态：Candidate**
>
> **当前定位：** 知识地图框架已确认；各领域的具体知识清单仍为候选内容，后续随课程设计和教程编写持续完善。
>
> 本文用于建立 Rust 教程的知识覆盖基线，不是最终章节目录，也不是课程教学顺序。
>
> 当前采用十个技术知识领域作为分类框架。应用领域与专项路径另行组织，不作为同级技术知识领域。知识地图不要求在教程编写前穷尽 Rust 的全部知识。

## 1. 知识地图标记体系

知识地图中的每个知识点应分别考虑以下维度。各维度彼此独立，不得相互推导或混为一谈。

### 1.1 知识覆盖优先级（Coverage Priority）

| 优先级 | 定义 |
|---|---|
| P0 | 必须明确纳入知识地图，确保课程设计时不会遗漏 |
| P1 | 重要知识，应纳入知识地图；具体课程安排视培养目标和教学需要确定 |
| P2 | 深入、低频或领域性知识，可作为专项、拓展或参考内容 |

**P0 不表示必须安排在核心主线，也不表示必须达到最高教学深度。** 覆盖优先级只回答知识是否以及以何种优先程度进入知识地图。

### 1.2 课程安排（Placement）

| 标记 | 含义 |
|---|---|
| Core | 核心主线，所有学习者都需要学习 |
| Shared | 多条专项路径共同依赖的共享专题 |
| Specialization | 特定专项路径中的知识 |
| Reference | 参考或拓展内容，不属于当前核心教学要求 |

课程安排与覆盖优先级、教学深度分别判断。

### 1.3 教学深度（Teaching Depth）

| 标记 | 含义 |
|---|---|
| Must Master | 必须掌握：能解释机制、边界并独立应用 |
| Must Understand | 必须理解：能说明核心原理、设计动机和典型用法 |
| Introductory Awareness | 初步了解：认识概念、用途和进一步学习方向 |

本维度与项目原则中的「必须掌握、必须理解、初步了解」保持一致。

### 1.4 教学进程（Teaching Progression）

- **First Introduction：** 首次引入，建立必要概念和心智模型。
- **Systematic Learning：** 系统学习，解释机制、规则、边界和常见问题。
- **Application Deepening：** 应用深化，在复杂工程或专项场景中综合运用。

教学进程描述同一知识点在教学中的递进，不等同于课程阶段编号或严格的先修关系。

### 1.5 稳定性、Edition 与版本约束

- **Stability：** Stable、Nightly / Unstable，或其他明确的实验状态。
- **Platform：** 标记依赖操作系统、硬件架构或目标平台的能力。
- **Edition：** 记录相关语法或行为涉及的 Edition；不得把 Edition 与 Rust 编译器版本混为一谈。
- **Version / MSRV：** 记录语言特性、标准库 API 或依赖要求的最低 Rust 版本；具体到知识点或独立示例/项目。

教程开发工具链固定使用 **Rust 1.100**，示例以 Rust 1.100 的语言和标准库能力为基准，默认采用 **Edition 2024**。

采用 Edition 2024 的示例最低需要 **Rust 1.85.0**。如需兼容更低版本，可以在适当情况下使用更早 Edition，并明确标注 Edition 和最低版本。每个独立示例或项目的 MSRV 必须同时满足其 Edition、实际使用的语言特性、标准库 API 和依赖要求；不得笼统宣称兼容所有更低版本。

工具链版本、Edition 和 MSRV 是不同维度：工具链由 `rust-toolchain.toml` 等方式固定，Edition 在 Cargo Manifest 中声明，MSRV 可通过 `rust-version` 声明。

这些标记是知识点的横向属性，不构成新的知识域。

## 2. 十个技术知识领域

### 01. 开发环境与工具链

**职责：** 建立 Rust 开发工具链的使用能力，理解工具的职责、配置和日常工作流。重点回答如何安装、配置和使用工具，不承担复杂项目的工程组织设计。

**P0**

- Rust 安装与工具链组成。
- rustup 和 Stable 工具链。
- rustc 与 Cargo 基本工作流。
- 项目创建、编译、运行和检查。
- Rust Analyzer。
- rustfmt 与 Clippy。
- 编译错误诊断。
- 基本调试。

**P1**

- Toolchain Profiles 与 Components。
- Stable、Beta、Nightly。
- 版本日期工具链。
- 目录级工具链覆盖。
- `rust-toolchain.toml`。
- Target Triple。
- 交叉编译基础。
- rustdoc。
- GDB / LLDB。
- Miri。
- 工具链固定和更新策略。

**P2**

- 多目标交叉编译环境。
- 链接器配置。
- 编译缓存分析。
- 构建时间诊断。
- Sanitizer 工具链集成。
- 平台专用调试器。
- 工具链内部机制。

**边界**

- rustup Profile 是组件安装策略，不是 Cargo Build Profile。
- Rust Target Triple 不等于 Cargo Target。
- rustup、rustc、Cargo 的安装配置和日常命令使用归入本领域；编译器内部处理机制归入第 07 领域；利用 Cargo 组织和维护多包工程归入第 10 领域。

### 02. 语言基础与程序表达

**职责：** 建立 Rust 语言的基本表达能力，并在早期建立所有权与借用的初步心智模型。

**P0**

- 程序结构。
- Crate 与 Module 初步概念。
- 变量绑定与可变性。
- 基本类型与字面量。
- 运算符和控制流。
- 函数。
- 表达式与语句。
- 作用域。
- 基本模式匹配。
- 结构体、枚举和元组的基本使用。
- 集合与字符串基础。
- 错误处理初步。
- 基础所有权与借用。

**P1**

- Item、Statement、Expression、Block。
- Path 与 Visibility。
- 模块声明与路径解析。
- 名称解析。
- 属性和条件编译。
- Edition 的作用。
- 类型推导。
- 模式匹配规则。
- 方法调用基础。
- 闭包基础。
- 常量与静态项。
- 临时值与作用域的基础认知。

**P2**

- 复杂模式绑定规则。
- 高级表达式求值细节。
- 复杂名称解析场景。
- Edition 迁移细节。
- 高级闭包类型行为。

**基础所有权候选内容**

- 变量绑定与值的关系。
- Move 与 Copy 的初步区别。
- String 与 `&str`。
- 函数参数中的所有权转移。
- 引用与借用。
- 不可变引用和可变引用。
- 基本借用规则。
- 返回值与所有权转移。

**边界**

第 02 层负责建立语言使用能力和基础心智模型。第 04 层负责完整解释所有权、借用检查、生命周期及复杂边界。

### 03. 类型系统与数据建模

**职责：** 使用 Rust 类型系统表达数据结构、行为约束、抽象边界和 API 契约。

**P0**

- 基本类型与复合类型。
- 结构体、枚举和元组。
- Option 与 Result。
- 泛型。
- Trait 与 Trait Bound。
- 关联类型。
- 常见 Trait 的实现与使用。
- 类型推导。
- 类型别名。
- Newtype。
- 静态分派与动态分派基础。

**P1**

- Trait Object。
- Dyn Compatibility。
- Supertrait。
- 关联常量。
- 默认泛型参数。
- Trait 一致性。
- Coherence。
- Orphan Rule。
- Blanket Implementation。
- 类型强制转换。
- Deref Coercion。
- Function Pointer。
- Closure Type。
- Const Generics。
- GAT。
- PhantomData。
- Typestate。

**P2**

- Subtyping。
- Variance。
- 高级类型约束设计。
- 复杂 Trait 求解和重叠实现边界。
- 高级泛型 API 设计。
- 复杂 Const Generics。
- 类型级编程技术。

**必须区分**

- 类型推导与显式类型标注。
- Trait Bound 与 Trait Object。
- 静态分派与动态分派。
- 类型别名与 Newtype。
- Coercion、Deref Coercion、Subtyping 和显式类型转换。
- Trait 实现规则与方法调用规则。

### 04. 所有权、借用与生命周期

**职责：** 完整解释 Rust 所有权系统及其静态安全检查机制。

**P0**

- Ownership。
- Move 与 Copy。
- Borrowing。
- 引用规则。
- 可变与不可变借用。
- 作用域。
- 生命周期基础。
- 函数和方法中的所有权设计。
- Borrow Checker 的基本工作方式。

**P1**

- Place Expression 与 Value Expression。
- Move Path。
- Partial Move。
- Reborrow。
- 临时值作用域。
- NLL。
- 控制流中的借用分析。
- 生命周期省略规则。
- 生命周期标注和边界。
- 闭包捕获与所有权。
- 返回引用。
- 结构体生命周期。
- Trait 与生命周期约束。

**P2**

- HRTB。
- Variance。
- Subtyping 与生命周期关系。
- 复杂 Reborrow。
- 复杂闭包捕获。
- 高级 API 生命周期设计。
- 复杂泛型与生命周期交互。

**知识目标**

学习者应能解释所有权规则的设计动机，分析借用检查和生命周期约束，并将这些规则应用于复杂 API 设计。

### 05. 内存模型与资源管理

**职责：** 建立 Rust 内存与资源模型，解释内存布局、值与指针的有效性、别名约束、初始化、析构、智能指针及内部可变性的底层机制。

**P0**

- Stack 与 Heap。
- 值的存储与移动。
- 资源管理。
- RAII。
- Drop。
- Box。
- String 与 Vec 的基本内存行为。
- 常见智能指针。
- 内存分配和释放的基本概念。

**P1**

- 静态存储。
- Size、Alignment 和 Padding。
- `repr`。
- DST 与 Fat Pointer。
- Rc、Arc、Weak。
- Cell、RefCell、OnceCell、OnceLock。
- 内存分配器。
- Raw Pointer 的底层表示与语义。
- 指针有效性、别名规则与 Pointer Provenance。
- 初始化。
- Drop 顺序。
- Panic Unwind 与 Abort。

**P2**

- Validity Invariants。
- Undefined Behavior。
- MaybeUninit。
- ManuallyDrop。
- UnsafeCell 与内部可变性的底层机制。
- Drop Check、析构顺序与 Partial Move。
- mem::replace、mem::take、mem::swap、mem::forget。
- Pin 与 Pin Projection 的内存稳定性约束。
- NonNull。
- Pin / Unpin 的底层约束。
- 自定义分配器。
- 内存布局控制。
- 高级内存管理。

**边界**

- 栈与堆是理解模型，不应描述为所有 Rust 值都能简单归类的绝对规则。
- 智能指针必须按语义差异讲解。
- 指针有效性、别名规则和 Pointer Provenance 的底层模型归入本领域；第 09 领域在此基础上讨论 Unsafe 操作的安全契约。
- UnsafeCell 是内部可变性的底层基础，归入本领域；第 09 领域讨论如何基于它构建安全抽象。
- Pin 的底层约束归入本领域，其 Future 应用归入第 06 领域。

### 06. 并发与异步编程模型

**职责：** 理解并发与异步编程模型及其运行机制，解释线程安全、同步、任务执行、调度和取消等概念；不以某个具体运行时的 API 作为知识组织主线。

**P0**

- 线程基础。
- 共享状态与消息传递。
- 线程创建和管理。
- Channel。
- Mutex。
- Arc。
- Send 与 Sync。
- 并发错误与数据竞争。
- Future 与 async/await 的基础模型。
- 异步任务和执行器的基本概念。

**P1**

- RwLock。
- Condvar。
- Barrier。
- 原子类型。
- Memory Ordering。
- 线程局部存储。
- Future、Poll、Context、Waker 的执行模型。
- Pin 与 Unpin。
- Async State Machine。
- Executor、Reactor、Task Scheduling。
- I/O Driver、Timer。
- Stream。
- Join 与 Select。
- Blocking/Async 协作。
- 背压。

**P2**

- 锁自由数据结构。
- 复杂原子操作。
- 内存序深入。
- 异步取消与 Cancellation Safety。
- 复杂任务调度。
- 异步运行时内部机制。
- Scoped Threads。
- Happens-before 与同步关系。
- Mutex Poisoning。
- Send Future 与任务生命周期。
- 高性能并发系统设计。

**知识目标**

学习者应理解 async 代码如何转化为 Future、Future 如何通过 Poll 驱动、Waker 如何唤醒任务，以及 Executor 如何调度任务。

### 07. 宏、元编程与编译机制

**职责：** 理解 Rust 代码生成、宏系统和编译过程。

**P0**

- 宏的基本用途。
- `macro_rules!` 基础。
- 常见派生宏的使用。
- 编译过程基本阶段。
- 编译错误和诊断。

**P1**

- Matcher 与 Transcriber。
- Fragment Specifier。
- Repetition。
- 递归宏。
- 宏卫生性。
- 过程宏。
- Derive、Attribute、Function-like Proc Macro。
- TokenStream 与 TokenTree。
- syn / quote。
- Const Evaluation。
- `const fn`。
- 编译目标与链接基础。

**P2**

- AST、HIR、THIR、MIR、LLVM IR。
- Query System。
- Incremental Compilation。
- Codegen。
- 优化过程。
- LTO。
- Codegen Units。
- Feature Gates。
- Inline Assembly。
- Compiler Intrinsics。
- 高级过程宏设计。

**边界**

- Cargo Build Scripts 归入第 10 层。
- `cfg`、`cfg_attr` 等语言属性在第 02 层介绍。
- Cargo Features 在第 10 层介绍。
- 编译器内部机制属于拓展知识。

### 08. 标准库与通用编程接口

**职责：** 围绕常见编程任务建立标准库与通用接口的使用能力，帮助学习者查找、选择和组合 API；不重复承担并发、异步等编程模型的完整机制教学。

**P0**

- Prelude。
- 常见基本类型及其方法。
- Option、Result。
- String、str、Vec、slice。
- 集合。
- Iterator。
- 常见 Trait。
- 文件与 I/O。
- 错误处理。
- 路径与文件系统。
- 时间。
- 环境变量。
- 进程。
- 线程与同步标准库 API 的基础使用。

**P1**

- `core`、`alloc`、`std` 的关系。
- Borrow、ToOwned、AsRef、AsMut。
- From、Into、TryFrom、TryInto、FromStr。
- Deref、DerefMut。
- Read、Write、Seek。
- Iterator 家族。
- Fn 系列。
- Send、Sync、Unpin。
- Drop。
- `any`、`borrow`、`marker`、`ascii`、`char`、`ffi`、`range`。
- mpsc；mpmc 等接口须按具体 Rust 版本和稳定性状态标注。
- 标准宏。
- 平台模块。
- OsStr、OsString。

**P2**

- 标准库内部实现。
- 平台特定 API。
- 高级 I/O 抽象。
- 高级同步原语。
- 标准库不稳定接口。
- 特殊架构接口。

**体系组织候选**

1. 基础类型与常用类型。
2. 字符串、文本、字节与 Unicode。
3. 集合与迭代器。
4. 通用 Trait 和类型转换。
5. 内存、指针和资源管理。
6. 错误处理。
7. I/O、文件系统、网络和进程。
8. 线程、同步与并发。
9. 时间、环境与平台抽象。
10. FFI 与底层接口。
11. 宏、Prelude 与模块组织。
12. `core`、`alloc`、`std` 的运行环境边界。

**文本处理必须区分**

- UTF-8 字节。
- Unicode Scalar Value 与 Rust `char`。
- 字素簇。
- `str` 与 `String`。
- `OsStr` 与 `OsString`。
- 字符边界与字节索引。

Rust `char` 不等同于用户可见文本中的一个完整字符。

### 09. 系统编程、安全与外部语言互操作

**职责：** 在所有权、借用和内存模型基础上，学习 Unsafe Rust 的安全契约、安全抽象，以及 Rust 与操作系统、硬件和外部语言的交互。

**P0**

- Unsafe 的作用与边界。
- Unsafe 场景中的 Raw Pointer 操作及其安全边界。
- Unsafe Block。
- 安全与不安全 API 的区别。
- 基本 FFI 概念。
- C ABI 基础。
- 外部资源管理。

**P1**

- Unsafe Function、Unsafe Trait、Unsafe Impl。
- Safety Contract。
- Soundness。
- 基于第 05 领域内存模型分析 Unsafe 操作的 Validity Invariants、Initialization、Aliasing 和 Pointer Provenance。
- Type Punning。
- Panic Safety。
- `repr(C)`。
- `extern`。
- C 字符串。
- 所有权跨 FFI 边界。
- bindgen。
- 操作系统 API。
- 文件描述符与句柄。
- 系统调用基础。

**P2**

- 自定义内存分配器。
- 复杂 FFI 安全封装。
- 信号与事件机制。
- 运行时入口。
- `no_std`。
- Panic Handler。
- Bootloader、Firmware、Kernel。
- Inline Assembly。
- SIMD。
- 硬件寄存器与中断。

**Unsafe 安全推理体系**

- 不安全操作的前置条件。
- Safety Contract 的责任边界。
- 类型有效性不变量。
- 指针可解引用性和别名约束。
- 初始化与析构的交互。
- Panic 或 Unwind 对不变量的影响。
- 安全抽象的构建。
- Soundness 的验证。

Miri、Sanitizer 和 Fuzzing 是辅助验证工具，不能替代安全契约分析。

### 10. 软件工程与开发实践

**职责：** 将语言、标准库和工具知识转化为可维护、可测试、可交付的软件工程能力，负责架构组织、公共 API、质量保障、依赖治理和长期维护。

**P0**

- Cargo Package、Crate、Manifest。
- 模块边界、分层架构、组件职责与依赖方向。
- 项目结构。
- 依赖管理。
- 模块组织。
- 错误处理架构与错误契约设计。
- 测试。
- 文档注释。
- 调试。
- 格式化。
- Lint。
- 基本版本管理与构建。

**P1**

- Workspace。
- Targets。
- Dependency Resolution。
- Cargo Features。
- Profiles。
- Build Scripts。
- Configuration。
- Registry。
- Source Replacement。
- Override / Patch。
- Cargo.lock。
- Rust Version / MSRV。
- SemVer。
- Unit、Integration、Doc Tests。
- Property Testing。
- Benchmark。
- Logging、Tracing、Metrics。
- CI。
- 发布。
- 公共 API 设计与兼容性。

**P2**

- Fuzzing。
- 高级性能分析。
- Build Cache 与 Build Timings。
- Registry Authentication 与 Credential Provider。
- Future Incompatibility Reports。
- 多平台、多版本、多 Feature 组合验证。
- 依赖治理：来源、许可证、漏洞和供应链风险。
- 可复现构建与多平台验证。
- 发布策略、弃用策略和长期维护。
- 配置管理、优雅关闭与资源清理。
- Profiling、性能基准和性能回归。
- 复杂 CI/CD。
- 发布自动化与长期维护。

**工程能力要求**

- Cargo 项目、依赖、构建和发布模型。
- 依赖解析、锁文件、版本兼容与 MSRV。
- Cargo Features 与 Rust `cfg`。
- Build Scripts 与过程宏的区别。
- 测试策略和文档测试。
- 代码诊断、调试、Profiling、Benchmark 和性能回归分析。
- 模块边界、分层架构、依赖方向和公共 API 设计。
- 日志、Tracing、Metrics 等可观测性实践。
- 运行配置、优雅关闭、资源清理和发布维护。
- API 兼容性与 SemVer。
- 依赖来源、漏洞和许可证治理。
- CI/CD 与可复现构建。


## 3. 应用领域与专项路径矩阵

应用领域与专项路径不是与十个技术知识领域并列的知识分类层。它们是将技术知识组合到实际问题域中的组织方式。

以下仅为候选应用领域，不代表已经决定建设正式专项路径，也不要求每个领域都成为独立课程。

| 候选应用领域 | 可能涉及的技术领域 | 当前定位说明 |
|---|---|---|
| CLI 工具 | 02、03、08、10 | 可作为核心主线的端到端实践，也可按需要扩展专项内容 |
| Web Backend / 异步服务 | 03、04、06、08、10 | 需要结合运行时、Web 框架和部署生态 |
| 数据库与数据系统 | 03、05、06、08、09、10 | 根据存储模型、并发和系统接口确定深度 |
| 网络协议与分布式系统 | 03、06、08、09、10 | 需区分协议知识、并发模型和具体基础设施 |
| 云基础设施 | 06、08、09、10 | 属于工程应用组合，不是单一 Rust 语言领域 |
| 嵌入式开发 | 01、05、06、08、09、10 | 强平台与硬件约束，通常涉及 no_std |
| FFI / 外部系统集成 | 05、09、10 | FFI 是技术能力主题，不应直接等同于应用领域 |
| WebAssembly | 01、08、09、10 | 属于平台和部署目标，可服务于不同应用领域 |
| GUI | 03、08、10 | 主要依赖具体 GUI 生态和平台 |
| 游戏与图形 | 05、06、08、09、10 | 可能涉及实时性、GPU 和平台能力 |
| 操作系统与底层系统 | 01、05、06、07、09、10 | 高级系统方向，需明确目标平台 |
| 科学计算、数据工程、AI/ML | 05、06、08、10 | 需根据生态成熟度和具体任务判断 |
| 密码学与安全 | 03、05、06、09、10 | 安全边界和正确性要求较高 |
| 编译器与开发工具 | 03、07、08、10 | 以语言处理、宏和编译机制为主要关联 |

正式专项路径在后续确定时，至少需要说明其目标场景、目标学习者、先修知识、独有知识、技术栈与版本约束、实践项目和验收标准。当前阶段不提前穷尽或冻结路径集合。

## 4. 跨领域知识归属

| 主题 | 主要归属 | 其他领域的职责 |
|---|---|---|
| 所有权与借用 | 04 | 02 建立基础模型；05 解释内存和资源行为；06 解释并发安全约束 |
| Trait | 03 | 04 讲生命周期约束；06 讲 Send/Sync；08 讲标准库 Trait；07 讲宏生成实现 |
| 生命周期 | 04 | 03 介绍类型约束；05 解释引用与存储关系；06 解释异步类型约束 |
| 类型强制转换 | 03 | 02 讲常见使用；04 讲借用相关转换 |
| 方法解析 | 02 | 03 讲 Trait 方法与类型关系；04 讲自动引用和借用影响 |
| 闭包 | 02 | 03 讲闭包类型；04 讲捕获与所有权；06 讲并发和异步应用 |
| 智能指针 | 05 | 08 介绍 API；04 解释借用限制；06 讲并发共享 |
| Pin / Unpin | 05 | 06 讲 Future 与异步状态机中的使用 |
| 指针有效性、别名与 Pointer Provenance | 05 | 09 在 Unsafe 操作中应用这些内存安全规则 |
| Unsafe Rust 与安全契约 | 09 | 05 提供内存模型基础；08 介绍标准库提供的安全抽象 |
| Async / Future | 06 | 02 介绍语法入口；05 讲 Pin 的底层约束；08 讲 std::future 等标准库接口；10 讲运行时与工程集成 |
| 宏 | 07 | 02 讲常见使用；03 讲派生宏生成类型实现；10 讲工程集成 |
| 编译 | 07 | 01 讲编译器使用；10 讲 Cargo 构建系统 |
| Cargo | 10 | 01 讲安装配置和基本命令；07 讲编译链路；应用项目中综合使用 |
| 标准库 | 08 | 05、06、09 深入相关机制；10 负责工程选型与集成 |
| no_std | 09 | 05 讲内存和分配环境；08 讲 core/alloc/std；在嵌入式等应用项目中综合使用 |
| FFI | 09 | 05 讲内存布局、指针和资源模型；08 讲标准库接口；10 讲构建、链接和项目集成 |
| 测试 | 10 | 01 介绍相关工具；08 讲标准库辅助能力；在应用项目中综合使用 |
| 性能 | 10 | 05 讲内存行为；06 讲并发性能；07 讲编译优化；应用场景中验证领域约束 |

每个技术知识主题有一个主要归属领域。其他领域可以再次涉及，但必须明确其教学目的。

## 5. 首次引入、系统学习与应用深化

| 知识主题 | 首次引入 | 系统学习 | 应用深化 |
|---|---|---|---|
| Rust 工具链 | 01 | 01 | 07、应用项目 |
| 语言语法与表达 | 02 | 02 | 03、04、07 |
| 类型系统 | 02 | 03 | 04、06、09 |
| 所有权与借用 | 02 | 04 | 05、06、09 |
| 生命周期 | 02 | 04 | 06、09 |
| 内存模型 | 02、05 | 05 | 06、09、应用项目 |
| Trait | 02、03 | 03 | 04、06、08、应用项目 |
| 宏 | 02 | 07 | 03、10、应用项目 |
| 标准库 | 02 | 08 | 05、06、09、应用项目 |
| 错误处理 | 02 | 02、08、10 | 应用项目 |
| 并发 | 02 | 06 | 09、应用项目 |
| 异步 | 02、06 | 06 | 08、应用项目 |
| Unsafe | 05、09 | 09 | 05、06、应用项目 |
| FFI | 09 | 09 | 10、应用项目 |
| Cargo | 01 | 10 | 07、应用项目 |
| 测试与调试 | 01、02 | 10 | 应用项目 |
| 性能分析 | 01、05 | 10 | 06、应用项目 |
| 应用领域 | 按具体领域 | 应用领域矩阵 | 专项路径 |

此表是教学进程的候选映射，不代表已经确定的课程章节顺序。

## 6. 核心主线、专项路径与共享专题映射

| 技术知识领域 | 核心主线 | 专项路径 | 共享专题 |
|---|---|---|---|
| 01 工具链 | 基础工具链和日常开发 | 交叉编译、平台工具链 | 通用工具配置专题 |
| 02 语言基础 | 全部核心内容 | 领域特定语言使用 | 无 |
| 03 类型系统 | 核心类型系统 | 高级类型设计 | 无 |
| 04 所有权 | 核心所有权、借用和生命周期 | 复杂生命周期设计 | 无 |
| 05 内存模型 | 内存与资源管理基础 | 高级内存管理 | 为 Unsafe 专题提供内存安全基础 |
| 06 并发异步 | 并发安全与异步基础模型 | 运行时、复杂并发系统 | 无 |
| 07 宏与编译 | 常见宏、编译基本机制 | 过程宏、编译器开发 | 无 |
| 08 标准库 | 常用标准库和通用 Trait | 平台和领域专用 API | 无 |
| 09 系统安全 | Unsafe 与 FFI 安全基础 | no_std、底层系统开发 | 无 |
| 10 工程实践 | Cargo、测试、调试、文档和发布基础 | 大型工程、CI/CD、性能和供应链 | 无 |


该表为候选映射。具体知识是否属于核心主线、专项路径或共享专题，仍需结合完整性审查和课程阶段设计确认。

## 7. 主要先修关系

### 语言与类型基础

语言基础 → 类型系统 → 所有权与生命周期。

### 内存与底层安全

所有权与生命周期 → 内存模型与资源管理 → 系统编程与安全。

### 并发与异步

类型系统与所有权 → 内存模型 → 并发与异步。

### 工程与专项应用

工具链与语言基础 → 软件工程与开发实践 → 生态与应用领域。

以上是主要依赖关系，不是严格线性课程顺序。

工程实践和标准库使用应伴随语言学习逐步出现，而不是全部推迟到后期。

## 8. 稳定性与平台属性

知识点应根据实际情况标记：

- Stable。
- Nightly / Unstable。
- Platform-specific。

标记内容可以包括稳定性、替代方案、平台限制和后续变化风险。

不得将 Nightly 能力误写成 Stable Rust 的通用能力，也不得将平台特定接口描述为跨平台能力。

## 9. 当前完整性审查重点

当前知识地图已根据权威资料核查补强以下内容：

- Edition 与语言版本差异。
- 名称解析、模块解析和可见性。
- 模式绑定规则。
- 方法解析、自动引用和 Deref Coercion。
- Trait Coherence 与 Orphan Rule。
- 闭包捕获与所有权。
- 临时值作用域与析构。
- 常量、静态项和 Const Evaluation。
- Prelude 与通用 Trait。
- Unicode、UTF-8 和平台字符串。
- core、alloc、std 边界。
- Unsafe 类型有效性与内存重解释。
- Panic Safety。
- Cargo 依赖解析、Features、Targets、Workspaces。
- Cargo MSRV、Registry、Build Scripts、Profiles。
- 文档测试与 API 文档。

仍需进一步检查：

1. 软件工程完整性，包括架构设计、API 设计、兼容性、供应链和长期维护。
2. 专项路径的生态成熟度、先修关系和实践项目。
3. 高级语言机制进入核心主线的最低合理深度。
4. 各知识域之间是否存在遗漏、重复或职责冲突。

## 10. 当前结论

- 知识地图的分类框架采用十个技术知识领域；原第 11 层「生态与应用领域」调整为独立的应用领域与专项路径矩阵。
- 十个技术领域的职责边界和已讨论确认的交叉归属原则已经确定。
- 知识地图中的具体知识点清单仍为 Candidate，不代表已经完成穷尽式盘点，也不代表每个条目都必须成为独立教学单元。
- P0/P1/P2 只表达知识覆盖优先级；课程安排、教学深度、教学进程、稳定性、Edition 和 MSRV 分别判断。
- 每个知识点应有一个主要技术领域归属。跨领域出现时，说明其教学角色：首次引入、机制深化或工程应用。
- 核心主线与专项路径的组织模式已经确认；具体专项路径集合和课程阶段尚未确定。
- 教程开发工具链固定为 Rust 1.100，默认 Edition 2024；Edition 2024 示例最低兼容 Rust 1.85.0。更低版本兼容应按示例/项目明确 Edition 和 MSRV。
- 本地图用于指导知识整理和课程设计，不是最终章节目录，不要求在开始教程编写前达到穷尽或完美状态。

后续工作应尽快转向各技术领域的实际知识内容整理、初版课程结构和教程编写。知识地图在这些工作中按需修正，并通过后续全量审查、增量审查和修订持续完善。
