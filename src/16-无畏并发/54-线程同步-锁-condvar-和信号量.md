# 第 54 章：线程同步：锁、Condvar 和信号量

&gt; **本章目标**：理解线程同步的概念，掌握 `Mutex<T>` 互斥锁的使用，理解 `Arc<Mutex<T>>` 实现多线程共享可变数据，掌握 `Condvar` 条件变量用于线程间协作，了解信号量的基本概念，能编写线程安全的共享数据访问代码。

当多个线程需要共享可变数据时，需要同步机制防止数据竞争。Rust 标准库提供 `Mutex<T>`（互斥锁）和 `Condvar`（条件变量）等同步原语。

## 54.1 Mutex&lt;T&gt; 互斥锁

`Mutex<T>`（mutual exclusion，互斥）确保同一时间只有一个线程可以访问内部数据。访问数据需要先调用 `lock()` 获取锁，返回 `MutexGuard<T>` 智能指针，自动解引用访问数据，离开作用域时自动释放锁。

```rust,playable
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(5);

    {
        let mut num = m.lock().unwrap();
        *num = 6;
    } // 锁自动释放

    println!("m = {:?}", m);
}
```

### Mutex 的常用方法

| 方法 | 说明 |
|------|------|
| `new(t: T)` | 创建 Mutex |
| `lock(&self)` | 获取锁，阻塞直到可用，返回 `LockResult<MutexGuard<T>>` |
| `try_lock(&self)` | 尝试获取锁，不阻塞，立即返回 `Result` |

## 54.2 Arc&lt;Mutex&lt;T&gt;&gt;：多线程共享可变数据

`Mutex<T>` 本身不能在线程间共享（`Mutex<T>` 不实现 `Send`，除非 `T: Send`）。要在多个线程间共享可变数据，通常组合使用 `Arc<T>`（原子引用计数）和 `Mutex<T>`：

```rust,playable
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("结果：{}", *counter.lock().unwrap()); // 10
}
```

这里：
- `Arc` 允许多个线程共享同一个 `Mutex` 的所有权
- `Mutex` 确保同一时间只有一个线程修改计数器
- 每个线程克隆 `Arc`，增加引用计数

## 54.3 死锁（Deadlock）

如果多个线程分别持有多个锁，且等待对方释放锁，就会发生死锁，程序永久阻塞。避免死锁的建议：

1. 固定锁的获取顺序（所有线程以相同顺序获取锁）
2. 尽量减少持有锁的时间
3. 避免在持有锁时调用可能再次获取锁的代码

```rust,playable
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let data1 = Arc::new(Mutex::new(5));
    let data2 = Arc::new(Mutex::new(10));

    let data1_clone = Arc::clone(&data1);
    let data2_clone = Arc::clone(&data2);
    let handle1 = thread::spawn(move || {
        let r1 = data1_clone.lock().unwrap();
        thread::sleep(std::time::Duration::from_millis(10));
        let r2 = data2_clone.lock().unwrap(); // 可能死锁
        *r1 += *r2;
    });

    let data1_clone2 = Arc::clone(&data1);
    let data2_clone2 = Arc::clone(&data2);
    let handle2 = thread::spawn(move || {
        let r2 = data2_clone2.lock().unwrap();
        thread::sleep(std::time::Duration::from_millis(10));
        let r1 = data1_clone2.lock().unwrap(); // 可能死锁
        *r2 += *r1;
    });

    handle1.join().unwrap();
    handle2.join().unwrap();
}
```

上面的代码可能发生死锁：handle1 持有 data1 等待 data2，handle2 持有 data2 等待 data1。避免方法是两个线程都以相同顺序获取锁（先 data1 后 data2）。

## 54.4 Condvar 条件变量

`Condvar`（条件变量）用于线程间协作，一个线程可以等待某个条件满足，另一个线程在条件满足时通知等待的线程。

`Condvar` 总是与 `Mutex` 配合使用：

```rust,playable
use std::sync::{Arc, Mutex, Condvar};
use std::thread;

fn main() {
    let data = Arc::new((Mutex::new(false), Condvar::new()));
    let data_clone = Arc::clone(&data);

    let handle = thread::spawn(move || {
        let (lock, cvar) = &*data_clone;
        let mut started = lock.lock().unwrap();
        *started = true;
        cvar.notify_one(); // 通知等待的线程
    });

    let (lock, cvar) = &*data;
    let mut started = lock.lock().unwrap();
    while !*started {
        started = cvar.wait(started).unwrap(); // 释放锁并等待，被通知后重新获取锁
    }
    println!("条件满足，继续执行");
}

handle.join().unwrap();
```

### Condvar 常用方法

| 方法 | 说明 |
|------|------|
| `wait(&self, guard: MutexGuard<T>)` | 释放锁并等待，被通知后重新获取锁并返回新的 `MutexGuard` |
| `notify_one(&self)` | 唤醒一个等待的线程 |
| `notify_all(&self)` | 唤醒所有等待的线程 |

`wait` 会在等待时自动释放锁，允许其他线程获取锁并修改数据；被通知后重新获取锁。

## 54.5 信号量（Semaphore）

标准库不直接提供信号量，但可以使用第三方 crate（如 `tokio::sync::Semaphore` 或 `crossbeam::sync::WaitGroup`）实现。信号量用于限制同时访问某个资源的线程数量。

标准库中可用 `Mutex` 配合 `Condvar` 手动实现简单的信号量逻辑，或在异步章节（第 82 章）介绍 Tokio 的信号量。

## 54.6 同步原语选择

| 原语 | 适用场景 |
|------|---------|
| `Mutex<T>` | 保护少量数据，短时间持有锁 |
| `Arc<Mutex<T>>` | 多线程共享可变数据 |
| `Condvar` | 线程间等待某个条件满足 |
| `RwLock<T>` | 读多写少的场景（允许多个读取者，一个写者） |
| `Atomic` 类型 | 无锁的原子操作（第 55 章） |

## 54.7 练习

### 练习 1：Mutex 基础

编写一个程序，创建 `Mutex::new(0)`，在多个线程中对其加 1，使用 `Arc` 共享，最后打印结果。

### 练习 2：死锁演示

编写一个可能发生死锁的程序（两个线程以不同顺序获取两个锁），运行并观察程序卡死；然后修改为相同顺序获取锁，确认死锁消失。

### 练习 3：Condvar 生产者-消费者

编写一个简单的生产者-消费者程序，使用 `Mutex<bool>` 和 `Condvar` 实现：生产者设置标志并通知，消费者等待标志为 true 后处理。

### 练习 4：共享计数器

编写一个程序，启动 5 个线程，每个线程向共享计数器加 100 次，使用 `Arc<Mutex<i32>>` 保护，最终结果应为 500。

## 小结

- `Mutex<T>` 确保同一时间只有一个线程访问内部数据，通过 `lock()` 获取锁
- `Arc<Mutex<T>>` 是多线程共享可变数据的常见模式
- 锁的获取顺序不一致可能导致死锁，应固定锁获取顺序
- `Condvar` 用于线程间等待条件，总是与 `Mutex` 配合使用
- `Condvar::wait()` 会在等待时释放锁，被通知后重新获取锁

## 参考

- [The Rust Programming Language - 无畏并发](https://doc.rust-lang.org/book/ch16-00-concurrency.html)
- [Rust By Example - 同步](https://doc.rust-lang.org/rust-by-example/std_misc/threads.html)
- [Rust 标准库文档 - Mutex](https://doc.rust-lang.org/std/sync/struct.Mutex.html)
- [Rust 标准库文档 - Condvar](https://doc.rust-lang.org/std/sync/struct.Condvar.html)
