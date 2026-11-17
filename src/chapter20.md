# 第二十一章：异步运行时与实践

本章深入讲解 Tokio 异步运行时的使用，包括异步任务、异步通道、异步 I/O、`select!` 多路复用、异步与同步代码共存，以及优雅关闭。这些是构建生产级异步 Rust 程序的核心技能。

## 21.1 Tokio 运行时概览

Tokio 是 Rust 生态中最流行的异步运行时。它提供了：

- 多线程工作窃取调度器
- 异步 I/O（TCP、UDP、Unix domain socket）
- 异步同步原语（Mutex、通道等）
- 定时器和延迟任务

### 启动运行时

最常用的方式是使用 `#[tokio::main]` 宏：

```rust,playable
#[tokio::main]
async fn main() {
    println!("Hello from Tokio!");
}
```

这个宏会自动设置多线程运行时并驱动 `main` 函数返回的 `Future`。

也可以手动创建运行时：

```rust
use tokio::runtime::Runtime;

fn main() {
    let rt = Runtime::new().unwrap();
    rt.block_on(async {
        println!("Hello from manual runtime!");
    });
}
```

### 运行时配置

在 `Cargo.toml` 中启用需要的特性：

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

常用特性包括：`rt`（基础运行时）、`rt-multi-thread`（多线程运行时）、`macros`（`#[tokio::main]` 宏）、`time`（定时器）、`sync`（异步同步原语）、`net`（网络 I/O）、`fs`（文件系统 I/O）、`process`（子进程）。

## 21.2 创建异步任务与 JoinHandle

使用 `tokio::spawn` 创建异步任务，它会在运行时的线程上异步执行，并返回一个 `JoinHandle` 用于等待任务完成并获取结果。

```rust,playable
use tokio::time::{sleep, Duration};

async fn task_example() {
    let handle = tokio::spawn(async {
        sleep(Duration::from_millis(100)).await;
        42
    });

    let result = handle.await.unwrap();
    println!("任务结果：{}", result);
}
```

### 关键点

- `tokio::spawn` 返回 `JoinHandle<T>`，其中 `T` 是异步块的返回类型
- `handle.await` 等待任务完成，如果任务 panic，`await` 会返回 `Err`
- 被 `spawn` 的异步块必须是 `Send`（可以跨线程发送）

## 21.3 异步通道 mpsc 与 broadcast

异步通道用于在异步任务之间传递数据。

### mpsc 通道（多生产者单消费者）

```rust,playable
use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};

async fn channel_example() {
    let (tx, mut rx) = mpsc::channel::<i32>(32);

    tokio::spawn(async move {
        for i in 0..5 {
            tx.send(i).await.unwrap();
            sleep(Duration::from_millis(50)).await;
        }
    });

    while let Some(val) = rx.recv().await {
        println!("收到：{}", val);
    }
}
```

- `mpsc::channel::<T>(capacity)` 创建带缓冲的通道
- `tx.send(val).await` 异步发送，如果缓冲区满则等待
- `rx.recv().await` 异步接收，如果没有消息则等待

### broadcast 通道（多生产者多消费者）

broadcast 通道允许多个消费者接收相同的消息：

```rust
use tokio::sync::broadcast;

let (tx, rx1) = broadcast::channel::<i32>(16);
let rx2 = tx.resubscribe(); // 第二个消费者

// 发送消息，所有订阅者都能收到
tx.send(42).unwrap();
```

## 21.4 异步 I/O

Tokio 提供异步网络和文件系统 I/O，不会阻塞线程。

### TCP 监听与接受连接

```rust,playable
use tokio::net::TcpListener;

async fn tcp_example() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("监听地址：{}", listener.local_addr()?);

    loop {
        let (socket, addr) = listener.accept().await?;
        println!("接受来自 {} 的连接", addr);

        // 为每个连接生成一个异步任务
        tokio::spawn(async move {
            handle_connection(socket).await;
        });
    }
}

async fn handle_connection(socket: tokio::net::TcpStream) {
    // 处理连接...
}
```

### 异步文件读取

```rust
use tokio::fs;

async fn read_file_example() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("hello.txt").await?;
    println!("文件内容：{}", contents);
    Ok(())
}
```

## 21.5 select! 与多路复用

`tokio::select!` 宏用于同时等待多个异步操作，只要有任何一个完成，就执行对应的分支，其余分支被取消。

