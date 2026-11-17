# 第 99 章 章：类似迭代器的 Stream

&gt; **本章目标**：理解 `Stream` trait 的概念与作用，掌握 `StreamExt` 扩展 trait 的常用方法（`next`、`map`、`filter`、`take`、`for_each`、`collect`），理解流的创建与消费，能使用 `tokio_stream` 或 `futures` 处理异步流数据。

流（Stream）是异步编程中的“异步迭代器”，表示一系列随时间产生的值。与 `Iterator` 产出同步值不同，`Stream` 产出异步值，需要 `.await` 获取每个元素。

## 99.1 Stream trait 定义

`Stream` 定义在 `futures` 或 `tokio-stream` crate 中：

```rust
pub trait Stream {
    type Item;
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>>;
}
```

- `Item`：流产出的值类型
- `poll_next()`：尝试获取下一个值
  - `Poll::Ready(Some(item))`：有下一个值
  - `Poll::Ready(None)`：流结束
  - `Poll::Pending`：暂时无值，稍后再轮询

与 `Iterator` 的对比：

| 特性 | Iterator | Stream |
|------|---------|--------|
| 核心方法 | `next()` 同步返回 | `poll_next()` 异步返回 |
| 返回值 | `Option<Item>` | `Poll<Option<Item>>` |
| 适用场景 | 同步集合遍历 | 异步数据流（socket、通道、定时器） |

## 99.2 StreamExt 扩展 trait

`StreamExt` 提供了丰富的流适配器方法，类似于 `Iterator` 的方法：

| 方法 | 说明 |
|------|------|
| `next()` | 获取下一个值（返回 `Future`） |
| `map` | 转换每个元素 |
| `filter` | 过滤元素 |
| `take(n)` | 取前 n 个元素 |
| `skip(n)` | 跳过前 n 个元素 |
| `for_each` | 顺序消费所有元素 |
| `for_each_concurrent` | 并发消费所有元素 |
| `collect()` | 收集到集合 |
| `timeout()` | 设置超时 |

需要导入 `use tokio_stream::StreamExt;` 或 `use futures::stream::StreamExt;`。

## 99.3 创建流

### 使用 `futures::stream::iter`

```rust,playable
use futures::stream::{self, StreamExt};

#[tokio::main]
async fn main() {
    let mut stream = stream::iter(vec![1, 2, 3, 4, 5]);
    
    while let Some(item) = stream.next().await {
        println!("{}", item);
    }
}
```

### 使用 `tokio_stream::wrappers`

```rust
use tokio_stream::wrappers::IntervalStream;
use tokio::time::interval;

let stream = IntervalStream::new(interval(Duration::from_millis(100)));
```

## 99.4 消费流

### while let 循环

```rust,playable
use futures::stream::{self, StreamExt};

#[tokio::main]
async fn main() {
    let mut stream = stream::iter(vec![1, 2, 3]);
    
    while let Some(item) = stream.next().await {
        println!("{}", item);
    }
}
```

### for_each

```rust
use futures::stream::{self, StreamExt};

#[tokio::main]
async fn main() {
    let stream = stream::iter(vec![1, 2, 3, 4, 5]);
    
    stream.for_each(|item| async move {
        println!("{}", item);
    }).await;
}
```

### for_each_concurrent（并发消费）

```rust
use futures::stream::{self, StreamExt};

#[tokio::main]
async fn main() {
    let stream = stream::iter(vec![1, 2, 3, 4, 5]);
    
    stream.for_each_concurrent(5, |item| async move {
        println!("{}", item);
    }).await;
}
```

## 99.5 流的转换：map、filter

```rust,playable
use futures::stream::{self, StreamExt};

#[tokio::main]
async fn main() {
    let stream = stream::iter(vec![1, 2, 3, 4, 5, 6]);
    
    let result: Vec<_> = stream
        .filter(|x| async move { *x % 2 == 0 })
        .map(|x| async move { x * 10 })
        .collect()
        .await;
    
    println!("{:?}", result); // [20, 40, 60]
}
```

## 99.6 练习

### 练习 1：基本流消费

使用 `futures::stream::iter` 创建一个包含 1 到 5 的流，使用 `while let` 循环消费并打印每个元素。

### 练习 2：流转换

创建一个包含 1 到 10 的流，使用 `filter` 保留偶数，使用 `map` 乘以 2，最后 `collect` 到向量并打印。

### 练习 3：并发消费

使用 `for_each_concurrent` 并发处理流中的元素，每个元素休眠随机时间后打印。

### 练习 4：流结束检测

编写一个流，产生 3 个值后结束，验证 `next()` 在流结束后返回 `None`。

## 小结

- `Stream` 是异步迭代器，表示多个异步结果的序列
- `poll_next()` 返回 `Poll<Option<Item>>`，`None` 表示流结束
- `StreamExt` 提供 `next()`、`map()`、`filter()`、`for_each()`、`collect()` 等方法
- 流适合处理异步数据流（如网络 socket、通道、定时器）
- `Future` 表示单个异步结果，`Stream` 表示多个异步结果

## 参考

- [futures crate 文档 - Stream](https://docs.rs/futures/latest/futures/stream/trait.Stream.html)
- [tokio-stream crate 文档](https://docs.rs/tokio-stream)
- [The Rust Asynchronous Programming Book - Streams](https://rust-lang.github.io/async-book/)
