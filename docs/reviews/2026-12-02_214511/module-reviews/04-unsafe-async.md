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
