# 第 23 章：Future/Waker/执行器

> **本章深度**：L3 高级机制与工程实践
> **前置要求**：第 13 章生命周期、第 51 章 Pin/Unpin、第 24 章 async/await入门
> **require**：Rust 1.36+ (Future 稳定)
> **后续关联**：第 24 章 Tokio 实战、第 25 章 Stream、专题库/Waker 实现

---

## Problem：为什么需要 Future/Waker/执行器？

### 核心痛点：阻塞 I/O 的资源浪费

| 模式 | 优势 | 致命缺陷 |
|------|------|----------|
| 同步阻塞 I/O | 简单直观 | 线程阻塞、上下文切换开销大、无法支撑高并发 |
| 回调地狱 | 非阻塞 | 代码碎片化、错误处理困难、控制流倒置 |
| 多线程 | 并行 | 线程开销大、同步复杂、难以扩展到万级连接 |

### 如果没有 Future/Waker/执行器会怎样？

- 无法实现零成本的异步编程
- 无法在单线程支撑万级并发连接
- 无法统一处理 I/O、定时器、信号等异步事件

---

## Motivation：异步编程的核心抽象

### 设计目标

1. **零成本抽象**：Future 编译为状态机，运行时零开销
2. **可组合性**：Future 可组合（`join!`、`select!`、`try_join!`）
3. **可驱动性**：Waker 让执行器知道何时轮询
4. **可扩展性**：自定义执行器、自定义 Waker

### 核心洞察

**Future = 惰性状态机**。Future 不会自动运行，必须被执行器轮询。Waker 是执行器与 Future 之间的通知机制。

---

## Mechanism：Future/Waker/执行器的核心机制

### Future Trait 定义

```rust
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

### Poll 枚举

```rust
pub enum Poll<T> {
    Ready(T),    // 计算完成，返回结果 T
    Pending,     // 计算未完成，稍后再轮询
}
```

### Context 与 Waker

```rust
use std::task::{Context, Poll, Waker};

fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
    let waker = cx.waker();  // 获取 Waker
    // 当异步操作完成时，调用 waker.wake()
}
```

### Waker 的作用

```
Future 状态机
      │
      ▼
   poll()
      │
      ├── Ready(value) ──► 执行器获取结果
      │
      └── Pending
            │
            ▼
      注册 waker 到事件源（IO、定时器、信号等）
            │
            ▼
      事件发生 → waker.wake() → 执行器重新轮询
```

### 手写 Future 示例：定时器

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};
use std::thread;

struct TimerFuture {
    start_time: Instant,
    duration: Duration,
}

impl TimerFuture {
    fn new(duration: Duration) -> Self {
        TimerFuture {
            start_time: Instant::now(),
            duration,
        }
    }
}

impl Future for TimerFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if Instant::now() >= self.start_time + self.duration {
            Poll::Ready(())
        } else {
            // Safety: 克隆 waker，在新线程中唤醒
            let waker = cx.waker().clone();
            let duration = self.duration;
            let start_time = self.start_time;
            thread::spawn(move || {
                thread::sleep(duration);
                waker.wake();
            });
            Poll::Pending
        }
    }
}
```

---

## Usage：Future/Waker/执行器常见模式

### 组合 Future

```rust
use futures::future::{join, select, try_join};

// 并发执行
let (a, b) = join(future_a(), future_b()).await;

// 竞态：任一完成即返回
let result = select(future_a(), future_b()).await;

// 错误传播
let result = try_join(fallible_a(), fallible_b()).await;
```

### 异步块与 async/await

```rust
async fn fetch_data() -> Result<String, Error> {
    let response = reqwest::get("https://api.example.com").await?;
    response.text().await
}

async fn main() {
    let data = fetch_data().await?;
}
```

### 手动实现执行器（简化版）

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
use std::sync::{Arc, Mutex};
use std::task::Waker;
use std::collections::VecDeque;

struct SimpleExecutor {
    tasks: VecDeque<Arc<Task>>,
}

struct Task {
    future: Mutex<Pin<Box<dyn Future<Output = ()> + Send>>>,
    waker: Waker,
}

impl SimpleExecutor {
    fn spawn(&self, future: impl Future<Output = ()> + Send + 'static) {
        // 创建 Task 并加入队列
    }

    fn run(&self) {
        while let Some(task) = self.tasks.pop_front() {
            let waker = task.waker.clone();
            let mut cx = Context::from_waker(&waker);
            let mut future = task.future.lock().unwrap();
            let _ = future.as_mut().poll(&mut cx);
        }
    }
}
```

---

## Trade-offs：异步编程的代价与边界

| 维度 | 优势 | 代价/限制 |
|------|------|-----------|
| 并发性能 | 单线程万级连接 | 复杂性显著增加 |
| 资源利用 | 极高（无阻塞） | 调试困难、栈追踪断裂 |
| 组合性 | 强大的组合子 | 学习曲线极陡峭 |
| 生态 | Tokio/async-stdio 成熟 | 版本兼容性问题 |

### 适用 vs 避免

- **适用**：高并发 I/O、Web 服务、网关、实时系统
- **避免**：CPU 密集型计算、简单脚本、团队无异步经验

---

## Practice：实践验证

### 知识点练习（L1）：手写 Future

**目标**：实现一个简单的 `Delay` Future

**任务**：
1. 实现 `Delay { duration: Duration }` 实现 `Future<Output = ()>`
2. 使用 `thread::spawn` + `Waker` 实现定时唤醒
3. 在 `main` 中使用 `async/await` 调用

**验收**：
- [ ] 编译通过
- [ ] 运行正确：打印 "start" → 等待 1 秒 → 打印 "done"
- [ ] 能解释 `Pin` 为什么必须用于 `Future::poll`

### 进阶挑战（L2）：自定义 Waker

**目标**：实现一个打印日志的自定义 `Waker`

```rust
struct LoggingWaker {
    inner: Waker,
    name: String,
}
```

**验收**：
- [ ] 编译通过
- [ ] 能解释 `Waker::wake()` 如何触发重新轮询

### 常见错误诊断

```rust,compile_fail
async fn bad() {
    let x = 5;
    let y = async { x + 1 }.await; // 错误：x 不满足 'static
}
```