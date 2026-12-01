# 第 044 章：Send 与 Sync——线程间移动和共享

## 学习目标

- 准确解释 Send 与 Sync 的定义。
- 区分把值移动到另一个线程和在多个线程间共享引用。
- 理解自动 trait 如何根据字段类型推导。
- 正确判断 Rc、Arc、Cell、RefCell、Mutex 和裸指针的线程属性。
- 理解手动实现 Send/Sync 为什么需要 unsafe，以及实现者承担的责任。

## 1. 两种不同的线程安全问题

并发程序需要回答两个不同的问题：

1. 一个值能否把所有权从当前线程转移到另一个线程？
2. 多个线程能否同时持有同一个值的共享引用？

Rust 用两个自动 trait 表达这两种能力：Send 和 Sync。

## 2. Send：值可以安全地跨线程转移

`Send` 表示一个类型的值可以安全地转移到另一个线程。典型场景是把值 move 进 thread::spawn 的闭包：

```rust
use std::thread;

fn main() {
    let message = String::from("hello from worker");

    let worker = thread::spawn(move || {
        println!("{message}");
    });

    worker.join().unwrap();
}
```

String 实现 Send，因此所有权可以安全地转移到新线程。move 关键字负责把闭包捕获的值按值捕获；它本身不会让一个 !Send 类型变成 Send。

一个类型不是 Send，意味着不能安全地把它的值所有权转移到另一个线程。常见例子是 Rc<T>：它的引用计数不是原子操作，不能在多个线程中安全地并发增减。

## 3. Sync：共享引用可以跨线程传递

`Sync` 的定义是：

**T: Sync，当且仅当 &T: Send。**

换句话说，如果 T 是 Sync，那么指向 T 的共享引用可以安全地转移到其他线程，因此多个线程可以同时持有 &T。

这不表示所有字段都必须物理只读。一个类型可以通过 Mutex、原子类型等同步机制提供内部可变性，同时仍然满足 Sync。

Send 与 Sync 是不同属性：
- Send 关注值的所有权转移。
- Sync 关注共享引用的跨线程传递。
- 不能从其中一个 trait 简单推断另一个 trait；具体类型的属性由其组成和实现决定。

## 4. 自动 trait 如何推导

Send 和 Sync 是 auto trait。对于普通结构体，编译器会根据字段自动推导：

```rust
struct Data {
    name: String,
    count: usize,
}
```

String 和 usize 都是 Send + Sync，因此 Data 也自动满足 Send + Sync。

如果字段中包含 !Send 或 !Sync 的类型，整个结构体通常也会相应地不满足该 auto trait。PhantomData<T> 等类型级标记也会参与自动 trait 推导，不能只看结构体是否真的保存了 T 的运行时字段。

## 5. 常见类型的 Send / Sync

下表中的条件是类型实现的关键边界；不要把“通常是”误解为无条件实现。

| 类型 | Send 条件 | Sync 条件 | 说明 |
|---|---|---|---|
| i32、bool 等标量 | 是 | 是 | 可移动，也可共享引用 |
| String | 是 | 是 | 可转移所有权，也可共享不可变引用 |
| Vec<T> | T: Send | T: Sync | 由元素类型决定 |
| Box<T> | T: Send | T: Sync | 由被拥有值决定 |
| Rc<T> | 否 | 否 | 非原子引用计数 |
| Arc<T> | T: Send + Sync | T: Send + Sync | 原子引用计数；内部 T 仍必须线程安全 |
| Mutex<T> | T: Send | T: Send | 锁保护内部数据，跨线程共享锁要求 T: Send |
| Cell<T> | T: Send | 否 | 可以移动 Cell，但不能跨线程共享 &Cell |
| RefCell<T> | T: Send | 否 | 可移动到另一线程，但运行时借用状态不是线程安全共享机制 |
| *const T、*mut T | 否 | 否 | 原始指针默认不自动获得线程安全保证 |

### 5.1 为什么 Arc<T> 不是无条件线程安全

Arc 使用原子引用计数，但这只保证引用计数本身可以跨线程安全操作。它不会自动让 T 的内部状态线程安全。

