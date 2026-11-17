# 第二十三章：进阶实战2：构建简单 Redis

本章将通过构建一个简易的 Redis 兼容服务器，深入实践 Tokio 异步运行时、异步任务、共享状态、消息传递、异步 I/O、数据帧解析、`select!` 多路复用、Stream 处理、优雅关闭以及异步与同步共存等知识点。这是一个综合性的异步编程实战项目。

## 23.1 Tokio 概览

Tokio 是 Rust 生态中最流行的异步运行时，提供了多线程工作窃取调度器、异步 I/O、异步同步原语、定时器等。在本项目中，我们将使用 Tokio 构建一个可以处理多个并发客户端连接的 Redis 服务器。

### 启动运行时

```rust
#[tokio::main]
async fn main() {
    // 异步入口点
}
```

`#[tokio::main]` 宏会自动设置多线程运行时并驱动 `main` 函数返回的 `Future`。

### Cargo.toml 依赖

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

## 23.2 使用初印象

我们先构建一个最简单的 TCP 服务器，接受客户端连接并回显收到的数据：

```rust,playable
use tokio::net::TcpListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:6379").await?;
    println!("简易 Redis 监听 127.0.0.1:6379");

    loop {
        let (mut stream, _) = listener.accept().await?;

        tokio::spawn(async move {
            let mut buffer = [0; 1024];

            loop {
                match stream.read(&mut buffer).await {
                    Ok(0) => break, // 连接关闭
                    Ok(n) => {
                        // 回显收到的数据
                        let _ = stream.write_all(&buffer[..n]).await;
                    }
                    Err(_) => break,
                }
            }
        });
    }
}
```

### 关键点

- `TcpListener::bind` 绑定端口，`accept()` 异步接受连接
- `tokio::spawn` 为每个连接生成独立的异步任务
- `AsyncReadExt::read` 和 `AsyncWriteExt::write_all` 是异步 I/O 操作，不阻塞线程

## 23.3 创建异步任务

每个客户端连接都应该在独立的异步任务中处理，这样多个客户端可以并发交互：

```rust,playable
let (stream, _) = listener.accept().await.unwrap();
tokio::spawn(async move {
    // 处理单个客户端连接
    handle_connection(stream).await;
});
```

`tokio::spawn` 返回 `JoinHandle`，可以用来等待任务完成或获取返回值。

## 23.4 共享状态

Redis 服务器需要一个共享的键值存储，所有连接都可以读写。使用 `Arc<Mutex<HashMap<String, String>>>` 实现多任务间的安全共享：

```rust,playable
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

type Db = Arc<Mutex<HashMap<String, String>>>;

let db: Db = Arc::new(Mutex::new(HashMap::new()));

// 在每个任务中克隆 db
let db_clone = db.clone();
tokio::spawn(async move {
    let mut guard = db_clone.lock().await;
    guard.insert("key".to_string(), "value".to_string());
});
```

- `Arc`：原子引用计数，允许多个任务共享所有权
- `Mutex`：异步感知的互斥锁，`lock().await` 不会阻塞线程
- 每个任务通过 `clone()` 获取 `db` 的一个副本（实际上是增加引用计数）

## 23.5 消息传递

除了共享内存，异步任务之间也可以通过通道传递消息。Tokio 提供了 `mpsc`（多生产者单消费者）和 `broadcast`（多生产者多消费者）通道。

### mpsc 通道示例

```rust,playable
use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};

async fn channel_example() {
    let (tx, mut rx) = mpsc::channel::<String>(32);

    let tx2 = tx.clone();
    tokio::spawn(async move {
        for i in 0..3 {
            tx2.send(format!("消息 {}", i)).await.unwrap();
            sleep(Duration::from_millis(50)).await;
        }
    });

    while let Some(msg) = rx.recv().await {
        println!("收到：{}", msg);
    }
}
```

## 23.6 异步 I/O

Redis 服务器的核心是 TCP 连接的读写。Tokio 提供了 `AsyncReadExt` 和 `AsyncWriteExt` trait 用于异步读写：

```rust,playable
use tokio::io::{AsyncReadExt, AsyncWriteExt};

loop {
    match stream.read(&mut buffer).await {
        Ok(0) => break, // 连接关闭
        Ok(n) => {
            // 处理收到的 n 个字节
            let _ = stream.write_all(response.as_bytes()).await;
        }
        Err(_) => break,
    }
}
```

## 23.7 解析数据帧

Redis 使用 RESP（REdis Serialization Protocol）协议。简易版本中，我们可以按行解析简单命令：

- `GET key`：获取键的值
- `SET key value`：设置键值对
- `PING`：返回 PONG

```rust,playable
let command = String::from_utf8_lossy(data).trim().to_string();

let response = if command.starts_with("GET ") {
    let key = command[4..].trim().to_string();
    // 查找键值...
} else if command.starts_with("SET ") {
    // 解析键和值...
} else if command == "PING" {
    "+PONG\r\n".to_string()
} else {
    "-ERR unknown command\r\n".to_string()
};
```

## 23.8 深入 async

