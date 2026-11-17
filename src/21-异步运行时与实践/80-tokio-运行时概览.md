# 第 80 章：Tokio 运行时概览

&gt; **本章目标**：理解 Tokio 运行时的概念，掌握多线程和单线程运行时的区别，掌握 `#[tokio::main]` 的用法，能编写基于 Tokio 的异步程序。

Tokio 是 Rust 生态中最流行的异步运行时，提供了异步 I/O、定时器、通道、同步原语等基础设施。

## 80.1 什么是 Tokio

Tokio 是一个用于编写异步、非阻塞程序的 Rust 库。它提供了：

1. **异步运行时**：调度异步任务，管理事件循环
2. **异步 I/O**：异步 TCP/UDP、文件 I/O
3. **定时器**：延迟任务、间隔任务
4. **同步原语**：异步 Mutex、RwLock、通道等

## 80.2 `#[tokio::main]` 宏

`#[tokio::main]` 宏将 `async fn main` 转换为普通的 `fn main`，内部创建 Tokio 运行时：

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

| 类型 | 说明 |
|------|------|
| `multi_thread` | 多线程运行时，默认，适合大多数场景 |
| `current_thread` | 单线程运行时，适合简单场景 |

```rust
#[tokio::main(flavor = "multi_thread")]
async fn main() {}

#[tokio::main(flavor = "current_thread")]
async fn main() {}
```

## 80.3 `tokio::spawn`

`tokio::spawn` 在 Tokio 运行时上创建独立的异步任务：

```rust,playable
use tokio::task::JoinHandle;

#[tokio::main]
async fn main() {
    let handle: JoinHandle<i32> = tokio::spawn(async {
        1 + 2
    });

    let result = handle.await.unwrap();
    println!("结果：{}", result);
}
```

## 80.4 练习

### 练习 1：基本 Tokio 程序

编写一个使用 `#[tokio::main]` 的程序，在 `main` 中使用 `tokio::time::sleep` 休眠 500 毫秒。

### 练习 2：tokio::spawn 多任务

启动 3 个异步任务，每个任务休眠不同的时间并打印自己的编号。

## 小结

- Tokio 是 Rust 最流行的异步运行时
- `#[tokio::main]` 标记异步 main 函数
- `tokio::spawn` 创建独立异步任务
- 多线程运行时是默认选择

## 参考

- [Tokio 官方文档](https://docs.rs/tokio)
- [Tokio 教程](https://tokio.rs/tokio/tutorial)