例如 Arc<RefCell<T>> 不能因此变成可跨线程共享的类型，因为 RefCell<T> 不是 Sync。若要在线程间共享可变状态，常见方案是 Arc<Mutex<T>>，其中 T 必须是 Send。

### 5.2 Cell 与 RefCell 的区别

Cell<T> 和 RefCell<T> 都提供内部可变性，但两者在 Send 上都可以在 T: Send 时跨线程移动所有权；两者都不是 Sync，因此不能通过共享引用让多个线程同时访问同一个 Cell/RefCell。

RefCell<T> 使用非原子借用状态计数，所以它不是线程间共享借用检查器。把 RefCell 移入另一个线程与在多个线程间共享同一个 RefCell 是两件不同的事。

## 6. 用编译器验证 trait 约束

可以用泛型边界要求编译器证明一个类型满足 Send 或 Sync：

```rust
fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

fn main() {
    assert_send::<String>();
    assert_sync::<String>();

    assert_send::<std::cell::Cell<String>>();
    assert_send::<std::cell::RefCell<String>>();

    // 以下调用无法通过编译：
    // assert_sync::<std::cell::Cell<String>>();
    // assert_sync::<std::cell::RefCell<String>>();
    // assert_send::<std::rc::Rc<String>>();
}
```

取消注释错误行，可以观察编译器给出的 trait bound 诊断。编译错误是理解自动 trait 约束的直接证据。

## 7. unsafe impl Send / Sync

通常不需要手动实现 Send 或 Sync。若确实需要为自定义类型手动实现，必须使用 unsafe impl：

```rust
struct MyHandle {
    // 某个由程序员维护不变量的原始资源句柄
}

// 仅为说明语法；真实实现必须证明句柄可安全跨线程转移。
// unsafe impl Send for MyHandle {}
```

unsafe impl 并不是向编译器“申请忽略检查”那么简单。实现者必须证明：
- 移动到其他线程不会使资源所有权或析构责任失效；
- 并发共享引用不会造成数据竞争或违反别名规则；
- 内部指针、句柄和同步状态在所有允许的调用顺序下都保持有效；
- Drop 与线程退出等边界行为也满足安全契约。

如果无法给出可审查的不变量和证明，就不要手动实现。

## 8. 练习

### 练习 1：Send 与 move
把 String move 进 thread::spawn 的闭包。解释所有权转移和 Send 分别解决什么问题。

### 练习 2：Rc 与 Arc
尝试把 Rc<i32> move 进新线程，观察编译错误；再改用 Arc<i32>。说明 Arc 的原子引用计数为什么不能让任意内部类型自动线程安全。

### 练习 3：Cell 与 RefCell
使用 assert_send 和 assert_sync 验证 Cell<String> 与 RefCell<String> 的属性。解释为什么它们可以 Send 却不是 Sync。

### 练习 4：Mutex
使用 Arc<Mutex<String>> 在线程间共享字符串并修改它。说明 Mutex<T> 的 Sync 条件为什么与 T: Send 相关。

### 练习 5：自动 trait
定义一个包含 Rc<String> 的结构体，尝试验证 Send；再将字段替换为 Arc<String>，观察类型属性变化。

## 小结

- Send：值的所有权可以安全地转移到另一个线程。
- Sync：T: Sync 当且仅当 &T: Send，表示共享引用可以安全地跨线程传递。
- Send 与 Sync 是不同属性，不能互相简单推断。
- 自动 trait 通常根据字段和类型级标记推导。
- Arc 的原子引用计数不会自动使内部 T 线程安全。
- Cell<T> 与 RefCell<T> 在 T: Send 时可以 Send，但都不是 Sync。
- unsafe impl Send/Sync 需要完整的安全不变量证明。

## 参考

- [The Rust Programming Language：Extensible Concurrency with Send and Sync](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html)
- [Rust 标准库：Send](https://doc.rust-lang.org/std/marker/trait.Send.html)
- [Rust 标准库：Sync](https://doc.rust-lang.org/std/marker/trait.Sync.html)
- [Rustonomicon：Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html)
