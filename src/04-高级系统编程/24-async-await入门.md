# 第 91 章：使用初印象

> **本章目标**：理解 Redis 的基本概念与数据模型，掌握使用 `redis` crate 连接 Redis 服务器，掌握基本的键值操作（SET、GET、DEL），能编写一个简单的 Redis 客户端程序进行读写操作。

Redis 是一个开源的内存数据结构存储，用作数据库、缓存和消息代理。支持字符串、哈希、列表、集合、有序集合等多种数据类型。本章介绍如何在 Rust 中使用 `redis` crate 连接和操作 Redis。

## 91.1 Redis 基本概念

Redis 的核心是键值对存储，所有数据都以键（key）访问。常见数据类型：

| 类型 | 说明 | 常用命令 |
|------|------|---------|
| 字符串 | 最基本的类型，可存储文本、二进制 | SET, GET, DEL |
| 哈希 | 字段-值对的映射 | HSET, HGET, HGETALL |
| 列表 | 字符串列表，双向链表 | LPUSH, RPUSH, LPOP, RPOP |
| 集合 | 无序字符串集合 | SADD, SMEMBERS, SISMEMBER |
| 有序集合 | 带分数的有序集合 | ZADD, ZRANGE, ZSCORE |

Redis 操作是原子的，适合作为缓存、计数器、会话存储等场景。

## 91.2 添加 redis 依赖

在 `Cargo.toml` 中添加：

```toml
[dependencies]
redis = "0.23"
tokio = { version = "1", features = ["full"] }
```

## 91.3 连接 Redis

使用 `redis::Client` 创建连接客户端，使用 `get_async_connection()` 获取异步连接：

```rust,playable
use redis::AsyncCommands;

#[tokio::main]
async fn main() -> redis::RedisResult<()> {
    let client = redis::Client::open("redis://127.0.0.1:6379/")?;
    let mut con = client.get_async_connection().await?;

    // 设置键值
    con.set("my_key", "hello world").await?;

    // 读取键值
    let value: String = con.get("my_key").await?;
    println!("my_key = {}", value);

    Ok(())
}
```

### 关键点

- `redis::Client::open(url)` 创建客户端，URL 格式为 `redis://[密码@]主机:端口/数据库`
- `get_async_connection()` 获取异步连接，返回 `redis::aio::Connection`
- `AsyncCommands` trait 提供 `set`、`get`、`del` 等方法
- 函数返回 `redis::RedisResult<()>`，错误处理使用 `?` 算子

## 91.4 基本键值操作

### SET / GET

```rust,playable
use redis::AsyncCommands;

#[tokio::main]
async fn main() -> redis::RedisResult<()> {
    let client = redis::Client::open("redis://127.0.0.1:6379/")?;
    let mut con = client.get_async_connection().await?;

    // SET
    con.set("greeting", "hello").await?;
    
    // GET
    let val: String = con.get("greeting").await?;
    println!("greeting: {}", val);

    Ok(())
}
```

### DEL（删除键）

```rust
let deleted: bool = con.del("greeting").await?;
println!("删除成功：{}", deleted);
```

### INCR（原子递增）

```rust
let count: i32 = con.incr("counter", 1).await?;
println!("计数器：{}", count);
```

### 设置过期时间

```rust
// 设置键在 60 秒后过期
con.set_ex("session", "user123", 60).await?;
```

### 检查键是否存在

```rust
let exists: bool = con.exists("my_key").await?;
println!("键是否存在：{}", exists);
```

## 91.5 错误处理

`redis::RedisResult<T>` 是 `Result<T, RedisError>` 的类型别名。常见错误包括：

- 连接拒绝（Redis 服务器未启动）
- 认证失败（密码错误）
- 键不存在（GET 不存在的键）
- 类型错误（对错误类型的键执行操作）

使用 `?` 算子传播错误，或使用 `match` 处理具体错误：

```rust
match con.get("nonexistent").await {
    Ok(val) => println!("值：{}", val),
    Err(e) => eprintln!("错误：{}", e),
}
```

## 91.6 练习

### 练习 1：连接 Redis

编写一个程序，连接本地 Redis 服务器，设置一个键 `test_key` 为 `hello`，然后读取并打印。

### 练习 2：计数器

使用 `INCR` 命令实现一个原子计数器，连续递增 5 次并打印每次的值。

### 练习 3：过期时间

设置一个键及其过期时间（如 5 秒），读取值确认存在，等待超过过期时间后再次读取，确认键已过期（返回 `None`）。

### 练习 4：多键操作

设置多个键值对，然后使用 `MGET` 一次获取多个键的值。

## 小结

- Redis 是内存键值数据库，支持多种数据类型
- `redis` crate 提供异步 Redis 客户端，需配合 Tokio 运行时
- `redis::Client::open()` 创建客户端，`get_async_connection()` 获取连接
- `AsyncCommands` trait 提供 `set`、`get`、`del`、`incr` 等方法
- 函数返回 `RedisResult<T>`，使用 `?` 算子处理错误

## 参考

- [redis crate 文档](https://docs.rs/redis)
- [Redis 官方文档](https://redis.io/documentation)
- [Tokio 官方文档](https://docs.rs/tokio)
