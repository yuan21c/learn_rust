# 第 052 章：async/await 入门
## 本章定位

本章面向异步应用的初学者，介绍如何编写 async 函数和 async 块、如何使用 `.await`，以及如何让 Tokio 运行时驱动 Future。Future 的轮询与唤醒机制见[第 051 章](051-FutureWaker执行器.md)，异步模型的动机和适用边界见[第 053 章](053-异步编程简介为何需要异步.md)。


## 学习目标

- 理解同步阻塞与异步等待的区别。
- 知道 async fn 和 async 块会产生 Future，而不是创建线程。
- 理解 await 如何挂起当前异步任务并在就绪后继续。
- 使用 Tokio 运行时驱动简单异步程序。

## 1. 同步阻塞与异步等待

同步阻塞 I/O 在等待期间占用当前线程。异步 I/O 则把“等待操作完成”表示为 Future：当资源尚未就绪时，当前任务返回 Pending，运行时可以调度其他就绪任务。

异步不等于并行。多个 Future 可以并发推进，但若它们运行在单线程执行器上，同一时刻仍只有一个任务在该线程执行。CPU 密集型工作不会因为写成 async 就自动获得并行计算能力。

## 2. Future 是什么

`Future<Output = T>` 表示一个未来可能产生 T 的计算。核心接口使用标准库的 Poll：

```rust
use std::{
    future::Future,
    pin::Pin,
    task::{Context, Poll},
};

fn poll_future<F: Future>(
    future: Pin<&mut F>,
    cx: &mut Context<'_>,
) -> Poll<F::Output> {
    future.poll(cx)
}
```

- Ready(value)：Future 已完成。
- Pending：暂时不能完成；Future 应安排合适的 Waker 通知后续进展。
- 创建 Future 本身通常不会执行完整计算；它需要被执行器轮询。

## 3. async fn 与 async 块

```rust
async fn fetch_label() -> String {
    String::from("ready")
}

fn main() {
    let future = fetch_label(); // 得到 Future，函数体尚未被执行器驱动
    // 需要在 async 上下文中 await，或交给运行时执行。
}
```

async 块也是表达式：

```rust
let future = async {
    let value = fetch_label().await;
    value.len()
};
```

调用 async 函数或创建 async 块会构造一个实现 Future 的值。它们不是新建操作系统线程。

## 4. await 如何工作

`some_future.await` 会在当前 async 状态机中等待该 Future：
- 若被等待的 Future 尚未完成，当前任务可以返回 Pending，让执行器调度其他任务。
- 当被等待的 Future 通过 Waker 通知可继续推进时，执行器会再次轮询当前任务。
- await 不保证切换到另一个线程；它也不会阻塞整个运行时线程，前提是底层 Future 遵守非阻塞协作约定。

## 5. 使用 Tokio 驱动 Future

Rust 标准库定义 Future，但不提供通用异步运行时。Tokio 提供执行器、定时器和异步 I/O 等设施。

下面示例需要项目启用 Tokio 的 `macros`、`rt-multi-thread` 和 `time` features：

```rust
use std::time::Duration;

async fn fetch_data() -> String {
    tokio::time::sleep(Duration::from_millis(100)).await;
    String::from("data")
}

#[tokio::main]
async fn main() {
    let data = fetch_data().await;
    println!("{data}");
}
```

`#[tokio::main]` 宏会建立运行时并在其中驱动 main 返回的 Future。它不是 Rust 语言内建的 async main 语法。

## 6. 何时使用异步

| 场景 | 常见选择 |
|---|---|
| 大量网络连接、异步数据库和 I/O 等待 | 异步运行时 |
| CPU 密集型计算 | 专用线程池或并行计算 |
| 简单脚本、少量阻塞操作 | 同步代码通常更简单 |
| 混合 I/O 与 CPU 任务 | 异步负责 I/O，CPU 工作交给阻塞线程池或专用池 |

## 7. 练习

1. 创建一个 async 块但不执行它，观察其中代码不会立即运行；再把它交给 Tokio 驱动。
2. 用 Tokio sleep 模拟 I/O 等待，说明 await 时当前任务和运行时线程的区别。
3. 启动两个异步任务，比较并发等待与顺序等待的总耗时。
4. 说明为什么 CPU 密集型循环放进 async fn 并不会自动并行。

## 小结

async fn 和 async 块构造 Future；Future 由执行器驱动。await 等待 Future 完成时可以挂起当前任务，但不等于阻塞线程或创建新线程。Tokio 等运行时提供执行器、I/O 和定时器等设施。
