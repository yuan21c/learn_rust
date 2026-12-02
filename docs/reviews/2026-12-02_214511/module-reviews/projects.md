# 项目体系审查：独立 Cargo 工程与项目说明

- 批次：2026-12-02_214511
- 基线：2388a40339d5f390c3219a2096821a7770d43d90
- 审查对象：src/projects/ 下 15 个 Cargo 工程及 7 份项目说明，共 37 个文件
- 审查状态：Completed（静态内容审查）
- 运行验证：未执行 Cargo、测试、Miri、Clippy 或项目运行。

## 1. 项目目录盘点

| 项目 | 源码状态 | 说明 |
|---|---|---|
| cli-args-parser | 有实际代码，但存在编译问题和说明偏差 | 使用 Clap/Serde/JSON 持久化，README 却称手写参数解析且不使用依赖 |
| config-parser | 占位代码 | lib.rs 仍为 Cargo 新建库的 add 示例 |
| data-pipeline | 占位代码 | lib.rs 仍为 Cargo 新建库的 add 示例 |
| ffi-redis-simplified | 占位代码 | main.rs 只有 Hello World，没有 C 源码、build.rs 或 Redis FFI |
| future-waker-executor | 部分实现 | TimerFuture 未被 poll，没有 executor；poll 每次创建线程 |
| linked-list v1–v6 | 占位代码 | 六个 main.rs 均为 Hello World，未实现链表版本 |
| multi-threaded-file-processor | 占位代码 | main.rs 只有 Hello World |
| pin-selfref | 有实际代码 | 使用 Box::pin、PhantomPinned 和受控的自引用初始化，结构方向正确 |
| production-web-server | 占位代码 | main.rs 只有 Hello World |
| unsafe-queue | 有实际代码 | 单链表原始指针队列，包含基本所有权和 Drop 清理逻辑，但无测试套件 |

15 个 Cargo 工程中，11 个是占位实现，2 个有实际实现，2 个部分实现或存在明显缺陷。项目说明中描述的工程规模、功能和测试体系与当前目录内容存在显著差距。

## 2. 项目逐项审查

### 2.1 CLI 参数解析器

说明文件称该项目应手写参数解析、不使用 clap/serde、不做持久化，目标是阶段 0 的参数处理练习。

实际 Cargo.toml 引入 clap、serde 和 anyhow；main.rs 使用 Clap derive、Serde 数据结构和 todos.json 文件持久化，功能已经变成一个 Todo 应用。它没有遵循项目说明中的技术边界和教学目标。

静态代码还发现：
- main.rs 调用 serde_json::from_str/to_string_pretty，但 Cargo.toml 未声明 serde_json 依赖，根 workspace 也未提供该依赖。
- 添加 Todo 时，description 被移动到 Todo 结构体后又用于 println!，形成 use-after-move 编译错误。

登记 FR-062。

### 2.2 Config Parser

README 描述了完整的配置解析器、错误处理、测试和使用示例；实际 src/lib.rs 只有 Cargo 模板生成的 add(left, right) 函数及默认 it_works 测试，没有任何配置解析实现。

### 2.3 Data Pipeline

README 描述泛型数据管道、阶段组合、错误传播和测试；实际 src/lib.rs 同样只有默认 add 函数和 it_works 测试，没有 pipeline 实现。

### 2.4 FFI Redis Simplified

工程只有 Cargo.toml 和 Hello World main.rs，没有 C/C++ 源码、extern 声明、build.rs、绑定代码或 Redis 协议交互。与 FFI/Redis 项目名称及专精项目组说明不符。

### 2.5 Future Waker Executor

main.rs 只定义 TimerFuture 并创建一个实例，没有实际 poll，也没有执行器、任务队列或 Waker 调度循环。TimerFuture::poll 每次 Pending 都创建新线程并 sleep 完整 duration，重复 poll 会不断创建线程。与阶段 4 的独立 timer_future_test.rs 存在相同缺陷，补充到 FR-044。

