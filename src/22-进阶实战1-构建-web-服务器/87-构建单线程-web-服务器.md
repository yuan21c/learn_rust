# 第 87 章 章：构建单线程 Web 服务器

&gt; **本章目标**：理解 Web 服务器的基本工作原理，掌握使用 `std::net::TcpListener` 监听 TCP 连接，解析 HTTP 请求，构造 HTTP 响应，能编写一个能处理多个请求的单线程 Web 服务器。

本章通过从零构建一个单线程 Web 服务器，讲解网络编程和 HTTP 协议的基本概念。虽然单线程服务器一次只能处理一个请求，但它是理解多线程和异步服务器的基础。

## 87.1 Web 服务器的工作原理

Web 服务器的基本流程：

1. 监听一个 TCP 端口（如 7878）
2. 接收客户端的 TCP 连接
3. 读取客户端发送的 HTTP 请求
4. 解析请求，确定要返回的资源
5. 构造 HTTP 响应并发送回客户端
6. 关闭连接，等待下一个请求

## 87.2 监听 TCP 连接

使用 `std::net::TcpListener` 监听端口：

```rust,playable
use std::net::TcpListener;
use std::io::{Read, Write};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("服务器启动，监听 127.0.0.1:7878");

    for stream in listener.incoming() {
        let mut stream = stream.unwrap();
        println!("连接已建立！");

        let mut buffer = [0; 1024];
        stream.read(&mut buffer).unwrap();

        let request = String::from_utf8_lossy(&buffer);
        println!("收到请求：\n{}", request);

        let response = "HTTP/1.1 200 OK\r\n\r\nHello, World!";
        stream.write(response.as_bytes()).unwrap();
        stream.flush().unwrap();
    }
}
```

### 关键点

- `TcpListener::bind("127.0.0.1:7878")` 绑定本地地址和端口
- `listener.incoming()` 返回一个迭代器，每次接受一个新连接
- `stream.read(&mut buffer)` 读取客户端发送的数据
- `stream.write(response.as_bytes())` 发送响应回客户端

## 87.3 解析 HTTP 请求

HTTP 请求的基本格式：

```
GET / HTTP/1.1\r\n
Host: 127.0.0.1:7878\r\n
\r\n
```

第一行包含方法、路径和协议版本。我们可以解析第一行来确定客户端请求的资源：

```rust,playable
use std::net::TcpListener;
use std::io::{Read, Write};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();

    for stream in listener.incoming() {
        let mut stream = stream.unwrap();
        let mut buffer = [0; 1024];
        stream.read(&mut buffer).unwrap();

        let request = String::from_utf8_lossy(&buffer);
        let request_line = request.lines().next().unwrap_or("");
        
        // 解析请求行：GET /path HTTP/1.1
        let parts: Vec<&str> = request_line.split_whitespace().collect();
        let method = parts.get(0).copied().unwrap_or("");
        let path = parts.get(1).copied().unwrap_or("/");

        println!("{} {}", method, path);

        // 根据路径返回不同内容
        let (status_line, content) = if path == "/" {
            ("HTTP/1.1 200 OK", "<h1>首页</h1><p>欢迎访问我的 Web 服务器！</p>")
        } else if path == "/about" {
            ("HTTP/1.1 200 OK", "<h1>关于我们</h1><p>这是一个简单的 Rust Web 服务器。</p>")
        } else {
            ("HTTP/1.1 404 NOT FOUND", "<h1>404 未找到</h1>")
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
}
```

## 87.4 HTTP 响应格式

HTTP 响应的基本格式：

```
HTTP/1.1 200 OK\r\n
Content-Length: 12\r\n
\r\n
Hello, World!
```

- **状态行**：协议版本 + 状态码 + 状态描述
- **响应头**：如 `Content-Length`（响应体字节长度）、`Content-Type`（内容类型）
- **空行**：`\r\n` 分隔响应头和响应体
- **响应体**：实际返回的内容

### 常见状态码

| 状态码 | 含义 |
|--------|------|
| 200 OK | 请求成功 |
| 404 Not Found | 资源不存在 |
| 500 Internal Server Error | 服务器错误 |

## 87.5 单线程服务器的局限性

单线程服务器一次只能处理一个请求。如果一个请求处理耗时较长（如读取大文件、查询数据库），其他客户端的请求必须等待，导致响应延迟。

这正是下一章（第 88 章）引入多线程的原因：使用线程池并发处理多个请求。

## 87.6 练习

### 练习 1：基本 HTTP 服务器

编写一个单线程 Web 服务器，监听 7878 端口，对任何请求都返回 "Hello, World!"。使用浏览器访问 `http://127.0.0.1:7878` 验证。

### 练习 2：路由解析

扩展服务器，根据请求路径返回不同内容：
- `/` → 首页
- `/about` → 关于页面
- 其他 → 404 页面

### 练习 3：添加响应头

在响应中添加 `Content-Type: text/html; charset=utf-8` 响应头，确认浏览器正确渲染 HTML。

### 练习 4：请求日志

在服务器控制台打印每个请求的方法、路径和客户端地址。

## 小结

- `TcpListener` 监听 TCP 端口，`incoming()` 接受连接
- HTTP 请求由请求行、请求头和空行组成
- HTTP 响应包含状态行、响应头、空行和响应体
- 单线程服务器一次只能处理一个请求，存在并发局限

## 参考

- [The Rust Programming Language - 构建多线程 Web 服务器](https://doc.rust-lang.org/book/ch20-01-single-threaded.md) (注：官方书中相关项目)
- [Rust 标准库文档 - TcpListener](https://doc.rust-lang.org/std/net/struct.TcpListener.html)
- [HTTP 协议规范](https://developer.mozilla.org/zh-CN/docs/Web/HTTP)
