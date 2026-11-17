# 第二十二章：进阶实战1：构建 Web 服务器

本章将通过一个完整的 Web 服务器项目，讲解如何从零开始构建单线程和多线程 HTTP 服务器，并实现优雅关闭。这是 Rust 官方教程《The Rust Programming Language》中的经典最终项目，也是理解异步编程之前的重要基础。

## 22.1 构建单线程 Web 服务器

我们先构建一个最简单的单线程 Web 服务器，它可以监听 TCP 端口，解析 HTTP 请求，并返回简单的 HTML 页面。

### 完整代码

```rust,playable
use std::io::{Read, Write};
use std::net::TcpListener;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("服务器监听 127.0.0.1:7878");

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

### 如何运行

1. 创建项目：`cargo new web_server`
2. 在项目目录创建 `hello.html` 和 `404.html` 两个 HTML 文件
3. 将上面的代码写入 `src/main.rs`
4. 运行：`cargo run`
5. 在浏览器访问 `http://127.0.0.1:7878`

### 代码解析

- `TcpListener::bind("127.0.0.1:7878")`：绑定本地 7878 端口
- `listener.incoming()`：接受传入的 TCP 连接，返回一个迭代器
- `stream.read(&mut buffer)`：读取客户端发送的 HTTP 请求到缓冲区
- `buffer.starts_with(get)`：判断请求是否为 `GET /` 路径
- 构造 HTTP 响应：状态行 + 响应头 + 空行 + 响应体
- `stream.write_all()`：将响应写回客户端

### 局限性

单线程服务器一次只能处理一个请求。如果一个请求处理耗时较长（例如 `thread::sleep`），其他请求都会被阻塞。这在下一节中通过多线程解决。

## 22.2 将单线程服务器变为多线程服务器

为了提高并发能力，我们使用线程池模式：为每个传入的连接生成一个线程进行处理。

### 线程池实现

```rust,playable
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

struct Job;

type BoxJob = Box<dyn FnOnce() + Send + 'static>;

struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<BoxJob>>,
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

        ThreadPool {
            workers,
            sender: Some(sender),
        }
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
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<BoxJob>>>) -> Worker {
        let thread = thread::spawn(move || loop {
            let job = receiver.lock().unwrap().recv().unwrap();
            println!("Worker {} got a job; executing.", id);
            job();
        });

        Worker {
            id,
            thread: Some(thread),
        }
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

    println!("多线程服务器监听 127.0.0.1:7878");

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

### 关键改进

1. **线程池（ThreadPool）**：预先创建固定数量的 worker 线程，避免为每个请求都创建新线程的开销
2. **mpsc 通道**：主线程将任务（闭包）发送到通道，worker 线程从通道接收并执行
3. **Arc<Mutex<Receiver>>**：多个 worker 共享同一个接收端，通过 `Mutex` 保证每次只有一个 worker 取出任务
4. **Drop 实现**：当线程池被 drop 时，停止发送新任务，等待所有 worker 完成当前任务后再退出

## 22.3 优雅关闭与资源清理

优雅关闭是指服务器在收到停止信号（如 Ctrl+C）时，先完成正在处理的请求，然后再退出，而不是立即强制终止。

### 使用 shutdown 通道

```rust,playable
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    let pool = ThreadPool::new(4);

    let (shutdown_tx, shutdown_rx) = mpsc::channel::<()>();

    // 监听 Ctrl+C
    let shutdown_tx_clone = shutdown_tx.clone();
    thread::spawn(move || {
        signal_hook::register(signal_hook::consts::signal::SIGINT, move || {
            shutdown_tx_clone.send(()).unwrap();
        }).unwrap();
    });

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        let shutdown_rx_clone = shutdown_rx.clone();

        pool.execute(move || {
            // 检查是否收到关闭信号
            if shutdown_rx_clone.try_recv().is_ok() {
                return;
            }
            handle_connection(stream);
        });
    }
}
```

更简洁的方式是使用 `crossbeam` 或 `signal-hook` crate 来处理信号。这里展示的是核心思路：通过一个通道传递关闭信号，worker 在处理新任务前先检查是否收到关闭信号。

### ThreadPool 的 Drop 实现

我们在上面的线程池中已经实现了 `Drop`：

```rust
impl Drop for ThreadPool {
    fn drop(&mut self) {
        // 1. 停止发送新任务
        drop(self.sender.take());

        // 2. 等待所有 worker 完成当前任务
        for worker in &mut self.workers {
            if let Some(thread) = worker.thread.take() {
                thread.join().unwrap();
            }
        }
    }
}
```

这确保了程序退出时，所有正在处理的请求都会完成，不会丢失数据。

## 22.4 练习题

### 练习 1：支持更多 HTTP 路径

将服务器扩展为支持多个路径：
- `GET /`：返回首页
- `GET /about`：返回关于页面
- 其他路径：返回 404

**提示**：使用 `match` 匹配请求行中的路径部分。

### 练习 2：支持 POST 请求

修改 `handle_connection` 函数，解析 POST 请求的请求体，并将请求体内容返回给客户端。

**提示**：HTTP 请求由请求行、头部、空行和请求体组成。可以在缓冲区中查找 `\r\n\r\n` 来分隔头部和请求体。

### 练习 3：线程池大小可配置

修改 `ThreadPool::new` 以接受从命令行参数读取的线程池大小。如果未提供参数，使用默认值 4。

**提示**：使用 `std::env::args()` 读取命令行参数。

### 练习 4：优雅关闭测试

运行多线程服务器，使用浏览器或 curl 发送多个请求，其中一些请求故意设置延迟（可以在代码中添加 `thread::sleep` 模拟）。然后按 Ctrl+C，观察服务器是否先完成正在处理的请求再退出。
