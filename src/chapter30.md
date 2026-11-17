# 第三十一章：最终项目：构建生产级 Web 服务器

本章是本书的最终项目，将前面学习的所有知识整合在一起，构建一个生产级的多线程 Web 服务器。我们将对比单线程、多线程和异步 Tokio 三种实现方式，并实现优雅关闭与资源清理。

## 31.1 构建单线程 Web 服务器

首先回顾第 22 章的单线程 Web 服务器。它一次只能处理一个请求，如果一个请求处理耗时较长，其他请求都会被阻塞。

### 单线程版本

```rust,playable
use std::io::{Read, Write};
use std::net::TcpListener;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("单线程 Web 服务器监听 127.0.0.1:7878");

    for stream in listener.incoming() {
        let mut stream = stream.unwrap();
        handle_connection(&mut stream);
    }
}

fn handle_connection(mut stream: &std::net::TcpStream) {
    let mut buffer = [0; 1024];
    stream.read(&mut buffer).unwrap();

    let get = b"GET / HTTP/1.1\r\n";

    let (status_line, filename) = if buffer.starts_with(get) {
        ("HTTP/1.1 200 OK", "hello.html")
    } else {
        ("HTTP/1.1 404 NOT FOUND", "404.html")
    };

    let contents = std::fs::read_to_string(filename).unwrap_or_else(|_| {
        format!("<html><body><h1>{}</h1></body></html>", status_line)
    });

    let response = format!(
        "{}\r\nContent-Length: {}\r\n\r\n{}",
        status_line,
        contents.len(),
        contents
    );

    stream.write_all(response.as_bytes()).unwrap();
    stream.flush().unwrap();
}
```

### 局限性

单线程服务器一次只能处理一个连接。如果一个请求阻塞（例如执行耗时的计算或同步 I/O），所有其他请求都会等待。这在高并发场景下是不可接受的。

## 31.2 将单线程服务器变为多线程服务器

使用线程池模式提高并发能力。第 22 章已经介绍了线程池的实现，这里做简要回顾。

### 多线程版本

```rust,playable
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Box<dyn FnOnce() + Send + 'static>>>,
}

struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl ThreadPool {
    fn new(size: usize) -> ThreadPool {
        assert!(size > 0);

        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));

        let mut workers = Vec::with_capacity(size);
        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }

        ThreadPool { workers, sender: Some(sender) }
    }

    fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        self.sender.as_ref().unwrap().send(job).unwrap();
    }
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Box<dyn FnOnce() + Send + 'static>>>>) -> Worker {
        let thread = thread::spawn(move || loop {
            let job = receiver.lock().unwrap().recv().unwrap();
            println!("Worker {} got a job; executing.", id);
            job();
        });

        Worker { id, thread: Some(thread) }
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take());

        for worker in &mut self.workers {
            if let Some(thread) = worker.thread.take() {
                thread.join().unwrap();
            }
        }
    }
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    let pool = ThreadPool::new(4);

    println!("多线程 Web 服务器监听 127.0.0.1:7878");

    for stream in listener.incoming() {
        let stream = stream.unwrap();

        pool.execute(|| {
            handle_connection(stream);
        });
    }
}

fn handle_connection(mut stream: std::net::TcpStream) {
    let mut buffer = [0; 1024];
    stream.read(&mut buffer).unwrap();

    let get = b"GET / HTTP/1.1\r\n";

    let (status_line, filename) = if buffer.starts_with(get) {
        ("HTTP/1.1 200 OK", "hello.html")
    } else {
        ("HTTP/1.1 404 NOT FOUND", "404.html")
    };

    let contents = std::fs::read_to_string(filename).unwrap_or_else(|_| {
        format!("<html><body><h1>{}</h1></body></html>", status_line)
    });

    let response = format!(
        "{}\r\nContent-Length: {}\r\n\r\n{}",
        status_line,
        contents.len(),
        contents
    );

    stream.write_all(response.as_bytes()).unwrap();
    stream.flush().unwrap();
}
```

### 改进点

1. **线程池**：预先创建固定数量的 worker 线程，避免每个请求创建新线程的开销
2. **任务队列**：使用 mpsc 通道分发任务，worker 线程从队列获取并执行
3. **优雅关闭**：Drop 实现确保所有正在处理的请求完成后再退出

### 局限性

多线程服务器虽然提高了并发能力，但每个连接仍然占用一个 OS 线程。线程切换有开销，且线程数量受操作系统限制。对于数万级并发连接，异步 I/O 更合适。

## 31.3 异步 Web 服务器对比：Tokio 版本实现

使用 Tokio 异步运行时，单个线程可以处理数万个并发连接，因为异步 I/O 不会阻塞线程。

### 异步版本

```rust,playable
use tokio::net::TcpListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

async fn handle_connection(mut stream: tokio::net::TcpStream) {
    let mut buffer = [0; 1024];

    loop {
        match stream.read(&mut buffer).await {
            Ok(0) => break, // 连接关闭
            Ok(n) => {
                let request = String::from_utf8_lossy(&buffer[..n]);
                let response = if request.starts_with("GET / HTTP/1.1") {
                    "HTTP/1.1 200 OK\r\nContent-Length: 13\r\n\r\nHello, World!"
                } else {
                    "HTTP/1.1 404 NOT FOUND\r\nContent-Length: 9\r\n\r\nNot Found"
                };
                let _ = stream.write_all(response.as_bytes()).await;
            }
            Err(_) => break,
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:7878").await?;
    println!("异步 Web 服务器监听 127.0.0.1:7878");

    loop {
        let (stream, _) = listener.accept().await?;
        tokio::spawn(async move {
            handle_connection(stream).await;
        });
    }
}
```

