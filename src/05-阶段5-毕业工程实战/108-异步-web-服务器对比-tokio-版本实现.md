# 第 108 章：异步 Web 服务器对比 Tokio 版本实现

> **本章目标**：在最终项目中使用 Tokio 构建异步 Web 服务器，理解异步服务器与多线程服务器的区别，掌握 `tokio::net::TcpListener`、`tokio::spawn`、异步读写，理解异步服务器的轻量级并发优势，能编写一个基于 Tokio 的异步 Web 服务器并与多线程版本对比。

Tokio 异步 I/O 的基础概念已在第 83 章（异步 I/O）详细介绍。本章侧重于在最终项目中构建异步 Web 服务器，并与第 146 章的多线程版本对比。

本章使用 Tokio 异步运行时构建 Web 服务器，与第 146 章的多线程版本对比，理解异步编程在高并发网络服务中的优势。

## 147.1 Cargo 依赖

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

## 147.2 异步 Web 服务器实现

```rust,playable
use tokio::net::TcpListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:7878").await?;
    println!("异步 Web 服务器启动，监听 127.0.0.1:7878");

    loop {
        let (mut socket, _) = listener.accept().await?;

        tokio::spawn(async move {
            let mut buffer = [0; 1024];
            
            match socket.read(&mut buffer).await {
                Ok(_) => {
                    let get = b"GET / HTTP/1.1\r\n";
                    let sleep = b"GET /sleep HTTP/1.1\r\n";

                    let (status_line, filename) = if buffer.starts_with(get) {
                        ("HTTP/1.1 200 OK", "hello.html")
                    } else if buffer.starts_with(sleep) {
                        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
                        ("HTTP/1.1 200 OK", "hello.html")
                    } else {
                        ("HTTP/1.1 404 NOT FOUND", "404.html")
                    };

                    let contents = tokio::fs::read_to_string(filename)
                        .await
                        .unwrap_or_else(|_| String::from("<h1>404 Not Found</h1>"));

                    let response = format!(
                        "{}\r\nContent-Length: {}\r\n\r\n{}",
                        status_line,
                        contents.len(),
                        contents
                    );

                    let _ = socket.write_all(response.as_bytes()).await;
                    let _ = socket.flush().await;
                }
                Err(e) => {
                    eprintln!("读取错误：{}", e);
                }
            }
        });
    }
}
```

### 关键点

1. **`TcpListener::bind(addr).await`**：异步绑定端口（基础请参考第 83 章）
2. **`listener.accept().await`**：异步等待新连接，不阻塞线程（基础请参考第 83 章）
3. **`tokio::spawn`**：为每个连接创建独立的异步任务，轻量级
4. **`socket.read(&mut buffer).await`**：异步读取，等待期间线程可处理其他任务（基础请参考第 83 章）
5. **`tokio::time::sleep().await`**：异步休眠，不阻塞线程（与第 146 章的 `std::thread::sleep` 不同）

## 147.3 异步 vs 多线程对比

| 特性 | 多线程（第 146 章） | 异步 Tokio（本章） |
|------|-------------------|-------------------|
| 任务权重 | 操作系统线程（几 MB 栈） | 异步任务（几百字节） |
| 并发能力 | 百级 | 万级 |
| 上下文切换 | 内核介入，较高 | 用户态切换，极低 |
| 阻塞操作 | `std::thread::sleep` 阻塞线程 | `tokio::time::sleep` 让出线程 |
| 适用场景 | 中等并发（几十到几百连接） | 高并发（成千上万连接） |

### `/sleep` 路径的对比

- **多线程版本**：`std::thread::sleep(Duration::from_secs(5))` 阻塞整个工作线程，该线程在 5 秒内无法处理其他请求。如果有 4 个线程同时处理 `/sleep` 请求，第 5 个请求必须等待。
- **异步版本**：`tokio::time::sleep(Duration::from_secs(5)).await` 只让出当前任务，线程立即可处理其他请求。单个线程可以同时处理成千上万个 `/sleep` 请求。

## 147.4 运行和测试

确保 `hello.html` 和 `404.html` 文件存在（与第 145 章相同），然后运行：

```bash
cargo run
```

在浏览器访问：
- `http://127.0.0.1:7878/` → 显示 hello.html
- `http://127.0.0.1:7878/sleep` → 等待 5 秒后显示 hello.html（期间其他请求不受影响）

## 147.5 与第 83 章的关系

本章是第 83 章（异步 I/O）在最终项目 Web 服务器中的应用。如果你需要了解 `TcpListener`、`TcpStream`、`AsyncReadExt`、`AsyncWriteExt` 等异步 I/O 基础的完整介绍，请参考第 83 章。

## 147.6 练习

### 练习 1：异步 Web 服务器

编写并运行上面的异步 Web 服务器，使用浏览器访问不同路径，确认响应正确。

### 练习 2：并发压力测试

同时打开多个浏览器标签页访问 `/sleep` 路径，确认请求能并发处理，不会互相阻塞。

### 练习 3：与多线程版本对比

分别运行第 146 章（多线程）和第 147 章（异步）的服务器，同时访问多个 `/sleep` 路径，观察响应时间的差异。

### 练习 4：添加新路径

添加一个 `/about` 路径，返回关于页面，确认异步服务器能正确处理多个路径。

## 参考

- [第 83 章：异步 I/O](../21-异步运行时与实践/83-异步-io.md)
- [Tokio 官方文档](https://docs.rs/tokio)
- [The Rust Asynchronous Programming Book](https://rust-lang.github.io/async-book/)
- [The Rust Programming Language - 构建多线程 Web 服务器](https://doc.rust-lang.org/book/ch20-02-multithreaded.md)
