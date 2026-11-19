# 第 46 章：Rc&lt;T> 与 Arc&lt;T> 实现 1vN 所有权机制

> **本章目标**：理解 Rc&lt;T> 与 Arc&lt;T> 的概念与区别，掌握多所有者场景下的共享所有权，理解 Rc 仅适用于单线程、Arc 适用于多线程，掌握 `Rc::clone` 增加引用计数、`Rc::strong_count` 查看引用数，能在需要多个所有者时正确选择 Rc 或 Arc。

Rust 的所有权系统默认是每个值只有一个所有者。但在某些场景下，需要多个所有者共享同一个数据。此时可以使用引用计数智能指针 `Rc<T>`（单线程）和 `Arc<T>`（多线程）。

## 46.1 Rc&lt;T>：引用计数智能指针

`Rc<T>`（Reference Counted）通过引用计数实现多所有权。每当克隆一个 `Rc<T>`，引用计数加 1；每当一个 `Rc<T>` 离开作用域，引用计数减 1。当引用计数归零时，数据被释放。

```rust,playable
use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("hello"));
    println!("a 的引用计数：{}", Rc::strong_count(&a)); // 1

    let b = Rc::clone(&a); // 增加引用计数，不深拷贝数据
    println!("克隆后 a 的引用计数：{}", Rc::strong_count(&a)); // 2
    println!("b 的引用计数：{}", Rc::strong_count(&b)); // 2

    {
        let c = Rc::clone(&a);
        println!("c 加入后 a 的引用计数：{}", Rc::strong_count(&a)); // 3
    }
    println!("c 离开作用域后 a 的引用计数：{}", Rc::strong_count(&a)); // 2
}
```

### Rc 的特点

- **仅适用于单线程**：`Rc<T>` 不是线程安全的，不能在多线程之间共享
- **不可变引用**：`Rc<T>` 只允许不可变访问内部数据，如果需要修改，需配合 `RefCell<T>`（内部可变性，第 47 章）
- **clone 增加引用计数**：`Rc::clone(&a)` 不会深拷贝数据，只是增加引用计数

## 46.2 Arc&lt;T>：原子引用计数智能指针

`Arc<T>`（Atomic Reference Counted）是 `Rc<T>` 的多线程版本，使用原子操作管理引用计数，可以安全地在多线程之间共享。

```rust,playable
use std::sync::Arc;
use std::thread;

fn main() {
    let a = Arc::new(String::from("hello"));
    let mut handles = vec![];

    for i in 0..10 {
        let a = Arc::clone(&a);
        let handle = thread::spawn(move || {
            println!("线程 {}：{}", i, a);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
}

### Arc 的原子计数与内存序

`Arc<T>` 的引用计数增减使用原子操作（`fetch_add` / `fetch_sub`），默认使用 `SeqCst`（顺序一致性）内存序。这是最强的内存序，保证所有线程对原子变量的操作观察到一致的总序，适合大多数多线程共享场景。

与 `Rc<T>` 的普通整数操作相比，原子操作有额外开销（涉及 CPU 缓存行同步和内存屏障），因此在单线程场景中应优先使用 `Rc<T>` 以获得更好的性能。
```

### Rc 与 Arc 的区别

| 特性 | Rc&lt;T> | Arc&lt;T> |
|------|-------|--------|
| 线程安全 | 否（单线程） | 是（多线程） |
| 引用计数操作 | 普通整数操作 | 原子操作 |
| 性能 | 略高 | 略低（原子操作开销） |
| 适用场景 | 单线程共享所有权 | 多线程共享所有权 |

**选择建议**：如果在单线程中使用，优先选择 `Rc<T>`；如果需要在多线程之间共享，必须使用 `Arc<T>`。

## 46.3 Rc&lt;T> 的局限：只能不可变借用

`Rc<T>` 只允许不可变访问内部数据，不能直接修改：

```rust,playable
use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("hello"));
    // a.push_str(" world"); // 错误：不能修改 Rc 内部的不可变数据
}
```

如果需要通过 `Rc` 修改内部数据，可以配合 `RefCell<T>`（内部可变性），即 `Rc<RefCell<T>>`，这在第 47 章详细介绍。

## 46.4 弱引用：Weak&lt;T>

`Rc<T>` 和 `Arc<T>` 还提供了弱引用 `Weak<T>`，用于打破引用计数的循环引用。弱引用不增加强引用计数，当强引用计数归零时，数据会被释放，即使还有弱引用存在。

`Weak<T>` 的使用详见第 49 章（Weak 打破循环引用）。

## 46.5 何时使用 Rc/Arc

| 场景 | 推荐选择 |
|------|---------|
| 单线程，多个所有者共享不可变数据 | `Rc<T>` |
| 多线程，多个所有者共享不可变数据 | `Arc<T>` |
| 需要修改共享数据 | `Rc<RefCell<T>>` 或 `Arc<Mutex<T>>` / `Arc<RwLock<T>>` |
| 可能存在循环引用 | 配合 `Weak<T>` 使用 |

## 46.6 练习

### 练习 1：Rc 基础引用计数

编写一个程序，创建 `Rc::new(5)`，克隆三次，在每次克隆后打印 `Rc::strong_count`，然后让部分克隆离开作用域，观察引用计数的变化。

### 练习 2：Arc 多线程共享

编写一个程序，使用 `Arc` 在多个线程之间共享一个字符串，每个线程打印该字符串，确认线程安全共享正常工作。

### 练习 3：Rc 不可变性验证

编写一个程序，尝试修改 `Rc<String>` 内部的内容，观察编译错误，理解 `Rc` 只允许不可变访问。

### 练习 4：Rc 与 Arc 性能对比（思考题）

思考：在单线程程序中，使用 `Arc` 而不是 `Rc` 会有什么影响？（提示：原子操作比普通整数操作开销更大）

## 小结

- `Rc<T>` 是单线程引用计数智能指针，实现多所有权
- `Arc<T>` 是多线程版本，使用原子操作，线程安全
- `Rc::clone(&a)` 增加引用计数，不深拷贝数据
- `Rc::strong_count(&a)` 查看当前引用计数
- `Rc<T>` 只允许不可变访问，修改需配合 `RefCell<T>`
- `Rc` 用于单线程，`Arc` 用于多线程

## 参考

- [The Rust Programming Language - Rc&lt;T> 与 Arc&lt;T> 实现 1vN 所有权机制](https://doc.rust-lang.org/book/ch15-04-rc.html)
- [Rust By Example - Rc](https://doc.rust-lang.org/rust-by-example/std/rc.html)
- [Rust 标准库文档 - Rc](https://doc.rust-lang.org/std/rc/struct.Rc.html)
- [Rust 标准库文档 - Arc](https://doc.rust-lang.org/std/sync/struct.Arc.html)
