# 知识模块审查：Unsafe 与异步编程（050–063）

- 批次：2026-12-02_214511
- 基线：2388a40339d5f390c3219a2096821a7770d43d90
- 审查状态：Completed（静态内容审查）
- 运行验证：未执行；不运行 Cargo、Miri、Clippy 或 Tokio 示例。

## 1. 模块结构

050 介绍 Unsafe Rust 的五类能力和安全契约；051 从 Future/Waker 的手工执行器建立异步运行模型；052–060 讲 async/await、异步 I/O、任务、共享状态、消息传递、同步/异步共存和关闭；061–063 延伸到数据帧、select 和 Tokio 运行时。

将 Unsafe 放在异步之前、用手写 TimerFuture 解释 Waker，再引入 Tokio，能够帮助学习者理解运行时抽象的来源。异步模块覆盖面较完整，包括任务生命周期、取消安全和运行时调度。

## 2. 逐章审查要点

- **050 Unsafe Rust：** 对裸指针、unsafe 函数、可变静态变量、unsafe trait 和 union 的五类能力说明总体准确；强调 unsafe 不会关闭借用检查器、而是要求程序员承担额外不变量，教学方向正确。
- **051 Future/Waker 执行器：** TimerFuture 使用共享状态和 Waker 注册/唤醒的基本流程正确；展示了 Future 的惰性和 wake 不等于直接执行 Future。示例仍是简化执行器，不应当作完整生产级 runtime。
- **052–054 async/await：** 解释异步函数返回 Future、await 挂起与恢复、同步阻塞和异步 I/O 区别，整体清晰。
- **055 异步 I/O：** Tokio 文件和网络 API 的使用路径合理，需在工程示例中补充 feature/dependency 配置。
- **056 创建异步任务：** 对 JoinHandle、任务取消、丢弃 handle 后任务继续运行等语义的说明总体准确。
- **057 共享状态：** 区分 std::sync 与 tokio::sync 锁，并强调不要在持有阻塞锁时跨 await，方向正确。
- **058 消息传递：** 第一个多发送者示例保留主线程原始 Sender，却在 Sender 仍存活时遍历 Receiver；通道无法关闭，问题与第 042 章相同，补充到 FR-021。
- **059 同步与异步共存：** spawn_blocking 与阻塞任务边界有价值；“优先使用 Tokio Mutex”的表述需与后文短临界区可用 std Mutex 的说明统一，建议根据是否跨 await、竞争程度选择。
- **060 优雅关闭：** 展示信号处理和 shutdown 通知，但完整示例没有跟踪已 spawn 的连接任务，只通过固定 sleep 等待。固定等待不能保证所有连接任务已完成；章节虽标注为简化示例，仍不应把它描述成完整优雅关闭实现。
- **061 数据帧：** Codec 的 decode/encode 分层合理，体现 TCP 字节流与应用帧边界的区别。
- **062 select：** 正确使用 tokio::select! 并解释分支取消；没有使用不存在的 tokio::try_select!。
- **063 Tokio 概览：** Tokio 多线程 runtime、任务调度、I/O driver 和定时器介绍有整体性。但 Redis 命令任务示例把借用的局部 addr/cmd 传入 tokio::spawn，Future 不满足 'static；返回类型 Box<dyn Error> 也不满足 spawn 要求的 Send。该示例不能按当前签名通过编译，登记为 FR-042。

## 3. 本模块 Findings

- FR-021：mpsc 示例未释放原始 Sender，导致接收循环无法结束（第 042、058 章）。
- FR-042：Tokio spawn 示例 Future 不满足 Send + 'static（第 063 章）。
- FR-043：第 060 章的“优雅关闭”示例没有等待已启动连接任务完成，固定 sleep 不是可靠的任务关闭协议（P2）。

## 4. 模块结论

Unsafe 的安全契约和 Future/Waker 基础教学总体方向正确；异步章节覆盖了大部分实际工程主题。主要问题在于并发示例的生命周期和关闭语义：Sender 释放时机必须与接收循环配合，spawn 必须满足 Send + 'static，优雅关闭必须真实追踪并等待任务，而不能用固定延时替代。

本轮未运行 Miri、Tokio 或任何 Rust 工具链验证，所有代码结论均为静态判断。


## 5. 独立 Rust 测试源码审查

### 5.1 Unsafe Queue 测试源码

文件：src/05-阶段4-高级系统编程/51-unsafe-rust/unsafe_queue_test.rs

- Queue 使用 Box::into_raw 创建节点，并在 pop 中通过 Box::from_raw 重新接管所有权；在 head/tail 始终指向有效队列节点、每个节点只被接管一次的前提下，基本所有权路径成立。
- pop 在取出最后一个节点时同时将 head 和 tail 置空；Drop 通过重复 pop 清空队列，整体结构合理。
- 但原始指针不变量没有在结构体或 unsafe 块附近明确记录，作为 Unsafe 教学示例，缺少可审查的安全契约。
- test_drop 仅创建队列、插入两个元素并在作用域结束时丢弃；没有 DropCounter、计数器或其他可观察断言。即使 Drop 实现未释放节点，该测试仍可能通过，因此不能证明资源已释放。登记为 FR-045。

### 5.2 TimerFuture 独立测试源码

文件：src/05-阶段4-高级系统编程/52-future-waker执行器/timer_future_test.rs

- TimerFuture::poll 在尚未到期时每次调用都会 thread::spawn；没有 started 状态或共享状态来保证只创建一个计时线程。
- 如果执行器在 Future 到期前多次 poll，会创建多个线程并重复唤醒同一任务。
- 每个线程都 sleep 完整 duration，而不是剩余时间；如果首次 poll 发生在 start_time 之后，唤醒时间会晚于目标时刻。
- 唯一测试只验证构造后的 duration，没有轮询 Future、检查 Pending/Ready 或验证 Waker 唤醒行为。
- 这与第 051 章中通过 started 标志和共享状态避免重复创建线程的 TimerFuture 实现不一致。登记为 FR-044。

## 6. 独立源码结论

这两个文件属于课程纳入范围，不能因其位于章节子目录而遗漏。TimerFuture 测试源码包含真实的 Future 实现缺陷；Unsafe Queue 的 Drop 测试则没有验证其声称的资源释放结果。上述代码均未实际运行或经 Miri 检查。