```rust,playable
use tokio::time::{sleep, Duration};

async fn select_example() {
    let f1 = async { sleep(Duration::from_millis(100)).await; "第一个完成" };
    let f2 = async { sleep(Duration::from_millis(200)).await; "第二个完成" };

    tokio::select! {
        result = f1 => println!("select 结果：{}", result),
        result = f2 => println!("select 结果：{}", result),
    }
}
```

### 常见模式

- **超时控制**：将 `sleep` 作为一个分支，如果业务逻辑在指定时间内未完成，则触发超时
- **多个通道监听**：同时监听多个通道，有消息到达即处理
- **优雅关闭**：监听关闭信号和正常工作，收到关闭信号时退出循环

```rust
tokio::select! {
    result = do_work() => println!("工作完成：{:?}", result),
    _ = shutdown_signal() => println!("收到关闭信号"),
}
```

## 21.6 异步与同步共存

有时候需要在异步上下文中调用同步阻塞代码（如同步文件 I/O、密集计算）。直接调用会阻塞整个线程，导致其他异步任务无法执行。应使用 `tokio::task::spawn_blocking` 将阻塞代码放到专门的线程池中执行。

```rust,playable
use tokio::time::{sleep, Duration};

async fn sync_async_example() {
    let result = tokio::task::spawn_blocking(|| {
        // 模拟同步阻塞操作
        std::thread::sleep(Duration::from_millis(100));
        "阻塞任务完成"
    }).await.unwrap();

    println!("{}", result);
}
```

### 关键点

- `spawn_blocking` 将闭包提交到 Tokio 的阻塞线程池
- 返回的 `JoinHandle` 可以 `.await` 获取结果
- 不要在异步任务中直接调用同步阻塞代码

## 21.7 优雅关闭

优雅关闭是指程序在接收到终止信号（如 Ctrl+C）时，先完成正在处理的任务、释放资源，再退出，而不是立即强制杀死进程。

```rust,playable
use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};

async fn graceful_shutdown_example() {
    let (shutdown_tx, mut shutdown_rx) = mpsc::channel::<()>(1);

    let handle = tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = shutdown_rx.recv() => {
                    println!("收到关闭信号，正在清理...");
                    break;
                }
                _ = sleep(Duration::from_millis(200)) => {
                    println!("工作中...");
                }
            }
        }
        println!("已优雅关闭");
    });

    sleep(Duration::from_millis(600)).await;
    shutdown_tx.send(()).await.unwrap();
    handle.await.unwrap();
}
```

### 处理 Ctrl+C

Tokio 提供 `tokio::signal::ctrl_c()` 来监听 Ctrl+C 信号：

```rust
use tokio::signal;

async fn shutdown_signal() {
    signal::ctrl_c().await.expect("failed to listen for ctrl_c");
    println!("收到 Ctrl+C");
}

#[tokio::main]
async fn main() {
    tokio::select! {
        _ = run_server() => {},
        _ = shutdown_signal() => {
            println!("开始优雅关闭...");
            // 执行清理逻辑
        }
    }
}
```

## 21.8 练习题

### 练习 1：异步任务与 JoinHandle

编写一个程序，使用 `tokio::spawn` 启动 3 个异步任务，每个任务睡眠不同的时间后返回一个数字。使用 `JoinHandle` 等待所有任务完成并打印所有结果。

### 练习 2：异步通道生产者消费者

使用 `mpsc` 通道实现一个生产者和两个消费者。生产者发送数字 1 到 10，两个消费者分别接收并打印收到的数字。

**提示**：可以使用 `broadcast` 通道让两个消费者都收到所有数字，或者让生产者轮流发送到两个不同的 `mpsc` 通道。

### 练习 3：select! 超时控制

编写一个异步函数，尝试在 500ms 内完成一个模拟的网络请求（使用 `sleep` 模拟延迟）。如果超时，打印“请求超时”；如果完成，打印结果。

**提示**：使用 `tokio::select!`，一个分支是业务逻辑，另一个分支是 `sleep(Duration::from_millis(500))`。

### 练习 4：优雅关闭

编写一个长期运行的异步循环，每 200ms 打印一次“工作中...”。使用 `tokio::signal::ctrl_c()` 监听 Ctrl+C，收到信号后打印“正在关闭...”并退出循环。

**提示**：使用 `tokio::select!` 同时监听工作循环和关闭信号。
