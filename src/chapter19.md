# 第二十章：异步编程基础

异步编程让程序在等待 I/O 操作（如网络请求、文件读取）时，可以暂停当前任务并去执行其他任务，而不会阻塞整个线程。这在构建高并发服务器时非常有用。

本章介绍异步编程的基础概念：`async`/`.await`、`Future` trait、`Pin` 与 `Unpin`、`Stream` 流处理、同时运行多个 Future，以及常见疑难问题。

## 20.1 异步编程简介：为何需要异步

在同步编程中，当程序执行一个耗时操作（如读取文件、请求网络）时，线程会被阻塞，直到操作完成。如果线程数有限，阻塞会导致吞吐量下降。

异步编程允许线程在等待 I/O 时去处理其他任务，操作完成后再恢复。Rust 的异步模型基于 **`Future`** 和 **`async`/`.await`** 语法。

## 20.2 async/await 入门

`async` 关键字用于定义异步函数或异步块，`.await` 用于等待异步操作完成。

```rust,playable
async fn say_hello() {
    println!("你好，异步世界！");
}
```

注意：`async fn` 定义的函数不会立即执行，而是返回一个 `Future`。只有当这个 `Future` 被驱动（通过 `.await` 或执行器）时，函数体才会执行。

```rust,playable
#[tokio::main]
async fn main() {
    say_hello().await; // 等待 say_hello 完成
}
```

`#[tokio::main]` 是 Tokio 提供的宏，用于标记程序的异步入口点。它会设置 Tokio 运行时并驱动 `main` 函数返回的 `Future`。

## 20.3 Future trait 与任务调度

`Future` 是异步编程的核心抽象，表示一个尚未完成的操作：

```rust
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

- `Output`：Future 完成时产生的值的类型
- `poll`：尝试推进 Future 的执行。如果完成，返回 `Poll::Ready(output)`；如果还未完成，返回 `Poll::Pending`，并登记一个 `Waker` 以便在准备好时被唤醒

你可以手动实现 `Future`，但通常使用 `async`/`await` 语法，让编译器自动生成状态机。

```rust,playable
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

struct MyFuture {
    completed: bool,
}

impl Future for MyFuture {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.completed {
            Poll::Ready(())
        } else {
            self.completed = true;
            Poll::Pending
        }
    }
}
```

## 20.4 Pin 与 Unpin：定海神针

`Pin` 保证数据在内存中不会被移动。异步 `Future` 的状态机可能包含自引用（指向自身的引用），如果在 `await` 之间移动了内存，这些引用就会失效。`Pin` 防止这种情况。

```rust,playable
use std::pin::Pin;

async fn pin_example() {
    let x = 42;
    let pinned = Box::pin(x);
    println!("pinned value = {}", pinned);
}
```

大多数类型实现了 `Unpin` trait，表示可以安全移动。未实现 `Unpin` 的类型需要通过 `Pin` 固定。

## 20.5 async/await 与 Stream 流处理

`Stream` 是异步版本的 `Iterator`，它产生一系列异步可用的值。

```rust,playable
use tokio_stream::{StreamExt, wrappers::IntervalStream};
use tokio::time::{interval, Duration};

async fn stream_example() {
    let mut interval = interval(Duration::from_millis(100));
    let mut stream = IntervalStream::new(interval);

    for _ in 0..3 {
        if let Some(_) = stream.next().await {
            println!("流项目已收到");
        }
    }
}
```

`StreamExt` 提供了类似 `Iterator` 的方法，如 `next()`、`map()`、`filter()`、`collect()` 等。

## 20.6 同时运行多个 Future

使用 `tokio::join!` 可以同时运行多个 Future 并等待它们全部完成：

```rust,playable
use tokio::time::{sleep, Duration};

async fn run_multiple() {
    let f1 = async { sleep(Duration::from_millis(100)).await; 1 };
    let f2 = async { sleep(Duration::from_millis(50)).await; 2 };

    let (r1, r2) = tokio::join!(f1, f2);
    println!("结果：{} {}", r1, r2);
}
```

`join!` 会同时轮询所有 Future，直到全部完成。如果只需要第一个完成的结果，可以使用 `select!`（见第二十一章）。

## 20.7 常见疑难问题与解决办法

### 问题 1：在异步代码中使用同步阻塞

不要在 `async` 函数中调用阻塞操作（如 `std::thread::sleep`、同步文件 I/O），这会阻塞整个线程，导致其他异步任务无法执行。

**错误示例：**
```rust
async fn bad() {
    std::thread::sleep(Duration::from_secs(1)); // 阻塞线程！
}
```

**正确做法：**
```rust
async fn good() {
    tokio::time::sleep(Duration::from_secs(1)).await; // 异步睡眠，不阻塞线程
}
```

### 问题 2：Future 不会自动驱动

定义 `async fn` 后不调用 `.await`，或者没有执行器驱动，Future 不会执行：

```rust
async fn say_hello() {
    println!("你好");
}

fn main() {
    let future = say_hello(); // 只创建 Future，不执行
    // 需要 future.await 或执行器驱动
}
```

### 问题 3：跨 `.await` 持有锁

不要在 `.await` 点持有 `std::sync::Mutex` 锁，因为这会阻塞其他异步任务。应使用 `tokio::sync::Mutex` 等异步感知的锁。

## 20.8 练习题

### 练习 1：编写异步函数

编写一个异步函数 `async_fetch_data(id: u32) -> String`，模拟从网络获取数据：
- 打印“开始获取数据 ID: {id}”
- 使用 `tokio::time::sleep(Duration::from_millis(500)).await` 模拟网络延迟
- 返回格式为“数据 {id} 已获取”的字符串

在 `main` 中调用此函数并打印结果。

### 练习 2：并行获取多个数据

使用 `tokio::join!` 同时调用三次 `async_fetch_data`（ID 分别为 1、2、3），打印所有结果。

### 练习 3：Stream 计数器

编写一个异步函数，使用 `tokio_stream` 创建一个每 100ms 产生一个数字的流，收集前 5 个数字并打印它们的和。

**提示**：使用 `tokio::time::interval` 和 `IntervalStream`。

### 练习 4：阻塞 vs 异步睡眠

编写两个程序：
1. 在 `async` 函数中使用 `std::thread::sleep(Duration::from_secs(1))` 并观察程序行为
2. 将其替换为 `tokio::time::sleep(Duration::from_secs(1)).await` 并再次观察

说明两者的区别。
