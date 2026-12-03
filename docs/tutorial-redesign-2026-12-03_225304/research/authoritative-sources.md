# Rust 权威资料核查记录

> **状态：Candidate**
>
> 本文记录知识地图形成过程中已经完成的四组权威资料核查。
>
> 核查目的是识别知识遗漏、深度不足、知识归属不清和稳定性边界，而不是直接将官方文档目录转换为课程目录。

## 1. 核查原则

- 优先使用 Rust 官方文档和官方项目资料。
- 区分语言规范、标准库 API、工具链行为和编译器实现细节。
- 不将 Nightly / Unstable 能力误认为 Stable Rust 能力。
- 不将平台特定接口描述为跨平台能力。
- 官方文档覆盖的内容不意味着所有内容都必须进入核心主线。
- 核查结果用于完善知识地图，最终教学深度由课程设计决定。

## 2. Rust Reference

**官方资料：**

- Rust Reference：<https://doc.rust-lang.org/reference/>

**资料定位**

Rust Reference 是 Rust 语言主要参考资料，主要说明语言规则，不是入门教材，也不是标准库参考。

它通常不负责说明 rustc 或 Cargo 的详细行为，也不规定编译器允许或禁止的所有优化细节。

主要覆盖 Stable Rust，语言规则的组织和内容可能持续调整。

**识别出的补强内容**

### 语言结构和语法

- Edition 差异与迁移。
- 词法与语法边界。
- Item、Statement、Expression 和 Block。
- 模块解析与 Crate 根。
- 名称解析与可见性。
- Item 属性与条件编译。

### 表达式和模式

- 表达式求值。
- 临时值作用域。
- 模式绑定规则。
- Binding Modes。
- 默认绑定模式。
- 可反驳性。

### 类型和方法解析

- 方法解析。
- 自动引用与接收者调整。
- UFCS。
- Trait 一致性。
- Coherence。
- Orphan Rule。
- 重叠实现。
- 类型强制转换。

必须区分：

- Coercion。
- Deref Coercion。
- Subtyping。
- 显式类型转换。

### 闭包、常量和析构

- 闭包类型。
- 捕获语义和环境。
- 闭包所有权。
- Const、Static、Const Fn。
- 常量求值。
- Drop Scope。
- 临时值析构。
- Panic 与 Unwind。

### ABI 与链接

- ABI。
- 外部函数边界。
- 链接相关语言规则。

**编译器内部表示的定位**

AST、HIR、MIR、LLVM IR 等应作为编译器实现辅助知识，不应当作 Rust 语言规范本身。

**对知识地图的影响**

主要补强第 02、03、04、05、07、09 层。

## 3. Rust Standard Library

**官方资料：**

- Standard Library：<https://doc.rust-lang.org/std/>
- Core：<https://doc.rust-lang.org/core/>
- Alloc：<https://doc.rust-lang.org/alloc/>

**资料定位**

标准库文档提供 Rust 标准库 API 的完整参考。

需要区分：

- 原始类型由编译器实现，但其方法可能由标准库提供。
- String 和 Vec 的许多方法实际来自 str 和 slice，通过 Deref Coercion 使用。
- Prelude 包含自动导入的项目，其中包括常见 Trait。
- std、alloc、core 面向不同运行环境。
- 部分接口具有平台限制或不稳定属性。

**识别出的补强内容**

### 标准库模块

需要明确纳入：

- any。
- borrow。
- marker。
- ascii。
- char。
- ffi。
- prelude。
- primitive。
- range。
- mpsc。
- mpmc。

### 通用 Trait

应系统覆盖：

- Borrow / ToOwned。
- AsRef / AsMut。
- From / Into。
- TryFrom / TryInto。
- FromStr。
- Deref / DerefMut。
- Read / Write / Seek。
- Iterator 家族。
- Send / Sync / Unpin。
- Drop。
- Fn 系列。

AsFd 和 AsHandle 等接口具有平台特定性，不能作为通用核心 Trait 处理。

### 字符串与文本

必须区分：

- UTF-8 字节。
- Unicode Scalar Value。
- Rust char。
- 字素簇。
- str 与 String。
- OsStr 与 OsString。
- 字符边界与字节索引。

Rust char 不是用户可见文本中的完整字符单位。

### 运行环境

明确区分：

