# 第 90 章：Tokio 概览

> **本章目标**：理解 Redis 场景下使用 Tokio 异步运行时的方式，掌握在 Redis 客户端实现中如何使用 `#[tokio::main]`、`tokio::spawn`、`tokio::net::TcpStream` 等基础原语，能编写基于 Tokio 的 Redis 客户端程序。

Tokio 的基础概念已在第 80 章（Tokio 运行时概览）详细介绍。本章侧重于在 Redis 客户端实战场景中使用 Tokio 的方式。

## 90.1 Redis 场景下的 Tokio 使用

Redis 客户端是一个典型的异步网络应用：需要建立 TCP 连接、异步读写 RESP 协议数据、处理多个并发命令。Tokio 提供了构建这类客户端所需的全部基础设施。

本章复用第 80 章介绍的 Tokio 基础知识：
- `#[tokio::main]`：标记异步 main 函数（第 80.2 节）
- `tokio::spawn`：创建独立异步任务（第 80.4 节）
- `tokio::net::TcpStream`：异步 TCP 连接（第 83 章）
- `tokio::time::sleep`：异步定时器（第 80.3 节）

## 90.2 Redis 客户端连接示例

在 Redis 客户端中，使用 `tokio::net::TcpStream` 建立与 Redis 服务器的异步连接：

```rust,playable
use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stream = TcpStream::connect("127.0.0.1:6379").await?;
    println!("已连接到 Redis 服务器");

    // 发送 PING 命令（RESP 协议）
    stream.write_all(b"*1\r\n$4\r\nPING\r\n").await?;

    let mut buffer = [0; 1024];
    let n = stream.read(&mut buffer).await?;
    println!("收到响应：{}", String::from_utf8_lossy(&buffer[..n]));

    Ok(())
}
```

## 90.3 多任务并发处理 Redis 命令

使用 `tokio::spawn` 可以并发处理多个 Redis 命令：

```rust,playable
use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::task::JoinHandle;

async fn send_redis_command(addr: &str, command: &str) -> Result<String, Box<dyn std::error::Error>> {
    let mut stream = TcpStream::connect(addr).await?;
    stream.write_all(command.as_bytes()).await?;

    let mut buffer = [0; 1024];
    let n = stream.read(&mut buffer).await?;
    Ok(String::from_utf8_lossy(&buffer[..n]).to_string())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "127.0.0.1:6379";
    let commands = ["PING\r\n", "GET key1\r\n", "SET key2 value2\r\n"];

    let mut handles: Vec<JoinHandle<Result<String, Box<dyn std::error::Error>>>> = Vec::new();

    for cmd in commands {
        let handle = tokio::spawn(send_redis_command(addr, cmd));
        handles.push(handle);
    }

    for handle in handles {
        let result = handle.await??;
        println!("{}", result);
    }

    Ok(())
}
```

## 90.4 与第 80 章的关系

本章是第 80 章（Tokio 运行时概览）在 Redis 实战场景中的应用。如果你需要了解 Tokio 运行时、定时器、I/O 驱动等基础概念的完整介绍，请参考第 80 章。

## 90.5 练习

### 练习 1：Redis 连接

编写一个程序，使用 `tokio::net::TcpStream` 连接到本地 Redis 服务器，发送 PING 命令并打印响应。

### 练习 2：并发 Redis 命令

使用 `tokio::spawn` 并发发送多个 Redis 命令，收集并打印所有响应。

### 练习 3：异步定时器

在 Redis 客户端中使用 `tokio::time::sleep` 实现命令重试的延迟等待。

## 参考

- [第 80 章：Tokio 运行时概览](../21-异步运行时与实践/80-tokio-运行时概览.md)
- [第 83 章：异步 I/O](../21-异步运行时与实践/83-异步-io.md)
- [Tokio 官方文档](https://docs.rs/tokio)
- [The Rust Asynchronous Programming Book](https://rust-lang.github.io/async-book/)
