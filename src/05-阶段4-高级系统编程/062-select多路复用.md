# 第 062 章：select多路复用

> **本章目标**：掌握 `tokio::select!` 宏的使用，理解等待多个 Future 中最先完成一个的机制，掌握 `select!` 中的分支模式、超时处理、取消处理，能编写使用 `select!` 实现并发竞态和超时控制的程序。

`tokio::select!` 宏用于等待多个异步操作中**最先完成**的一个，处理其结果，其余操作被取消。它是实现超时控制、竞态处理和事件驱动编程的重要工具。

## 98.1 select! 基本语法

```rust,playable
use tokio::select;

async fn task_a() -> i32 {
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    1
}

async fn task_b() -> i32 {
    tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
    2
}

#[tokio::main]
async fn main() {
    select! {
        result = task_a() => println!("task_a 先完成：{}", result),
        result = task_b() => println!("task_b 先完成：{}", result),
    }
}
```

### 语法结构

```rust
select! {
    pattern = async_expr => handler,
    pattern = async_expr => handler,
    ...
}
```

每个分支包含：
- `pattern`：匹配异步表达式的返回值
- `async_expr`：一个异步表达式（返回 `Future`）
- `handler`：当该分支的 Future 最先完成时执行的代码

## 98.2 select! 的典型场景

### 1. 超时处理

将某个异步操作与 `tokio::time::sleep` 配合使用，实现超时控制：

```rust,playable
use tokio::select;
use tokio::time::{sleep, Duration};

async fn slow_operation() -> String {
    sleep(Duration::from_secs(5)).await;
    "完成".to_string()
}

#[tokio::main]
async fn main() {
    select! {
        result = slow_operation() => println!("{}", result),
        _ = sleep(Duration::from_millis(100)) => println!("超时！"),
    }
}
```

如果 `slow_operation()` 在 100ms 内完成，打印结果；否则打印“超时！”。

### 2. 多个并发请求，取最先返回

```rust,playable
use tokio::select;

async fn request_a() -> String {
    tokio::time::sleep(tokio::time::Duration::from_millis(150)).await;
    "来自 A".to_string()
}

async fn request_b() -> String {
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    "来自 B".to_string()
}

#[tokio::main]
async fn main() {
    select! {
        result = request_a() => println!("A: {}", result),
        result = request_b() => println!("B: {}", result),
    }
    // 输出：B: 来自 B（因为 B 先完成）
}
```

### 3. 通道接收与超时

```rust,playable
use tokio::sync::mpsc;
use tokio::select;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<String>(32);

    tokio::spawn(async move {
        tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
        tx.send("消息".to_string()).await.unwrap();
    });

    select! {
        Some(msg) = rx.recv() => println!("收到：{}", msg),
        _ = sleep(Duration::from_millis(100)) => println!("等待超时，未收到消息"),
    }
}
```

## 98.3 select! 的取消语义

当 `select!` 某个分支完成后，其他分支的 Future 会被**取消**（drop）。这意味着：

1. 其他 Future 不会继续执行
2. 持有的资源会被释放
3. 如果其他 Future 持有锁，锁会被释放

```rust,playable
use tokio::select;
use tokio::sync::Mutex;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let data = Arc::new(Mutex::new(0));
    
    select! {
        _ = async {
            let mut guard = data.lock().await;
            *guard += 1;
        } => {},
        _ = async {
            tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
        } => {},
    }
}
```

## 98.4 select! 循环：持续处理多个事件源

`select!` 通常放在循环中，持续处理多个事件源（如通道、定时器、信号）：

```rust,playable
use tokio::sync::mpsc;
use tokio::select;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<String>(32);
    let mut interval = tokio::time::interval(Duration::from_secs(1));

    tokio::spawn(async move {
        tx.send("hello".to_string()).await.unwrap();
    });

    loop {
        select! {
            Some(msg) = rx.recv() => println!("消息：{}", msg),
            _ = interval.tick() => println!("定时器触发"),
        }
    }
}
```

## 98.5 select! 与 try_select!

`tokio::try_select!` 类似于 `select!`，但适用于返回 `Result` 的 Future。如果任何一个分支返回 `Err`，立即返回该错误：

```rust
use tokio::try_select;

async fn task_a() -> Result<i32, String> {
    Ok(1)
}

async fn task_b() -> Result<i32, String> {
    Err("错误".to_string())
}

#[tokio::main]
async fn main() {
    let result = try_select! {
        result = task_a() => result,
        result = task_b() => result,
    };
    match result {
        Ok(val) => println!("成功：{}", val),
        Err(e) => println!("错误：{}", e),
    }
}
```

## 98.6 常见误区

| 误区 | 正确理解 |
|------|---------|
| select! 会等待所有分支完成 | select! 只等待最先完成的一个，其余被取消 |
| select! 分支按顺序执行 | 分支是并发的，谁先完成谁执行 |
| select! 只能用一次 | 通常放在循环中反复使用 |

## 98.7 练习

### 练习 1：基本 select!

编写两个 `async fn` 函数，分别休眠不同的时间并返回不同值。使用 `tokio::select!` 等待最先完成的一个并打印结果。

### 练习 2：超时处理

编写一个异步操作（休眠 2 秒），使用 `tokio::select!` 与 `tokio::time::sleep(500ms)` 配合，实现 500ms 超时处理。

### 练习 3：通道接收超时

创建一个 `mpsc` 通道，不发送任何消息，使用 `select!` 等待接收消息或 1 秒超时。

### 练习 4：select! 循环

编写一个程序，使用 `select!` 在循环中同时处理通道消息和定时器触发，运行 5 个循环后退出。

## 小结

- `tokio::select!` 等待多个 Future 中最先完成的一个，其余被取消
- 适合超时处理、竞态处理、多事件源轮询
- `select!` 通常放在循环中反复使用
- `try_select!` 适用于返回 `Result` 的 Future，任一错误立即返回
- 被取消的分支 Future 会被 drop，资源会被释放

## 参考

- [Tokio 文档 - select!](https://docs.rs/tokio/latest/tokio/macro.select.html)
- [The Rust Asynchronous Programming Book - select](https://rust-lang.github.io/async-book/)