- core。
- alloc。
- std。

### 稳定性

标准库文档中的 Experimental API 不能误当成 Stable 能力。

需要特别关注 async_iter、f16/f128、simd、offload 等不稳定或实验性条目，具体状态应以核查时的官方文档为准。

**对知识地图的影响**

主要补强第 08 层，并与第 05、06、09 层建立交叉关系。

## 4. 工具链与工程文档

### 4.1 rustup

**官方资料：**

- rustup Book：<https://rust-lang.github.io/rustup/>

**核查内容**

- Stable、Beta、Nightly 和版本日期工具链。
- 默认工具链。
- 目录级工具链覆盖。
- `rust-toolchain.toml`。
- Components。
- Profiles。
- Targets。
- 更新、固定和卸载。

**重要区别**

rustup Profile 是组件安装策略，不是 Cargo Profiles。

**对知识地图的影响**

主要补强第 01 层。

### 4.2 rustc

**官方资料：**

- rustc Book：<https://doc.rust-lang.org/rustc/>

**核查内容**

- 编译器命令行参数。
- Edition。
- Target。
- Crate Type。
- cfg 与 check-cfg。
- extern、-L、-l。
- Codegen Options。
- 优化、Debug Info、LTO、Codegen Units。
- Lint 和诊断。
- 错误代码与 `rustc --explain`。
- 编译产物和链接。
- Nightly `-Z` 选项。

**编译器内部机制**

Rust Compiler Development Guide：<https://rustc-dev-guide.rust-lang.org/>

该资料涉及：

- 编译流程。
- Borrow Checking。
- HIR / MIR。
- LLVM IR。
- Query System。
- Incremental Compilation。

这些属于深入编译器知识，不应要求一般 Rust 学习者全部掌握。

**对知识地图的影响**

主要补强第 01、07 层。

### 4.3 Cargo

**官方资料：**

- Cargo Reference：<https://doc.rust-lang.org/cargo/reference/>

**核查内容**

- Manifest Format。
- Targets。
- Rust Version。
- Workspaces。
- Dependencies。
- Dependency Resolution。
- Overrides。
- Source Replacement。
- Features。
- Profiles。
- Configuration。
- Environment Variables。
- Build Scripts。
- Build Cache。
- Package ID Specs。
- External Tools。
- Registries。
- Registry Authentication。
- SemVer Compatibility。
- Future Incompatibility Reports。
- Build Timings。
- Lints。
- Unstable Features。

**需要补强的知识**

- MSRV。
- Dependency Resolution。
- Source Replacement / Registry。
- Override / Patch。
- Build Cache 与 Build Timings。
- Package ID。
- External Tools。
- Registry Authentication / Credential Provider。
- SemVer Compatibility。
- Future Incompatibility Reports。
- Cargo Lints。
- Unstable Features。

**必须区分**

- Cargo Features 与 Rust `cfg`。
- Cargo Profiles 与 rustup Profiles。
- Build Scripts 与 Proc Macros。
- Cargo Targets 与 Rust Target Triple。

**对知识地图的影响**

主要补强第 01、07、10 层。

### 4.4 rustdoc

**官方资料：**

- rustdoc Book：<https://doc.rust-lang.org/rustdoc/>

**核查内容**

- 文档注释和属性。
- Crate、Module、Item 文档组织。
- Doctest。
- 隐藏代码。
- compile_fail、ignore。
- cfg(doctest)。
- 主题和输出配置。
- Cargo 集成。
- CI。
- 公共 API 文档边界。

文档测试不仅验证示例，也可以用于验证 API 约束。

**对知识地图的影响**

主要补强第 01、10 层。

### 4.5 工程质量

需要明确覆盖：

- 可复现构建。
- Toolchain 固定。
- Cargo.lock。
- 依赖版本与环境管理。
- 多配置验证。
- Features、Targets 和 Rust 版本组合。
- 依赖来源。
- 漏洞与许可证。
- 编译诊断。
- 构建性能。
- 文档质量。
- SemVer、MSRV 和 Features 兼容。

**对知识地图的影响**

主要补强第 10 层。

## 5. Rustonomicon、Unstable Book 与应用领域

### 5.1 Rustonomicon

**官方资料：**

- Rustonomicon：<https://doc.rust-lang.org/nomicon/>

