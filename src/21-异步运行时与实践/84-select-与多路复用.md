# 第 84 章：select! 与多路复用

&gt; **本章目标**：掌握 `tokio::select!` 宏的使用，理解等待多个 Future 中最先完成一个的机制，掌握超时处理，能编写使用 `select!` 实现并发竞态和超时控制的程序。

`tokio::select!` 宏用于等待多个异步操作中**最先完成**的一个。

## 84.1 select! 基本语法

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

## 84.2 超时处理

```rust,playable
use tokio::select;
use tokio::time::{sleep, Duration};

async fn slow_operation() -> String {
    tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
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

## 84.3 练习

### 练习 1：基本 select!

编写两个 `async fn` 函数，分别休眠不同的时间并返回不同值。使用 `tokio::select!` 等待最先完成的一个。

### 练习 2：超时处理

编写一个异步操作，使用 `tokio::select!` 与 `tokio::time::sleep` 配合，实现超时处理。

## 小结

- `tokio::select!` 等待多个 Future 中最先完成的一个
- 其余 Future 被取消
- 适合超时处理和多事件源轮询

## 参考

- [Tokio 文档 - select!](https://docs.rs/tokio/latest/tokio/macro.select.html)
