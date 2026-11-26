# 第 75 章：Future trait 与任务调度

> **本章目标**：理解 Future trait 的定义与核心方法，理解 Poll 枚举与 Waker 机制，掌握手动实现 Future 的步骤，理解异步任务的调度模型，能编写简单的自定义 Future 和执行器。

Future 是 Rust 异步编程的核心抽象。本章深入讲解 Future trait 的工作原理、Waker 唤醒机制，以及如何手动实现 Future 和简单的任务调度。

## 75.1 Future trait 定义

`std::future::Future` 是 Rust 异步编程的核心 trait：

```rust
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

- `Output`：Future 完成后产出的值类型
- `poll()`：尝试推进 Future 的执行，返回 `Poll<Self::Output>`
- `Pin<&mut Self>`：确保 Future 在轮询过程中不会被移动（第 51 章介绍过 Pin）

### Poll 枚举

```rust
pub enum Poll<T> {
    Ready(T),    // 计算完成，返回结果 T
    Pending,     // 计算未完成，稍后再轮询
}
```

- `Poll::Ready(T)`：异步操作完成，执行器可以获取结果
- `Poll::Pending`：异步操作尚未完成，执行器应稍后再次调用 `poll()`

## 75.2 Waker 与唤醒机制

当 `poll()` 返回 `Pending` 时，Future 告诉执行器“我暂时做不了，等我通知你再来”。这个通知机制由 `Waker` 实现。

### Waker 的作用

`Waker` 是一个可以唤醒特定任务的句柄。当 Future 的异步操作完成（如网络数据到达、定时器超时），它会调用 `Waker::wake()`，告诉执行器该任务可以继续轮询了。

### 典型流程

1. 执行器调用 `future.poll()`，返回 `Pending`
2. Future 将当前任务的 `Waker` 注册到某个事件源（如 socket、定时器）
3. 当事件发生（如数据到达），事件源调用 `Waker::wake()`
4. 执行器收到唤醒通知，再次调用 `future.poll()`
5. 此次 `poll()` 返回 `Ready(result)`

## 75.3 Context 与 Waker

`Context` 是 `poll()` 的第二个参数，包含当前任务的 `Waker`：

```rust
use std::task::{Context, Poll};
use std::pin::Pin;

fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
    let waker = cx.waker();
    // 将 waker 克隆并注册到事件源
    // 当事件发生时，调用 waker.wake()
}
```

## 75.4 手动实现 Future 的示例

下面是一个简单的计时器 Future，在指定时间后完成：

```rust,playable
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};
use std::thread;

struct TimerFuture {
    start_time: Instant,
    duration: Duration,
}

impl TimerFuture {
    fn new(duration: Duration) -> Self {
        TimerFuture {
            start_time: Instant::now(),
            duration,
        }
    }
}

impl Future for TimerFuture {
    type Output = ();
    
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // 检查时间是否到达
        if Instant::now() >= self.start_time + self.duration {
            Poll::Ready(())
        } else {
            // 注册 waker，稍后唤醒
            let waker = cx.waker().clone();
            let duration = self.duration;
            thread::spawn(move || {
                thread::sleep(duration);
                waker.wake();
            });
            Poll::Pending
        }
    }
}
```

> 这个示例简化了实际实现，真实的计时器 Future 需要记录 `start_time` 并正确处理 waker 的注册与取消。

## 75.5 异步任务调度模型

异步运行时（如 Tokio）的调度模型包括：

1. **任务（Task）**：一个 `Future` 的实例，被执行器驱动
2. **执行器（Executor）**：维护一个任务队列，反复调用任务的 `poll()` 直到完成
3. **唤醒队列**：当 `Waker::wake()` 被调用，任务被重新加入执行器的就绪队列

```
任务提交 → 执行器队列 → poll() → Pending（注册 waker） → 等待事件 → wake() → 重新入队 → poll() → Ready
```

### 单线程 vs 多线程执行器

- **单线程执行器**：所有任务在同一个线程上轮询，适合 I/O 密集型任务，无锁竞争
- **多线程执行器（work-stealing）**：多个工作线程共享任务队列，可利用多核 CPU，适合 CPU 和 I/O 混合负载

## 75.5 Future 是惰性的

`Future` 创建后不会自动执行，必须被执行器驱动：

```rust,playable
let future = async {
    println!("这行不会立即打印");
    42
};

// 此时上面的代码还没有执行
// 需要执行器驱动：
// tokio::spawn(future); 或 future.await
```

## 75.6 练习

### 练习 1：手动实现 Future

编写一个简单的 Future，返回固定值 `"hello"`，在 `poll()` 中直接返回 `Poll::Ready("hello")`。

### 练习 2：带延迟的 Future

编写一个 Future，在 `poll()` 时如果未到设定时间返回 `Pending`，否则返回 `Ready`。使用 `std::thread::sleep` 和 `Waker` 实现简单的延迟。

### 练习 3：理解 Poll 状态

编写一个 Future，第一次 `poll()` 返回 `Pending`，第二次返回 `Ready`。验证执行器需要调用两次 `poll()` 才能完成。

### 练习 4：Waker 追踪

在 Future 的 `poll()` 中打印调用次数，使用 `tokio::spawn` 驱动，观察 Future 被轮询多少次。

## 小结

- `Future` trait 定义 `poll()` 方法，返回 `Poll::Ready(T)` 或 `Poll::Pending`
- `Waker` 用于在异步操作完成时通知执行器重新轮询
- `Context` 提供当前任务的 `Waker`
- Future 是惰性的，需要执行器反复调用 `poll()` 直到完成
- 执行器维护任务队列，`wake()` 后任务重新入队等待轮询

## 参考

- [The Rust Asynchronous Programming Book - Future](https://rust-lang.github.io/async-book/)
- [Rust 标准库文档 - Future](https://doc.rust-lang.org/std/future/trait.Future.html)
- [Rust 标准库文档 - Waker](https://doc.rust-lang.org/std/task/struct.Waker.html)
- [Rust 标准库文档 - Poll](https://doc.rust-lang.org/std/task/enum.Poll.html)