### 2.6 Linked List 六个版本

linked-list.md 描述六个逐步演进的实现、测试、Miri 和性能比较；但 v1–v6 的六个 main.rs 均只有 Hello World，没有任何链表代码。项目说明中的功能、版本演进和验收内容均未在工程中实现。

### 2.7 Multi-threaded File Processor

README 描述工作线程池、文件遍历、并发处理、错误收集和测试；实际 main.rs 只有 Hello World，没有文件处理或并发实现。

### 2.8 Pin Self-reference

项目通过先 Box::pin，再在固定地址上初始化自引用指针，并用 PhantomPinned 阻止自动 Unpin。其核心构造方向合理。由于本轮不运行 Miri，不能将其标记为 Unsafe 运行验证通过；项目还缺少测试和外部 API 文档。

### 2.9 Production Web Server

README 描述完整 HTTP 服务器、线程池、路由、配置、日志、优雅关闭和测试；实际 main.rs 只有 Hello World。项目目标与实际代码完全不匹配。

### 2.10 Unsafe Queue

实现了基于裸指针的简单单链表队列，push/pop/Drop 的基本所有权路径可读，源码中有安全不变量说明。当前仅处理 i32，且没有测试目录或可观察的资源释放测试；不应把它当成已经经过 Miri 验证的生产级容器。

## 3. 工程组织和课程承接

### 3.1 项目实现与项目说明分离

当前多份项目说明描述了完整项目，但源码目录仍停留在 Cargo 初始化模板。说明文档不能替代真实项目实现，且读者无法按说明完成构建、测试和验收。

### 3.2 Cargo Workspace 路径

独立项目位于 src/projects/，但根 Cargo.toml 的 workspace members 指向根目录 projects/ 和 examples/ 下的旧路径。多个项目 Cargo.toml 使用 workspace.package 或 workspace.dependencies 继承配置，因此路径不匹配会直接影响这些工程的 Cargo workspace 归属。该问题纳入 FR-002。

### 3.3 项目说明路径

linked-list.md、production-web-server.md 等项目说明仍引用旧目录 projects/28-链表实现、projects/29-生产级-web-server 等路径，与实际 src/projects/ 目录不一致。纳入 FR-006。

### 3.4 课程阶段与项目复杂度

CLI 项目被放在阶段 0，但实际使用 Clap、Serde、JSON 持久化和 anyhow，超出该阶段的手写参数解析目标。项目需求没有严格遵循“先教授知识，再通过项目应用”的原则。

Config Parser 和 Data Pipeline 的先修知识说明较完整，但实际工程没有相应实现，无法检验课程是否支撑项目目标。

## 4. 本模块 Findings

- FR-061：多份项目说明对应的 Cargo 工程仍是占位实现（P1）。
- FR-062：CLI 项目实际实现与 README 不一致，且存在缺失依赖和 use-after-move 编译错误（P1）。
- FR-044：FutureWakerExecutor 没有执行器，TimerFuture 未被 poll 且每次 poll 都创建线程。
- FR-002：根 Cargo workspace 路径不匹配实际 src/projects/ 目录。
- FR-006：项目说明保留旧工程路径和章节引用。

## 5. 项目体系结论

项目体系目前是教程中最明显的“文档承诺与工程实现脱节”区域。多个项目说明已经达到较完整的设计文档水平，但对应工程尚未实现。课程不应把这些项目标记为可直接完成或已具备参考实现。

项目目录中真正具有教学代码的主要是 pin-selfref 和 unsafe-queue；CLI 项目有较多代码但与目标不符并存在编译错误；FutureWakerExecutor 只有局部 Future 示例；其余多个项目是模板占位。

后续修订前应先确定每个项目的目标状态：完整实现、分阶段 starter、参考架构，或仅作为项目规格文档。不能让 README 的完成度替代源码完成度。
