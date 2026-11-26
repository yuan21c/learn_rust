# 第 145 章：构建单线程 Web 服务器

> **本章目标**：在最终项目中构建单线程 Web 服务器，掌握 `TcpListener` 监听连接、解析 HTTP 请求、构造 HTTP 响应、处理多种路径，理解单线程服务器的并发局限，能编写一个可运行的单线程 Web 服务器。

单线程 Web 服务器的基础原理已在第 87 章（Web 服务器基础原理）详细介绍。本章侧重于在最终项目中构建可运行的单线程 Web 服务器，综合应用前面学习的网络编程、错误处理、集合类型等知识。

## 145.1 项目结构

```
web-server/
├── Cargo.toml
└── src/
    └── main.rs
```

## 145.2 完整代码实现

```rust,playable
use std::io::{Read, Write};
use std::net::TcpListener;
use std::fs;
use std::thread;
use std::time::Duration;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("服务器启动，监听 127.0.0.1:7878");

    for stream in listener.incoming() {
        let mut stream = stream.unwrap();

        let mut buffer = [0; 1024];
        stream.read(&mut buffer).unwrap();

        let get = b"GET / HTTP/1.1\r\n";
        let sleep = b"GET /sleep HTTP/1.1\r\n";

        let (status_line, filename) = if buffer.starts_with(get) {
            ("HTTP/1.1 200 OK", "hello.html")
        } else if buffer.starts_with(sleep) {
            thread::sleep(Duration::from_secs(5));
            ("HTTP/1.1 200 OK", "hello.html")
        } else {
            ("HTTP/1.1 404 NOT FOUND", "404.html")
        };

        let contents = fs::read_to_string(filename).unwrap_or_else(|_| {
            String::from("<h1>404 Not Found</h1>")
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
}
```

### 关键点

1. **`TcpListener::bind`**：监听本地 7878 端口
2. **`listener.incoming()`**：接受连接的迭代器，单线程逐个处理
3. **HTTP 请求解析**：检查请求行是否以 `GET /` 或 `GET /sleep` 开头
4. **HTTP 响应构造**：包含状态行、`Content-Length` 头、空行、响应体
5. **文件读取**：使用 `fs::read_to_string` 读取 HTML 文件

## 145.3 测试服务器

### 创建 HTML 文件

在项目根目录创建 `hello.html`：

```html
<!DOCTYPE html>
<html lang="zh-CN">
<head>
    <meta charset="UTF-8">
    <title>Hello</title>
</head>
<body>
    <h1>你好，世界！</h1>
    <p>这是我的第一个 Rust Web 服务器。</p>
</body>
</html>
```

创建 `404.html`：

```html
<!DOCTYPE html>
<html lang="zh-CN">
<head>
    <meta charset="UTF-8">
    <title>404</title>
</head>
<body>
    <h1>404 未找到</h1>
    <p>请求的页面不存在。</p>
</body>
</html>
```

### 运行和测试

```bash
cargo run
```

然后在浏览器访问：
- `http://127.0.0.1:7878/` → 显示 hello.html
- `http://127.0.0.1:7878/sleep` → 等待 5 秒后显示 hello.html
- `http://127.0.0.1:7878/other` → 显示 404.html

## 145.4 单线程服务器的局限性

单线程服务器一次只能处理一个请求。如果一个请求耗时较长（如 `/sleep` 路径休眠 5 秒），其他客户端的请求必须等待，导致响应延迟。

这正是下一章引入**多线程**的原因：使用线程池并发处理多个请求。

## 145.5 与第 87 章的关系

本章是第 87 章（Web 服务器基础原理）在最终项目中的应用。如果你需要了解 `TcpListener`、HTTP 请求/响应格式等基础概念的完整介绍，请参考第 87 章。

## 145.6 练习

### 练习 1：基本 Web 服务器

编写并运行上面的单线程 Web 服务器，使用浏览器访问不同路径，确认响应正确。

### 练习 2：添加新路径

添加一个 `/about` 路径，返回关于页面（`about.html`），包含个人简介信息。

### 练习 3：添加请求日志

在服务器控制台打印每个请求的时间戳、请求路径和客户端地址。

### 练习 4：自定义 404 页面

修改 404 响应，返回一个更友好的 HTML 页面，包含返回首页的链接。

## 参考

- [第 87 章：Web 服务器基础原理](../22-进阶实战1-构建-web-服务器/87-构建单线程-web-服务器.md)
- [The Rust Programming Language - 构建单线程 Web 服务器](https://doc.rust-lang.org/book/ch20-01-single-threaded.md)
- [Rust 标准库文档 - TcpListener](https://doc.rust-lang.org/std/net/struct.TcpListener.html)
- [HTTP 协议规范](https://developer.mozilla.org/zh-CN/docs/Web/HTTP)
