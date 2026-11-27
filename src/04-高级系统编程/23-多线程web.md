# 第 88 章：多线程 Web 服务器基础原理

> **本章目标**：理解单线程服务器的并发局限，掌握线程池的概念与简单实现，掌握使用 `std::thread` 和 `std::sync::mpsc` 通道分发任务，理解多线程服务器的并发优势，能编写一个最小的多线程 Web 服务器原型。

单线程服务器一次只能处理一个请求，并发能力差。本章介绍如何使用线程池并发处理多个请求，显著提升服务器吞吐量。本章聚焦线程池基础原理，不引入文件读取等业务逻辑，返回简单的字符串响应，便于理解多线程并发模型。

## 88.1 线程池的概念

线程池预先创建固定数量的工作线程，将任务（客户端请求）分发给空闲线程处理。相比于为每个请求创建新线程，线程池有以下优势：

1. **减少线程创建开销**：线程复用，避免频繁创建/销毁
2. **控制并发数**：防止过多线程耗尽系统资源
3. **提升响应速度**：任务可立即分配给空闲线程，无需等待线程创建

## 88.2 简单线程池实现

使用 `std::thread` 和 `std::sync::mpsc` 通道实现一个简单的线程池：

```rust,playable
use std::net::{TcpListener, TcpStream};
use std::io::{Read, Write};
use std::sync::mpsc;
use std::sync::Arc;
use std::thread;

// 工作消息：闭包封装请求处理逻辑
type Job = Box<dyn FnOnce() + Send + 'static>;

struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

impl ThreadPool {
    fn new(size: usize) -> ThreadPool {
        assert!(size > 0);
        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(std::sync::Mutex::new(receiver));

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
    fn new(id: usize, receiver: Arc<std::sync::Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || {
            loop {
                let job = receiver.lock().unwrap().recv().unwrap();
                println!("工人 {} 处理任务", id);
                job();
            }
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
```

### 工作原理

1. `ThreadPool::new(size)` 创建 `size` 个工作线程，每个线程从通道接收任务
2. `execute(f)` 将任务（闭包）发送到通道，空闲工作线程会接收并执行
3. `Drop` 实现丢弃发送端，导致所有工作线程的 `recv()` 返回 `Err`，线程退出

## 88.3 多线程 Web 服务器

将线程池集成到 Web 服务器，每个连接由线程池中的空闲线程处理：

```rust,playable
use std::net::TcpListener;
use std::io::{Read, Write};
use std::sync::Arc;
use std::sync::mpsc;
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl ThreadPool {
    fn new(size: usize) -> ThreadPool {
        assert!(size > 0);
        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(std::sync::Mutex::new(receiver));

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
    fn new(id: usize, receiver: Arc<std::sync::Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || {
            loop {
                match receiver.lock().unwrap().recv() {
                    Ok(job) => {
                        println!("工人 {} 处理任务", id);
                        job();
                    }
                    Err(_) => break,
                }
            }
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
    let pool = ThreadPool::new(4); // 4 个工作线程

    println!("多线程服务器启动，监听 127.0.0.1:7878");

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        pool.execute(|| {
            handle_connection(stream);
        });
    }
}

fn handle_connection(mut stream: TcpStream) {
    let mut buffer = [0; 1024];
    stream.read(&mut buffer).unwrap();

    let request = String::from_utf8_lossy(&buffer);
    let request_line = request.lines().next().unwrap_or("");
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    let path = parts.get(1).copied().unwrap_or("/");

    let (status_line, content) = if path == "/" {
        ("HTTP/1.1 200 OK", "<h1>首页</h1>")
    } else if path == "/about" {
        ("HTTP/1.1 200 OK", "<h1>关于</h1>")
    } else {
        ("HTTP/1.1 404 NOT FOUND", "<h1>404</h1>")
    };

    let response = format!(
        "{}\r\nContent-Length: {}\r\n\r\n{}",
        status_line,
        content.len(),
        content
    );

    stream.write_all(response.as_bytes()).unwrap();
    stream.flush().unwrap();
}
```

## 88.4 线程池 vs 异步运行时

| 方案 | 优点 | 缺点 |
|------|------|------|
| 线程池（标准库） | 简单，无需外部依赖 | 线程上下文切换开销，适合中等并发 |
| 异步运行时（Tokio） | 轻量级任务，极高并发 | 学习成本高，需要异步生态 |

线程池适合并发数中等（几十到几百）的场景；异步运行时适合高并发（成千上万）的 I/O 密集型场景。

## 88.5 练习

### 练习 1：基本多线程服务器

编写一个多线程 Web 服务器，线程池大小为 4，能并发处理多个客户端请求。使用多个浏览器标签页同时访问验证。

### 练习 2：线程池大小可配置

修改程序，从命令行参数读取线程池大小，默认 4。

### 练习 3：任务计数器

在线程池中添加一个原子计数器，统计已处理的请求总数，每处理一个请求打印当前计数。

### 练习 4：优雅关闭验证

修改服务器，在处理请求前休眠 1 秒。启动服务器后，发送多个请求，然后按 `Ctrl-C` 停止，确认正在处理的请求能完成，服务器正常退出。

## 小结

- 线程池预先创建固定数量工作线程，复用线程处理任务
- 使用 `mpsc` 通道分发任务给工作线程
- `Drop` 实现丢弃发送端，触发工作线程退出，实现优雅关闭
- 多线程服务器可并发处理多个请求，吞吐量远高于单线程

## 参考

- [The Rust Programming Language - 构建多线程 Web 服务器](https://doc.rust-lang.org/book/ch20-02-multithreaded.md)
- [Rust 标准库文档 - TcpListener](https://doc.rust-lang.org/std/net/struct.TcpListener.html)
- [Rust 标准库文档 - mpsc](https://doc.rust-lang.org/std/sync/mpsc/index.html)