**资料定位**

Rustonomicon 是高级 Unsafe Rust 参考资料，重点在于组合语言和标准库机制，构建安全抽象。

它不是语法参考，也不保证覆盖所有 Unsafe 知识。

**识别出的补强内容**

- Type Punning。
- 初始化状态与析构交互。
- Validity Invariant。
- Panic Safety / Unwind Safety。
- Aliasing。
- Pointer Provenance。
- Soundness。
- Unsafe 安全抽象。
- 编译器优化约束。
- FFI。
- 并发安全。

Miri、Sanitizer 和 Fuzzing 是辅助验证工具，不能替代安全契约推理。

**对知识地图的影响**

主要补强第 05、09、10 层。

### 5.2 Unstable Book

**官方资料：**

- Unstable Book：<https://doc.rust-lang.org/unstable-book/>

**资料定位**

Unstable Book 按 Feature Gate 组织不稳定能力。Nightly 特性通常需要使用 `#![feature(...)]`。

相关内容可能发生变化，应结合 Tracking Issue 判断状态。

**对知识地图的影响**

建议将 Stable、Nightly、Unstable 作为横向状态标记，而不是增加新的顶层知识域。

### 5.3 Embedded Rust

**官方资料：**

- The Embedded Rust Book：<https://docs.rust-embedded.org/book/>

**识别出的知识内容**

- 交叉编译。
- 硬件架构。
- 内存映射。
- 外设。
- 寄存器。
- 中断与异常。
- 调试与烧录。
- 并发。
- no_std。

**对知识地图的影响**

主要补强第 01、05、06、09、11 层。

### 5.4 CLI 应用

**官方资料：**

- Rust Book：<https://doc.rust-lang.org/book/>

Rust Book 使用文本搜索工具项目整合字符串、文件 I/O、错误处理等知识。

**识别出的知识内容**

- 参数处理。
- 输入输出。
- 错误处理。
- 文件系统。
- 环境变量。
- 配置。
- 终端交互。
- 退出状态。
- 测试。
- 发布。

**对知识地图的影响**

主要补强第 08、10、11 层。

## 6. 综合补强优先级

### P0：必须明确纳入知识地图

- Edition 与语言版本差异。
- 名称解析、模块解析和可见性。
- 模式绑定规则。
- 方法解析、自动引用和 Deref Coercion。
- Trait Coherence / Orphan Rule。
- 闭包捕获与所有权。
- 临时值作用域与析构。
- 常量、静态项和 Const Evaluation。
- Prelude 与通用 Trait。
- Unicode / UTF-8 / 平台字符串。
- core / alloc / std 边界。
- Unsafe 类型有效性与内存重解释。
- Panic Safety。
- Cargo 依赖解析、Features、Targets、Workspaces。
- Cargo MSRV、Registry、Build Scripts、Profiles。
- 文档测试与 API 文档。

### P1：必须进入知识地图，但不一定深入核心主线

- ASCII 与字符处理。
- std::any、borrow、marker。
- 标准库 FFI。
- mpsc / mpmc。
- rustc Codegen、LTO 和 linking。
- Cargo Source Replacement / Override。
- Build Cache / Timings。
- Registry Authentication。
- Miri / Sanitizer / Fuzzing。
- 动态库、静态库和 ABI。
- thread-local。
- 平台 API / hardware intrinsics。

### P2：专项或持续更新

- Nightly 特性。
- 编译器内部 Query / Incremental Compilation。
- HIR / THIR / MIR / LLVM IR 深入机制。
- 高级 SIMD。
- GPU Offloading。
- Compiler Intrinsics。
- 复杂 Unsafe 抽象和内存分配器。

## 7. 核查结论

四组资料核查表明，原始知识地图需要特别加强以下方面：

1. Rust 语言规则的完整性。
2. 标准库体系及通用 Trait 的覆盖。
3. 工具链和 Cargo 工程模型。
4. Unsafe 安全推理体系。
5. Nightly、平台差异和实验性能力的边界。
6. 真实应用领域与实践项目的关系。

这些核查结果已经用于补强当前 `knowledge-map.md`。

本记录不代表所有列出的知识都必须进入核心主线，也不代表每个官方文档主题都需要独立教学章节。

最终教学深度和课程归属仍需经过完整性与教学适配审查。
