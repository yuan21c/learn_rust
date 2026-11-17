# 第 78 章 章：同时运行多个 Future

&gt; **本章目标**：掌握 `join!`、`try_join!`、`select!` 宏的使用，理解并发执行多个 Future 的方式，掌握 `tokio::spawn` 创建独立异步任务，理解 `JoinHandle` 的用法，能编写并发执行多个异步任务的程序。

在异步编程中，经常需要同时运行多个异步任务。Rust 提供了多种宏和原语来并发执行多个 Future。

## 78.1 join! 宏：并发等待多个 Future

`tokio::join!` 宏并发运行多个 Future，并等待它们全部完成，返回结果元组：

```rust,playable
use tokio::join;

async fn task_a() -> i32 {
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    1
}

async fn task_b() -> i32 {
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    2
}

#[tokio::main]
async fn main() {
    let (a, b) = join!(task_a(), task_b());
    println!("a={}, b={}", a, b); // a=1, b=2
}
```

### 特点

- 所有 Future 并发执行
- 等待**所有** Future 完成
- 返回结果元组
- 如果任何一个 Future 返回错误，`join!` 会立即返回错误（取消剩余 Future）

### join! vs 顺序 await

```rust
// 串行：总耗时 = 100ms + 100ms = 200ms
let a = task_a().await;
let b = task_b().await;

// 并行：总耗时 ≈ 100ms
let (a, b) = join!(task_a(), task_b());
```

## 78.2 try_join! 宏：带错误处理的并发

`tokio::try_join!` 类似于 `join!`，但适用于返回 `Result` 的 Future：

```rust,playable
use tokio::try_join;

async fn task_a() -> Result<i32, String> {
    Ok(1)
}

async fn task_b() -> Result<i32, String> {
    Err("错误".to_string())
}

#[tokio::main]
async fn main() {
    let result = try_join!(task_a(), task_b());
    match result {
        Ok((a, b)) => println!("a={}, b={}", a, b),
        Err(e) => println!("错误：{}", e),
    }
}
```

如果任何一个 Future 返回 `Err`，`try_join!` 立即返回该错误，不再等待其他 Future。

## 78.3 select! 宏：等待最先完成的 Future

`tokio::select!` 等待多个 Future 中**最先完成**的一个，并处理其结果，其他 Future 被取消：

```rust,playable
use tokio::select;

async fn task_a() -> i32 {
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    1
}

async fn task_b() -> i32 {
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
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

### select! 的典型场景

1. **超时处理**：将某个 Future 与 `tokio::time::sleep` 配合使用
2. **取消处理**：监听取消信号
3. **竞态处理**：多个并发请求，取最先返回的

### 超时示例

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

## 78.4 tokio::spawn：创建独立异步任务

`tokio::spawn` 在 Tokio 运行时上创建一个独立的异步任务，返回 `JoinHandle<T>`，可用于等待任务完成并获取结果：

```rust,playable
use tokio::task::JoinHandle;

async fn task(id: u32) -> String {
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    format!("任务 {} 完成", id)
}

#[tokio::main]
async fn main() {
    let handles: Vec<JoinHandle<String>> = (0..5)
        .map(|i| tokio::spawn(task(i)))
        .collect();

    for handle in handles {
        let result = handle.await.unwrap();
        println!("{}", result);
    }
}
```

### spawn 的特点

- 任务在后台独立运行
- 返回 `JoinHandle`，可用于等待结果
- 任务可以在后台继续运行，即使调用者不 await JoinHandle
- 如果 JoinHandle 被丢弃，任务会被取消

## 78.5 JoinHandle

`JoinHandle<T>` 是 `tokio::spawn` 返回的句柄，表示一个正在运行的异步任务：

- `.await`：等待任务完成，获取结果 `Result<T, JoinError>`
- 如果任务 panic，`.await` 返回 `Err(JoinError)`

```rust
let handle = tokio::spawn(async { 42 });
let result = handle.await.unwrap(); // 42
```

## 78.6 并发模型选择

| 场景 | 推荐方式 |
|------|---------|
| 等待多个 Future 全部完成 | `join!` / `try_join!` |
| 等待最先完成的 Future | `select!` |
| 后台独立运行任务 | `tokio::spawn` |
| 大量并发任务（成百上千） | `futures::future::join_all` 或 `join!`（数量适中） |

### join_all 处理大量 Future

```rust
use futures::future::join_all;

let futures: Vec<_> = (0..100).map(|i| task(i)).collect();
let results = join_all(futures).await;
```

## 78.7 练习

### 练习 1：join! 基础

编写两个 `async fn` 函数，分别休眠不同的时间并返回不同值。使用 `tokio::join!` 并发执行，打印结果。

### 练习 2：try_join! 错误处理

编写两个返回 `Result` 的异步函数，其中一个返回错误。使用 `tokio::try_join!`，观察错误传播。

### 练习 3：select! 超时

编写一个异步操作，使用 `tokio::select!` 与 `tokio::time::sleep` 配合，实现超时处理。

### 练习 4：tokio::spawn 多任务

启动 5 个异步任务，每个任务打印自己的编号，使用 `JoinHandle` 等待所有任务完成并收集结果。

## 小结

- `join!` 并发运行多个 Future，等待全部完成，返回元组
- `try_join!` 适用于返回 `Result` 的 Future，任一错误立即返回
- `select!` 等待最先完成的 Future，其他被取消，适合超时处理
- `tokio::spawn` 创建独立异步任务，返回 `JoinHandle`
- `JoinHandle::await` 等待任务完成并获取结果

## 参考

- [Tokio 文档 - join!](https://docs.rs/tokio/latest/tokio/macro.join.html)
- [Tokio 文档 - select!](https://docs.rs/tokio/latest/tokio/macro.select.html)
- [Tokio 文档 - spawn](https://docs.rs/tokio/latest/tokio/task/fn.spawn.html)
- [futures crate - join_all](https://docs.rs/futures/latest/futures/future/fn.join_all.html)
