# 第 44 章：Send 与 Sync 与线程安全

> **本章目标**：理解 `Send` 和 `Sync` 两个自动 trait 的概念与作用，理解哪些类型是 `Send`/`Sync`、哪些不是，掌握 `Rc<T>` 不是 `Send`、`Arc<T>` 是 `Send`+`Sync` 的原因，理解线程安全的编程原则，能判断一个类型是否可以安全地在线程间共享和转移。

`Send` 和 `Sync` 是 Rust 并发编程的两个核心自动 trait（auto trait），它们在编译期决定哪些类型可以安全地在线程间传递和共享。

## 56.1 Send trait

`Send` 表示一个类型的值可以安全地**转移到另一个线程**的所有权。如果类型 `T` 是 `Send` 的，那么 `T` 可以被 `thread::spawn` 的 `move` 闭包捕获并移入新线程。

大多数类型都实现了 `Send`，但有些例外：
- `Rc<T>`：**不是** `Send`，因为 `Rc` 的引用计数操作不是线程安全的，多个线程同时修改引用计数会导致数据竞争
- `*const T`、`*mut T`（裸指针）：**不是** `Send`（编译器保守处理）
- 包含 `!Send` 字段的结构体：自动不是 `Send`

## 56.2 Sync trait

`Sync` 表示一个类型的值可以安全地**在多个线程间共享引用**。如果 `&T` 是 `Send`，那么 `T` 就是 `Sync`。换句话说，`Sync` 表示多个线程可以同时持有 `T` 的不可变引用。

大多数原子类型和不可变共享类型都是 `Sync` 的：
- `AtomicBool`、`AtomicUsize` 等：`Sync`
- `Arc<T>`：如果 `T: Send + Sync`，则 `Arc<T>: Send + Sync`
- `Mutex<T>`：如果 `T: Send`，则 `Mutex<T>: Send + Sync`
- `Rc<T>`：**不是** `Sync`（因为不是 `Send`）

### Send 与 Sync 的关系

| trait | 含义 | 问题 |
|-------|------|------|
| `Send` | `T` 可以移到另一个线程 | 所有权转移是否安全 |
| `Sync` | `&T` 可以移到另一个线程（即多线程可共享 `T` 的引用） | 引用共享是否安全 |

一个类型如果是 `Send`，不一定是 `Sync`；如果是 `Sync`，通常也是 `Send`（但也不绝对）。

### Sync 与 Send 的等价关系

`Sync` 的核心定义可以等价地表述为：**`T: Sync` 当且仅当 `&T: Send`**。

推导过程如下：

1. `Send` 表示一个值可以安全地**转移所有权**到另一个线程。
2. `&T` 是一个不可变引用，它本身也是一个值，可以被 `Send`。
3. 如果 `&T: Send`，意味着多个线程可以安全地持有并传递 `T` 的不可变引用，即多个线程可以同时共享 `T` 的只读访问。
4. 这就是 `Sync` 的含义：多个线程可以同时持有 `T` 的不可变引用。

因此：

```
T: Sync   ⇔   &T: Send
```

#### 示例

- `i32: Send`，且 `&i32: Send`，因此 `i32: Sync`。
- `Arc<T>: Send`（当 `T: Send + Sync`），且 `&Arc<T>: Send`，因此 `Arc<T>: Sync`。
- `Rc<T>: !Send`（引用计数非原子），因此 `Rc<T>: !Sync`。

## 56.3 常见类型的 Send/Sync 表

| 类型 | Send | Sync | 说明 |
|------|------|------|------|
| `i32`, `bool`, `char` 等基本类型 | ✅ | ✅ | 简单值，线程安全 |
| `String`, `Vec<T>` | ✅ | ✅ (若 T: Sync) | 可移动，可共享引用 |
| `Box<T>` | ✅ (若 T: Send) | ✅ (若 T: Sync) |  |
| `Rc<T>` | ❌ | ❌ | 引用计数非线程安全 |
| `Arc<T>` | ✅ (若 T: Send + Sync) | ✅ (若 T: Send + Sync) | 原子引用计数，线程安全 |
| `Mutex<T>` | ✅ (若 T: Send) | ✅ (若 T: Send) | 互斥锁，线程安全 |
| `RefCell<T>` | ❌ | ❌ | 运行时借用检查非线程安全 |
| `Cell<T>` | ✅ (若 T: Send) | ❌ | 内部可变性，可移动但不可共享引用 |
| `*const T`, `*mut T` | ❌ | ❌ | 裸指针，编译器保守 |

### Cell<T> 和 RefCell<T> 的 Send/Sync 说明