### 三种实现对比

| 维度 | 单线程 | 多线程 | 异步 Tokio |
|------|--------|--------|------------|
| 并发能力 | 低（串行） | 中（受线程数限制） | 高（单线程可处理万级连接） |
| 资源占用 | 最低 | 中（每个线程占用栈内存） | 低（协程轻量） |
| 编程复杂度 | 最低 | 中 | 中高（需要理解 async/await） |
| 适用场景 | 低并发、简单逻辑 | 中并发、阻塞 I/O | 高并发、非阻塞 I/O |

### 关键改进

- `tokio::spawn` 为每个连接创建轻量异步任务，而非 OS 线程
- `AsyncReadExt::read` 和 `AsyncWriteExt::write_all` 是非阻塞 I/O
- `#[tokio::main]` 设置多线程工作窃取调度器

## 31.4 优雅关闭与清理

生产级服务器必须支持优雅关闭：收到终止信号（如 Ctrl+C）时，先完成正在处理的请求，释放资源，再退出。

### 优雅关闭实现

```rust,playable
use tokio::net::TcpListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc;
use tokio::signal;

async fn handle_connection(mut stream: tokio::net::TcpStream, mut shutdown_rx: mpsc::Receiver<()>) {
    let mut buffer = [0; 1024];

    loop {
        tokio::select! {
            result = stream.read(&mut buffer) => {
                match result {
                    Ok(0) => break,
                    Ok(n) => {
                        let response = "HTTP/1.1 200 OK\r\nContent-Length: 13\r\n\r\nHello, World!";
                        let _ = stream.write_all(response.as_bytes()).await;
                    }
                    Err(_) => break,
                }
            }
            _ = shutdown_rx.recv() => {
                println!("收到关闭信号，停止接受新请求");
                break;
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:7878").await?;
    println!("Web 服务器监听 127.0.0.1:7878");

    let (shutdown_tx, shutdown_rx) = mpsc::channel::<()>(1);

    // 监听 Ctrl+C
    let shutdown_tx_clone = shutdown_tx.clone();
    tokio::spawn(async move {
        signal::ctrl_c().await.expect("failed to listen for ctrl_c");
        let _ = shutdown_tx_clone.send(());
    });

    loop {
        let shutdown_rx_clone = shutdown_rx.clone();

        tokio::select! {
            result = listener.accept() => {
                match result {
                    Ok((stream, _)) => {
                        let shutdown_rx_task = shutdown_rx_clone;
                        tokio::spawn(async move {
                            handle_connection(stream, shutdown_rx_task).await;
                        });
                    }
                    Err(e) => {
                        eprintln!("接受连接失败：{}", e);
                        break;
                    }
                }
            }
            _ = signal::ctrl_c() => {
                println!("收到 Ctrl+C，开始优雅关闭...");
                break;
            }
        }
    }

    // 发送关闭信号给所有活跃连接
    let _ = shutdown_tx.send(());

    println!("服务器已优雅关闭");
    Ok(())
}
```

### 优雅关闭的关键点

1. **shutdown 通道**：使用 `mpsc` 通道广播关闭信号给所有活跃连接
2. **`tokio::select!`**：在处理连接时同时监听 I/O 事件和关闭信号，收到关闭信号后立即停止
3. **Ctrl+C 处理**：使用 `tokio::signal::ctrl_c()` 监听操作系统信号
4. **资源清理**：所有连接处理完成后，主函数正常返回，资源自动释放

## 31.5 练习题

### 练习 1：支持更多 HTTP 路径

将异步 Web 服务器扩展为支持多个路径：
- `GET /`：返回首页
- `GET /about`：返回关于页面
- `GET /health`：返回健康检查响应（200 OK）
- 其他路径：返回 404

**提示**：解析 HTTP 请求行中的路径部分，使用 `match` 匹配不同路径。

### 练习 2：支持请求体

修改服务器以支持 POST 请求，读取请求体内容并原样返回给客户端。

**提示**：HTTP 请求由请求行、头部、空行和请求体组成。需要解析 `Content-Length` 头部来确定请求体长度。

### 练习 3：连接计数统计

在服务器中添加连接计数器，统计当前活跃连接数和累计请求数。在响应头中返回这些统计信息。

**提示**：使用 `Arc<AtomicUsize>` 或 `tokio::sync::Mutex<usize>` 来安全地共享计数器。

### 练习 4：超时控制

为每个连接添加读取超时。如果客户端在指定时间内没有发送数据，服务器应关闭该连接。

**提示**：使用 `tokio::time::timeout()` 或 `tokio::time::sleep()` 配合 `tokio::select!` 实现超时控制。

### 练习 5：压力测试对比

使用工具（如 `wrk`、`ab` 或 `hey`）对单线程、多线程和异步三种 Web 服务器进行压力测试，比较它们在高并发下的吞吐量和响应时间。

**提示**：先运行服务器，然后使用压测工具发送大量并发请求，观察每种实现的表现差异。
