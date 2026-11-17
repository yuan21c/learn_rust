# 第 55 章：Atomic 原子操作与内存顺序

&gt; **本章目标**：理解原子操作的概念与作用，掌握 `std::sync::atomic` 中常见原子类型（`AtomicBool`、`AtomicIsize`、`AtomicUsize` 等）的用法，理解内存顺序（`Relaxed`、`Release`、`Acquire`、`AcqRel`、`SeqCst`），能编写无锁的线程安全计数器和标志位。

原子操作（Atomic）是一种无锁的同步机制，操作在硬件层面保证不可分割，适用于简单的共享状态（如计数器、布尔标志）。Rust 标准库在 `std::sync::atomic` 模块中提供了原子类型。

## 55.1 原子类型概览

常见原子类型：

| 类型 | 存储值 | 常用方法 |
|------|--------|----------|
| `AtomicBool` | `bool` | `load`, `store`, `swap`, `compare_exchange` |
| `AtomicIsize` | `isize` | `fetch_add`, `fetch_sub`, `load`, `store` |
| `AtomicUsize` | `usize` | `fetch_add`, `fetch_sub`, `load`, `store` |
| `AtomicI32` / `AtomicU32` | `i32` / `u32` | 同上 |
| `AtomicI64` / `AtomicU64` | `i64` / `u64` | 同上 |
| `AtomicPtr<T>` | `*mut T` | `load`, `store`, `swap`, `compare_exchange` |

所有原子类型都实现了 `Sync`，可以安全地在线程间共享。

## 55.2 基本用法：原子计数器

`fetch_add` 返回修改前的值，并原子地增加：

```rust,playable
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            for _ in 0..100 {
                counter.fetch_add(1, Ordering::Relaxed);
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("结果：{}", counter.load(Ordering::Relaxed)); // 1000
}
```

### 常用原子操作

| 方法 | 说明 |
|------|------|
| `load(ordering)` | 读取当前值 |
| `store(val, ordering)` | 写入新值 |
| `fetch_add(val, ordering)` | 原子加，返回旧值 |
| `fetch_sub(val, ordering)` | 原子减，返回旧值 |
| `fetch_and(val, ordering)` | 原子按位与，返回旧值 |
| `fetch_or(val, ordering)` | 原子按位或，返回旧值 |
| `fetch_xor(val, ordering)` | 原子按位异或，返回旧值 |
| `swap(val, ordering)` | 交换值，返回旧值 |
| `compare_exchange(current, new, success, failure)` | 比较并交换（CAS） |

## 55.3 内存顺序（Memory Ordering）

内存顺序定义了原子操作对其他内存访问的约束程度，从弱到强依次为：

| 内存顺序 | 说明 | 强度 |
|---------|------|------|
| `Relaxed` | 仅保证操作本身的原子性，不排序其他内存访问 | 最弱 |
| `Release` | 释放语义：当前线程的写入对后续获得此值的线程可见 | 中等 |
| `Acquire` | 获取语义：当前线程能看到其他线程释放后的写入 | 中等 |
| `AcqRel` | 同时具备获取和释放语义 | 中等 |
| `SeqCst` | 顺序一致性：所有线程观察到的操作顺序一致 | 最强 |

### 内存顺序选择建议

| 场景 | 推荐内存顺序 |
|------|-----------|
| 简单计数器、统计量 | `Relaxed` |
| 发布-订阅模式（发布数据后设置标志，消费者读标志后读数据） | 发布端 `Release`，接收端 `Acquire` |
| 锁的实现、无锁数据结构 | `AcqRel` 或 `SeqCst` |
| 不确定时 | `SeqCst`（最安全，但性能开销最大） |

### 示例：发布-订阅

```rust,playable
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    let data = Arc::new(AtomicBool::new(false));
    let data_clone = Arc::clone(&data);

    let producer = thread::spawn(move || {
        // 写入数据
        // ...
        // 发布：使用 Release 确保数据写入对后续 Acquire 可见
        data_clone.store(true, Ordering::Release);
    });

    let consumer = thread::spawn(move || {
        // 获取：使用 Acquire 确保能看到生产者写入的数据
        while !data.load(Ordering::Acquire) {
            thread::yield_now();
        }
        // 读取数据
    });

    producer.join().unwrap();
    consumer.join().unwrap();
}
```

## 55.4 原子操作与 Mutex 的对比

| 特性 | 原子操作 | Mutex |
|------|---------|-------|
| 适用数据 | 简单标量（bool、整数等） | 任意类型 |
| 锁竞争 | 无锁，无阻塞 | 可能阻塞，有锁竞争开销 |
| 性能 | 高 | 较低 |
| 复杂度 | 需理解内存顺序 | 简单易用 |
| 适用场景 | 计数器、标志位、无锁数据结构 | 复杂数据结构、长临界区 |

**建议**：简单场景优先使用原子操作，复杂场景使用 `Mutex`。

## 55.5 练习

### 练习 1：原子计数器

编写一个程序，使用 `AtomicUsize` 和 `Ordering::Relaxed` 实现一个多线程安全的计数器，启动 10 个线程，每个线程加 1000 次，最终结果应为 10000。

### 练习 2：原子布尔标志

编写一个程序，使用 `AtomicBool` 作为“就绪”标志。生产者线程完成初始化后设置标志为 true（使用 `Release`），消费者线程循环检查标志（使用 `Acquire`），标志为 true 后继续执行。

### 练习 3：compare_exchange

编写一个程序，使用 `compare_exchange` 实现“只有当值为预期值时才更新”的原子操作，验证成功和失败两种情况。

### 练习 4：Relaxed vs SeqCst 性能思考

思考：在只需要原子计数的场景下，使用 `Ordering::SeqCst` 而不是 `Ordering::Relaxed` 会有什么影响？（提示：`SeqCst` 强制全局操作顺序，可能引入内存屏障，性能开销更大）

## 小结

- 原子操作是无锁的同步机制，适用于简单的共享状态
- `std::sync::atomic` 提供 `AtomicBool`、`AtomicUsize` 等原子类型
- `fetch_add`、`load`、`store`、`compare_exchange` 等是常用原子操作
- 内存顺序从弱到强：`Relaxed`、`Release`、`Acquire`、`AcqRel`、`SeqCst`
- `Relaxed` 仅保证原子性，`Release`/`Acquire` 用于发布-订阅，`SeqCst` 最强但开销最大
- 简单场景优先原子操作，复杂场景使用 `Mutex`

## 参考

- [The Rust Programming Language - 无畏并发](https://doc.rust-lang.org/book/ch16-00-concurrency.html)
- [Rust By Example - 原子操作](https://doc.rust-lang.org/rust-by-example/std_misc/atomic.html)
- [Rust 标准库文档 - AtomicUsize](https://doc.rust-lang.org/std/sync/atomic/struct.AtomicUsize.html)
- [Rust 标准库文档 - Ordering](https://doc.rust-lang.org/std/sync/atomic/enum.Ordering.html)
