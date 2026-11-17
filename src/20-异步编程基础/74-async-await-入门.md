# 第 74 章 章：async / await 入门

&gt; **本章目标**：掌握 `async fn` 和 `async` 块的定义与调用，理解 `.await` 的行为，掌握异步函数的惰性特性，理解 `JoinHandle` 与多个异步任务的并发执行，能编写简单的异步程序。

`async/await` 是 Rust 异步编程的核心语法。本章详细讲解如何定义异步函数、使用 `.await` 等待异步操作，以及如何并发执行多个异步任务。

## 74.1 async fn 定义与调用

使用 `async` 关键字定义异步函数：

```rust,playable
async fn fetch_data(url: &str) -> String {
    println!("开始请求：{}", url);
    // 模拟异步 I/O
    String::from("响应数据")
}
```

**关键点**：调用 `async fn` 不会立即执行函数体，而是返回一个实现了 `Future` 的类型。只有当这个 `Future` 被 `.await` 或执行器驱动时，函数体才会执行。

```rust
let future = fetch_data("https://example.com"); // 只创建 Future，不执行
// future.await; // 才真正执行
```

## 74.2 .await 等待异步完成

`.await` 用于等待一个 `Future` 完成，只能在 `async` 函数或 `async` 块中使用：

```rust,playable
async fn main_async() {
    let data = fetch_data("https://example.com").await;
    println!("{}", data);
}
```

`.await` 会暂停当前异步任务，让出线程，等待被 await 的 `Future` 完成后再恢复执行。在此期间，线程可以处理其他异步任务。

&gt; `.await` 只能在 `async` 上下文中使用。普通的 `fn main()` 不能直接使用 `.await`，需要异步运行时（如 Tokio）来驱动。

## 74.3 async 块

除了 `async fn`，还可以使用 `async` 块创建匿名的异步代码块：

```rust,playable
let future = async {
    let data = fetch_data("https://example.com").await;
    data + " (处理后)"
};

// future 是一个 Future，需要被执行器驱动
```

`async` 块返回一个实现了 `Future` 的匿名类型，可以存储在变量中，稍后 `.await`。

## 74.4 并发执行多个异步任务

使用 `tokio::join!` 宏可以并发执行多个异步任务，并等待它们全部完成：

```rust,playable
use tokio::join;

async fn task_a() -> String {
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    "任务 A 完成".to_string()
}

async fn task_b() -> String {
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    "任务 B 完成".to_string()
}

#[tokio::main]
async fn main() {
    let (result_a, result_b) = join!(task_a(), task_b());
    println!("{} 和 {}", result_a, result_b);
}
```

`join!` 会并发运行所有传入的 `Future`，直到全部完成，返回结果元组。如果任务 A 和 B 各耗时 100ms，串行执行需要 200ms，`join!` 并发执行只需约 100ms。

### join! vs 顺序 await

```rust
// 串行：总耗时 = 100ms + 100ms = 200ms
let a = task_a().await;
let b = task_b().await;

// 并行：总耗时 ≈ 100ms
let (a, b) = join!(task_a(), task_b());
```

## 74.5 异步运行时：Tokio 简介

Rust 标准库不提供异步执行器，需要第三方异步运行时。Tokio 是最流行的 Rust 异步运行时。

使用 `#[tokio::main]` 宏标记 `main` 函数，Tokio 会自动设置运行时：

```rust,playable
#[tokio::main]
async fn main() {
    let data = fetch_data("https://example.com").await;
    println!("{}", data);
}
```

`#[tokio::main]` 会将 `async fn main` 转换为普通的 `fn main`，内部创建 Tokio 运行时并驱动异步 main 函数。

Tokio 的详细内容将在第 80 章详细介绍。

## 74.6 练习

### 练习 1：基本 async/await

编写一个 `async fn` 函数 `get_number() -> i32`，返回一个固定值。在另一个 `async fn` 中调用它并使用 `.await` 获取结果，打印出来。

### 练习 2：async 块

编写一个 `async` 块，计算两个数的和，将其存储在变量中，稍后 `.await` 获取结果。

### 练习 3：join! 并发

编写两个 `async fn` 函数，分别模拟不同延迟的异步操作。使用 `tokio::join!` 并发执行它们，测量总耗时，与顺序 `.await` 对比。

### 练习 4：多任务并发

使用 `tokio::spawn` 启动多个异步任务，每个任务打印自己的编号并休眠不同的时间，观察它们的执行顺序。

## 小结

- `async fn` 定义异步函数，调用后返回 `Future`，不立即执行
- `.await` 等待 `Future` 完成，只能在 `async` 上下文中使用
- `async` 块创建匿名异步代码块，返回 `Future`
- `tokio::join!` 并发执行多个异步任务，等待全部完成
- `#[tokio::main]` 标记异步 main 函数，Tokio 自动设置运行时

## 参考

- [The Rust Asynchronous Programming Book - async/await](https://rust-lang.github.io/async-book/)
- [Tokio 官方文档](https://docs.rs/tokio)
- [Rust By Example - async/await](https://doc.rust-lang.org/rust-by-example/std_misc/async_await.html)
