# 第 48 章：Arc<T> 与多线程共享所有权

> **本章目标**：理解 `Arc<T>` 原子引用计数智能指针，掌握 `Arc` 在多线程间安全共享数据的用法，了解 `Arc` 与 `Rc<T>` 的区别，了解 `Arc` 循环引用同样会导致内存泄漏，能使用 `Arc<Mutex<T>>` 或 `Arc<RwLock<T>>` 在多线程中共享可变数据。

`Rc<T>` 提供单线程内的引用计数共享所有权，但它不是线程安全的。当需要在多个线程之间共享数据的所有权时，Rust 提供了 `Arc<T>`（Atomic Reference Counted，原子引用计数）。`Arc` 使用原子操作来管理引用计数，因此可以安全地在线程之间克隆和传递。

## 48.1 Arc<T> 基础用法

`Arc<T>` 的 API 与 `Rc<T>` 几乎完全相同，区别在于引用计数的增减使用原子操作，因此 `Arc<T>` 实现了 `Send` 和 `Sync`，可以跨线程传递。

```rust,playable
use std::sync::Arc;

fn main() {
    let a = Arc::new(String::from("hello"));
    let b = Arc::clone(&a);

    println!("a 的值：{}", a);
    println!("b 的值：{}", b);
    println!("强引用计数：{}", Arc::strong_count(&a)); // 2
}
```

## 48.2 Arc 与 Rc 的区别

| 特性 | `Rc<T>` | `Arc<T>` |
|------|---------|----------|
| 安全线程 | 单线程 | 多线程 |
| 引用计数 | 普通整数操作 | 原子操作 |
| 性能 | 略高（无原子开销） | 略低（有原子开销） |
| `Send` / `Sync` | 未实现 | 已实现 |
| 适用场景 | 单线程共享所有权 | 多线程共享所有权 |

**关键区别**：`Rc<T>` 不实现 `Send` 和 `Sync`，因此不能跨线程传递；`Arc<T>` 实现了 `Send` 和 `Sync`，可以在多个线程间安全共享。

由于原子操作比普通整数操作有额外开销，如果确定只在单线程中使用，应优先选择 `Rc<T>` 以获得更好的性能。

## 48.3 在多线程中共享数据

使用 `Arc` 可以将数据的所有权共享给多个线程，每个线程持有一个 `Arc` 的克隆：

```rust,playable
use std::sync::Arc;
use std::thread;

fn main() {
    let data = Arc::new(vec![1, 2, 3, 4, 5]);
    let mut handles = vec![];

    for i in 0..3 {
        let data_clone = Arc::clone(&data);
        let handle = thread::spawn(move || {
            println!("线程 {} 读取数据：{:?}", i, data_clone);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("主线程读取数据：{:?}", data);
}
```

每个线程都持有 `data` 的一个独立 `Arc` 克隆，引用计数会相应增加。当所有线程结束并释放各自的 `Arc` 后，数据才会被真正释放。

## 48.4 共享可变数据：Arc<Mutex<T>> / Arc<RwLock<T>>

`Arc<T>` 本身只提供不可变访问（通过 `&T`）。如果需要在多线程中修改共享数据，需要将 `Arc` 与 `Mutex<T>` 或 `RwLock<T>` 组合：

```rust,playable
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter_clone = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter_clone.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("计数器最终值：{}", *counter.lock().unwrap()); // 10
}
```

`Mutex<T>` 确保同一时间只有一个线程可以修改数据，配合 `Arc` 实现多线程安全的可变共享。

## 48.5 Arc 循环引用同样会导致内存泄漏

`Arc<T>` 使用原子引用计数，但循环引用问题与 `Rc<T>` 相同：如果两个或多个 `Arc` 互相引用，引用计数永远不会归零，数据不会被释放，导致内存泄漏。

在多线程场景中打破循环，可以使用 `std::sync::Weak<T>`（`Arc` 的弱引用版本），用法与 `Rc::downgrade` 类似：

```rust,playable
use std::sync::{Arc, Weak};
use std::thread;

struct Node {
    value: i32,
    parent: std::sync::Mutex<Option<Weak<Node>>>,
}

fn main() {
    let child = Arc::new(Node {
        value: 3,
        parent: std::sync::Mutex::new(None),
    });
    let parent = Arc::new(Node {
        value: 5,
        parent: std::sync::Mutex::new(None),
    });

    *child.parent.lock().unwrap() = Some(Arc::downgrade(&parent));

    // parent 拥有 child，child 通过 Weak 指向 parent，不形成强引用循环
    drop(parent); // parent 可以被释放
    assert!(child.parent.lock().unwrap().upgrade().is_none());
}
```

## 48.6 练习

### 练习 1：Arc 基础

编写一个程序，创建 `Arc::new(42)`，使用 `Arc::clone` 创建一个副本，打印强引用计数。

### 练习 2：多线程共享计数器

使用 `Arc<Mutex<i32>>` 在 5 个线程中共享一个计数器，每个线程递增 100 次，验证最终值为 500。

### 练习 3：Arc 与 Rc 的线程安全对比

尝试将 `Rc<T>` 放入 `thread::spawn` 中，观察编译错误；然后将其替换为 `Arc<T>`，观察编译通过。

### 练习 4：使用 Weak 打破 Arc 循环引用

创建两个互相引用的结构体（使用 `Arc<Mutex<>>`），不使用 `Weak`，观察内存泄漏；然后将一方改为 `Weak`，确认数据可以正常释放。

## 小结

- `Arc<T>` 是原子引用计数智能指针，线程安全，可跨线程共享所有权
- `Arc<T>` 与 `Rc<T>` API 相似，但引用计数操作使用原子操作
- 单线程场景优先使用 `Rc<T>`，多线程场景使用 `Arc<T>`
- 需要共享可变数据时，使用 `Arc<Mutex<T>>` 或 `Arc<RwLock<T>>`
- `Arc` 循环引用同样会导致内存泄漏，可使用 `Weak<T>` 打破循环

## 参考

- [The Rust Programming Language - 并发共享状态](https://doc.rust-lang.org/book/ch16-03-shared-state.html)
- [Rust 标准库文档 - Arc](https://doc.rust-lang.org/std/sync/struct.Arc.html)
- [Rust 标准库文档 - Weak](https://doc.rust-lang.org/std/sync/struct.Weak.html)
- [Rust 标准库文档 - Mutex](https://doc.rust-lang.org/std/sync/struct.Mutex.html)
