# 第 53 章：async/await 入门

> **本章目标**：理解异步编程的概念与必要性，掌握同步阻塞与异步非阻塞的区别，掌握 async/await 语法的基本用法，理解 Future 基本概念，掌握 Tokio 运行时的使用，能编写简单的异步 Rust 程序。

异步编程是 Rust 处理高并发 I/O 密集型任务的重要方式。本章介绍为什么需要异步编程，以及 async/await 语法的基本使用。

---

## 24.1 同步阻塞模型的局限

在传统的同步阻塞模型中，每个线程处理一个任务，当任务需要等待 I/O（如网络请求、文件读取、数据库查询）时，线程会被阻塞，CPU 无法执行其他工作。

```rust
// 同步阻塞示例：每个请求占用一个线程，等待 I/O 时线程空闲
fn handle_request(request: Request) {
    let data = read_from_database(&request); // 阻塞，线程等待
    let response = process(data);
    send_response(response);
}
```

### 问题

1. **线程资源昂贵**：操作系统线程占用内存（通常 2MB 栈），上下文切换开销大
2. **并发数受限**：线程数受限于系统资源，无法处理海量并发连接
3. **I/O 等待浪费**：大量线程在等待 I/O 时空闲，CPU 利用率低

---

## 24.2 异步非阻塞模型

异步编程允许单个线程同时处理多个任务。当一个任务等待 I/O 时，线程会切换到另一个任务执行，I/O 完成后再回来继续。

```rust
// 异步示例：单个线程可处理多个并发请求
async fn handle_request(request: Request) {
    let data = read_from_database(&request).await; // 不阻塞线程，等待期间处理其他任务
    let response = process(data);
    send_response(response).await;
}
```

### 核心优势

1. **轻量级**：异步任务（Future）只占用几十到几百字节内存，可在单个线程上跑成千上万个任务
2. **高并发**：适合 I/O 密集型场景，如 Web 服务器、代理服务器、聊天服务器
3. **资源利用率高**：线程在 I/O 等待期间可处理其他任务，减少空闲等待

---

## 24.3 Future 基本概念

`Future` 是异步编程的核心抽象，表示一个尚未完成但未来可能完成的计算。

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

// Future trait 简化定义
trait SimpleFuture {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output>;
}

enum Poll<T> {
    Ready(T),    // 计算完成，返回结果
    Pending,     // 计算未完成，稍后再轮询
}
```

- `Poll::Ready(T)`：异步操作完成，返回结果 `T`
- `Poll::Pending`：异步操作未完成，需要稍后再轮询

`Future` 本身是惰性的：创建 `Future` 不会立即执行，只有当它被驱动（poll）时才会执行。

---

## 24.4 async/await 基本语法

`async` 用于定义异步函数或异步块，`.await` 用于等待异步操作完成。

```rust
async fn fetch_data(url: &str) -> String {
    // 模拟异步 I/O
    println!("开始请求：{}", url);
    // 实际会调用异步 I/O 接口，此处简化
    String::from("数据内容")
}

async fn main_async() {
    let data = fetch_data("https://example.com").await;
    println!("{} ", data);
}
```

### 关键点

1. `async fn` 定义的函数调用后不会立即执行，而是返回一个 `Future`
2. `.await` 会暂停当前异步任务，等待被 await 的 `Future` 完成，期间线程可处理其他任务
3. `.await` 只能在 `async` 函数或 `async` 块中使用

### async 块

```rust
let future = async {
    let data = fetch_data("https://example.com").await;
    data
};
// future 是一个 Future，需要被执行器驱动才会运行
```

---

## 24.5 执行器（Executor）与驱动

`Future` 是惰性的，需要一个执行器（Executor）来驱动它反复调用 `poll()` 直到完成。Rust 标准库不提供执行器，常见的异步运行时有：

- **Tokio**：最流行的 Rust 异步运行时，适合生产环境
- **async-std**：另一个异步运行时，API 与标准库风格一致
- **smol**：轻量级异步运行时

下面是使用 Tokio 运行时的示例：

```rust
use tokio;

#[tokio::main]
async fn main() {
    let data = fetch_data("https://example.com").await;
    println!("{} ", data);
}
```

Tokio 的使用将在第 90 章 Tokio 概览详细介绍。

---

## 24.6 何时使用异步

| 场景 | 推荐模型 |
|------|---------|
| I/O 密集型（Web 服务器、数据库、网络代理） | 异步 |
| CPU 密集型（图像处理、加密计算） | 多线程同步 |
| 简单脚本、命令行工具 | 同步 |
| 需要海量并发连接（C10K 问题） | 异步 |

---

## 24.7 练习

### 练习 1：async/await 基础

编写一个 `async fn` 函数，模拟异步获取数据，在 `main` 中使用 `.await` 获取结果并打印。

### 练习 2：Future 惰性验证

编写一个 `async` 块，但不 `.await` 它，确认异步块中的代码不会立即执行。

### 练习 3：多个异步任务

编写一个程序，启动多个异步任务，每个任务模拟不同延迟的 I/O 操作，观察它们的并发执行顺序。

---

## 小结

- 异步编程允许单个线程同时处理多个 I/O 密集型任务
- `Future` 表示尚未完成的计算，`Poll::Ready` 表示完成，`Poll::Pending` 表示未完成
- `async fn` 返回一个 `Future`，`.await` 暂停等待完成
- `Future` 是惰性的，需要执行器驱动
- 异步适合 I/O 密集型高并发场景，CPU 密集型任务仍适合多线程同步

---

## 参考

- [The Rust Asynchronous Programming Book](https://rust-lang.github.io/async-book/)
- [Tokio 官方文档](https://docs.rs/tokio)
- [Rust By Example - 异步](https://doc.rust-lang.org/rust-by-example/std_misc/async_await.html)