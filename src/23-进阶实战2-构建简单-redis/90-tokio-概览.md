# 第 90 章 章：Tokio 概览

&gt; **本章目标**：理解 Tokio 异步运行时的基本概念，掌握 `#[tokio::main]` 宏的使用，理解 Tokio 的核心组件（运行时、定时器、I/O 驱动），能编写基于 Tokio 的异步程序。

Tokio 是 Rust 生态中最流行的异步运行时，用于构建高性能的异步网络应用。它提供了异步 I/O、定时器、同步原语、通道等基础设施，是构建异步 Web 服务器、Redis 客户端等程序的基础。

## 90.1 什么是 Tokio

Tokio 是一个用于编写异步、非阻塞程序的 Rust 库。它提供了：

1. **异步运行时**：调度异步任务，管理事件循环
2. **异步 I/O**：异步 TCP/UDP、文件 I/O
3. **定时器**：延迟任务、间隔任务
4. **同步原语**：异步 Mutex、RwLock、通道等
5. **工具库**：异步网络、异步进程等

Tokio 的设计遵循 Rust 的所有权和类型系统，确保异步程序在编译期消除数据竞争。

## 90.2 `#[tokio::main]` 宏

Tokio 提供 `#[tokio::main]` 宏来标记异步 `main` 函数。这个宏会将 `async fn main` 转换为普通的 `fn main`，内部创建 Tokio 运行时并驱动异步 main 函数。

```rust,playable
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    println!("开始...");
    sleep(Duration::from_millis(100)).await;
    println!("100 毫秒后结束");
}
```

### 运行时类型

`#[tokio::main]` 默认使用**多线程运行时**，可通过 `flavor` 参数指定：

```rust
#[tokio::main(flavor = "current_thread")] // 单线程运行时
async fn main() {}

#[tokio::main(flavor = "multi_thread")]   // 多线程运行时（默认）
async fn main() {}
```

## 90.3 Tokio 的核心组件

### 运行时（Runtime）

运行时负责调度异步任务，驱动 `Future` 的 `poll()` 直到完成。多线程运行时使用工作窃取（work-stealing）调度算法，任务在多个工作线程间均衡分配。

### 定时器

Tokio 提供 `tokio::time::sleep` 和 `tokio::time::interval` 用于延迟和周期性任务：

```rust,playable
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    sleep(Duration::from_secs(1)).await;
    println!("1 秒后执行");
}
```

### I/O 驱动

Tokio 的 I/O 驱动基于 `mio` crate，使用操作系统的多路复用机制（Linux 上的 epoll、macOS 上的 kqueue、Windows 上的 IOCP），高效处理大量并发连接。

## 90.4 异步任务：`tokio::spawn`

`tokio::spawn` 在 Tokio 运行时上创建一个独立的异步任务，返回 `JoinHandle<T>`：

```rust,playable
use tokio::task::JoinHandle;

#[tokio::main]
async fn main() {
    let handle: JoinHandle<i32> = tokio::spawn(async {
        1 + 2
    });

    let result = handle.await.unwrap();
    println!("任务结果：{}", result); // 3
}
```

### spawn 的特点

- 任务在后台独立运行
- 返回 `JoinHandle`，可用于等待结果
- 任务可以在后台继续运行，即使调用者不 `.await` JoinHandle
- 如果 JoinHandle 被丢弃，任务会被取消

## 90.5 Tokio 与标准库异步的关系

Rust 标准库只提供异步编程的核心 trait（`Future`、`Poll`、`Waker`），不提供执行器和异步 I/O。Tokio 填补了这个空白，提供了完整的异步运行时和生态。

## 90.6 练习

### 练习 1：基本 Tokio 程序

编写一个使用 `#[tokio::main]` 的程序，在 `main` 中使用 `tokio::time::sleep` 休眠 500 毫秒，然后打印一条消息。

### 练习 2：tokio::spawn 多任务

启动 3 个异步任务，每个任务休眠不同的时间并打印自己的编号，使用 `JoinHandle` 等待所有任务完成。

### 练习 3：单线程 vs 多线程运行时

将 `#[tokio::main]` 改为 `#[tokio::main(flavor = "current_thread")]`，观察程序行为是否有变化。

### 练习 4：异步任务取消

丢弃 `JoinHandle` 而不 `.await`，观察后台任务是否被取消。

## 小结

- Tokio 是 Rust 最流行的异步运行时
- `#[tokio::main]` 标记异步 main 函数，自动创建运行时
- `tokio::spawn` 创建独立异步任务，返回 `JoinHandle`
- Tokio 提供异步 I/O、定时器、同步原语等基础设施
- 默认使用多线程运行时，可切换为单线程

## 参考

- [Tokio 官方文档](https://docs.rs/tokio)
- [Tokio 教程](https://tokio.rs/tokio/tutorial)
- [The Rust Asynchronous Programming Book](https://rust-lang.github.io/async-book/)