在处理每个连接时，异步代码会在多个 `await` 点之间挂起和恢复。Tokio 运行时负责调度这些任务，确保它们公平地获得 CPU 时间。

需要注意的几点：
- 不要在异步任务中调用同步阻塞代码（如 `std::thread::sleep`），应使用 `tokio::time::sleep().await`
- 长时间持有 `std::sync::Mutex` 锁会阻塞其他异步任务，应使用 `tokio::sync::Mutex`

## 23.9 select

`tokio::select!` 用于同时等待多个异步操作，只要有任何一个完成，就执行对应分支：

```rust,playable
use tokio::time::{sleep, Duration};

async fn select_example() {
    let f1 = async { sleep(Duration::from_millis(100)).await; "第一个完成" };
    let f2 = async { sleep(Duration::from_millis(200)).await; "第二个完成" };

    tokio::select! {
        r = f1 => println!("select：{}", r),
        r = f2 => println!("select：{}", r),
    }
}
```

在 Redis 服务器中，可以用 `select!` 同时监听客户端请求和关闭信号，实现优雅关闭。

## 23.10 类似迭代器的 Stream

`tokio_stream` 提供了 `StreamExt` trait，类似于同步的 `Iterator`，但用于异步流：

```rust,playable
use tokio_stream::{StreamExt, wrappers::IntervalStream};
use tokio::time::interval;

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

## 23.11 优雅的关闭

优雅关闭是指服务器在收到终止信号（如 Ctrl+C）时，先完成正在处理的请求、释放资源，再退出：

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

## 23.12 异步跟同步共存

有时候需要在异步上下文中调用同步阻塞代码（如同步文件 I/O）。应使用 `tokio::task::spawn_blocking` 将其提交到阻塞线程池：

```rust,playable
async fn sync_async_example() {
    let result = tokio::task::spawn_blocking(|| {
        std::thread::sleep(Duration::from_millis(100));
        "阻塞任务完成"
    }).await.unwrap();

    println!("{}", result);
}
```

## 23.13 完整代码汇总

下面是简易 Redis 服务器的完整代码：

```rust,playable
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, Mutex};
use tokio::time::{sleep, Duration};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::collections::HashMap;
use std::sync::Arc;

type Db = Arc<Mutex<HashMap<String, String>>>;

async fn handle_connection(mut stream: TcpStream, db: Db) {
    let mut buffer = [0; 1024];

    loop {
        match stream.read(&mut buffer).await {
            Ok(0) => break,
            Ok(n) => {
                let data = &buffer[..n];
                let command = String::from_utf8_lossy(data).trim().to_string();

                let response = if command.starts_with("GET ") {
                    let key = command[4..].trim().to_string();
                    let db_guard = db.lock().await;
                    match db_guard.get(&key) {
                        Some(val) => format!("${}\r\n{}\r\n", val.len(), val),
                        None => "$-1\r\n".to_string(),
                    }
                } else if command.starts_with("SET ") {
                    let parts: Vec<&str> = command[4..].trim().splitn(2, ' ').collect();
                    if parts.len() == 2 {
                        let mut db_guard = db.lock().await;
                        db_guard.insert(parts[0].to_string(), parts[1].to_string());
                        "+OK\r\n".to_string()
                    } else {
                        "-ERR invalid arguments\r\n".to_string()
                    }
                } else if command == "PING" {
                    "+PONG\r\n".to_string()
                } else {
                    "-ERR unknown command\r\n".to_string()
                };

                let _ = stream.write_all(response.as_bytes()).await;
            }
            Err(_) => break,
        }
    }
}

#[tokio::main]
async fn main() {
    let db: Db = Arc::new(Mutex::new(HashMap::new()));
    let listener = TcpListener::bind("127.0.0.1:6379").await.unwrap();
    println!("简易 Redis 监听 127.0.0.1:6379");

    loop {
        let (stream, _) = listener.accept().await.unwrap();
        let db_clone = db.clone();
        tokio::spawn(async move {
            handle_connection(stream, db_clone).await;
        });
    }
}
```

### 如何测试

1. 运行服务器：`cargo run`
2. 在另一个终端使用 `nc` 或 `telnet` 连接：
   ```bash
   nc 127.0.0.1 6379
   ```
3. 发送命令：
   ```
   PING
   SET mykey hello
   GET mykey
   ```

## 23.14 练习题

### 练习 1：支持 DEL 命令

为简易 Redis 添加 `DEL key` 命令，删除指定键并返回被删除的数量（0 或 1）。

### 练习 2：支持 KEYS 命令

添加 `KEYS pattern` 命令，返回所有匹配模式的键（简单版本可以返回所有键）。

### 练习 3：设置过期时间

为 `SET` 命令添加可选的过期时间参数，例如 `SET key value 5000` 表示 5 秒后过期。过期的键在 `GET` 时应返回空。

**提示**：使用 `HashMap<String, (String, Option<Instant>)>` 存储值和过期时间。

### 练习 4：优雅关闭集成

为简易 Redis 服务器添加 Ctrl+C 信号处理，收到信号后停止接受新连接，等待当前连接处理完成后退出。

**提示**：使用 `tokio::signal::ctrl_c()` 和 `tokio::select!`。