- **`Cell<T>`**：是 `Send`（当 `T: Send` 时），但不是 `Sync`。`Cell<T>` 允许通过不可变引用修改内部数据，如果多个线程共享 `&Cell<T>`，会发生数据竞争。因此 `Cell<T>` 可以移动到另一个线程（所有权转移），但不能在多个线程间共享引用。
- **`RefCell<T>`**：既不是 `Send` 也不是 `Sync`。`RefCell<T>` 的运行时借用检查器使用非原子整数，多个线程同时访问会导致数据竞争，因此既不能安全转移所有权，也不能共享引用。

## 56.4 为什么 Rc 不是 Send/Sync

`Rc<T>` 使用非原子整数管理引用计数。如果两个线程同时克隆或释放同一个 `Rc`，引用计数的增减操作可能发生竞态，导致计数错误，进而可能提前释放内存或造成内存泄漏。因此 `Rc` 不实现 `Send` 和 `Sync`。

需要在线程间共享时，应使用 `Arc<T>`，它使用原子操作管理引用计数，线程安全。

## 56.5 自动 trait 与手动实现

`Send` 和 `Sync` 是自动 trait：编译器根据类型的组成自动决定是否实现。如果一个类型的所有字段都是 `Send`，则该结构体自动是 `Send`；如果有任何字段是 `!Send`，则该结构体自动是 `!Send`。

通常不需要手动实现 `Send` 和 `Sync`（且手动实现需要 `unsafe`）。如果确定一个包含 `!Send` 字段的类型在线程间使用是安全的，可以使用 `unsafe impl Send for MyType {}`，但这需要极其谨慎。

## 56.6 练习

### 练习 1：Rc 不是 Send

编写一个程序，尝试将 `Rc::new(5)` 移入 `thread::spawn` 的 `move` 闭包，观察编译错误，理解 `Rc` 不是 `Send`。

### 练习 2：Arc 是 Send + Sync

编写一个程序，使用 `Arc::new(Mutex::new(0))` 在多个线程间共享并修改计数器，确认 `Arc<Mutex<T>>` 可以跨线程共享。

### 练习 3：自定义类型的 Send/Sync

定义一个包含 `Rc<String>` 字段的结构体，确认它自动不是 `Send`。然后将 `Rc` 改为 `Arc`，确认它变成了 `Send`。

### 练习 4：Cell 的 Send/Sync

思考：`Cell<i32>` 是 `Send` 但不是 `Sync`。为什么可以移动到另一个线程，但不能共享引用？（提示：`Cell` 的修改通过不可变引用进行，如果多个线程共享 `&Cell`，会发生数据竞争）

## Trade-offs：Send/Sync 的设计权衡

作为自动 trait（auto trait），`Send` 和 `Sync` 的设计存在以下权衡：

| 维度 | 优势 | 代价/限制 |
|------|------|----------|
| 自动推导 | 无需手动声明，编译器根据类型组成自动决定 | 手动实现 `unsafe impl Send` 或 `unsafe impl Sync` 存在风险，可能导致未定义行为 |
| 性能 | 编译期检查，运行时零开销 | 无运行时开销，但编译期类型检查稍复杂 |
| 安全性 | 防止编译期数据竞争，线程间共享和转移安全 | 某些合法场景（如某些原始指针操作）被保守拒绝，需用 `unsafe` 绕过 |
| 表达力 | 大多数常见类型自动满足 | 某些合法模式（如某些自引用结构体）可能不符合 `Send`/`Sync`，需额外封装 |

### 适用 vs 避免

- **适用**：大多数常见类型（基本类型、集合类型、原子类型、`Arc<T>`、`Mutex<T>` 等）天然是 `Send + Sync`，可直接在多线程间使用。
- **避免**：`Rc<T>`、`RefCell<T>`、裸指针等不是 `Send`/`Sync`，不应在多线程间共享或转移；如确需跨线程使用，应改用 `Arc<T>`、`Mutex<T>` 等线程安全替代品，或谨慎使用 `unsafe impl Send/Sync`。

---

## 小结

- `Send`：值的所有权可以安全转移到另一个线程
- `Sync`：值的引用可以安全地在多个线程间共享（`&T` 是 `Send`）
- 大多数基本类型、集合类型、原子类型都是 `Send + Sync`
- `Rc<T>` 不是 `Send` 也不是 `Sync`（引用计数非原子）
- `Arc<T>` 是 `Send + Sync`（若 `T: Send + Sync`），用于多线程共享
- `Send` 和 `Sync` 是自动 trait，由编译器根据类型组成自动推导

## 参考

- [The Rust Programming Language - Send 和 Sync](https://doc.rust-lang.org/book/ch16-03-shared-state.html) (注：相关内容)
- [Rust By Example - Send 和 Sync](https://doc.rust-lang.org/rust-by-example/std_misc/send_sync.html)
- [Rust 标准库文档 - Send](https://doc.rust-lang.org/std/marker/trait.Send.html)
- [Rust 标准库文档 - Sync](https://doc.rust-lang.org/std/marker/trait.Sync.html)
