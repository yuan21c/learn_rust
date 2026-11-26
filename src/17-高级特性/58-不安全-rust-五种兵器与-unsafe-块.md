# 第 58 章：不安全 Rust：五种兵器与 unsafe 块

> **本章目标**：理解不安全 Rust 的概念，掌握五种“兵器”（解引用裸指针、调用不安全函数、访问/修改可变静态变量、实现不安全 trait、访问联合体字段），掌握 `unsafe` 块的用法，了解不安全 Rust 的责任与边界，能在需要时编写受限的不安全代码。

Rust 的核心承诺是内存安全与类型安全，这通过借用检查器在编译期强制执行。但有些操作编译器无法静态验证，Rust 提供了**不安全 Rust（Unsafe Rust）**作为逃生舱，允许程序员在明确知道自己在做什么时绕过某些安全检查。

## 58.1 什么是不安全 Rust

不安全 Rust 并不意味着代码一定有问题，而是意味着**编译器不再保证内存安全，程序员需要自己承担责任**。

不安全 Rust 的能力集合被称为“五种兵器”：
1. 解引用裸指针（`*const T`、`*mut T`）
2. 调用不安全函数（`unsafe fn`）
3. 访问或修改可变静态变量（`static mut`）
4. 实现不安全 trait
5. 访问联合体的字段

使用这些能力时，代码必须放在 `unsafe { ... }` 块中，或函数签名标记为 `unsafe fn`。

### unsafe 是最后手段

**`unsafe` 应该是最后的选择，而不是首选。** Rust 的借用检查器和类型系统在绝大多数场景下都能保证内存安全和类型安全。只有在确实需要绕过编译器检查（例如 FFI 互操作、裸指针操作、实现某些不安全 trait、访问联合体字段）时，才考虑使用 `unsafe`。

在引入 `unsafe` 之前，应先评估是否可以通过安全 Rust 的抽象（如 `Box`、`Rc`、`Arc`、`Mutex`、`Cell`、`RefCell` 等）实现相同功能。如果可以，应优先选择安全 Rust。

不当使用 `unsafe` 会引入未定义行为（UB），可能导致悬垂指针、数据竞争、内存泄漏等严重问题，且这些问题在编译期和普通运行时往往不会立即显现，必须使用 Miri 等工具进行专门验证。

## 58.2 裸指针

裸指针与引用 `&T` / `&mut T` 的区别：
- 可以为空（null）
- 没有借用规则限制（可以同时拥有多个可变裸指针）
- 没有生命周期保证
- 解引用需要 `unsafe` 块

```rust,playable
fn main() {
    let num = 5;
    let r1 = &num as *const i32;
    let r2 = &num as *const i32;

    unsafe {
        println!("r1 是：{}", *r1);
        println!("r2 是：{}", *r2);
    }
}
```

## 58.3 调用不安全函数

某些标准库函数被标记为 `unsafe`，调用时必须包裹在 `unsafe` 块中：

```rust,playable
fn main() {
    unsafe {
        dangerous();
    }
}

unsafe fn dangerous() {
    println!("这是一个不安全函数");
}
```

## 58.4 访问可变静态变量

读写 `static mut` 变量是不安全的，因为 Rust 无法在编译期验证多线程访问的数据竞争：

```rust,playable
static mut COUNTER: u32 = 0;

fn main() {
    unsafe {
        COUNTER += 1;
        println!("计数器：{}", COUNTER);
    }
}
```

### 多线程数据竞争警告

`static mut` 在多线程环境下读写会导致**数据竞争**，属于未定义行为。Rust 无法在编译期验证多个线程同时访问 `static mut` 变量的安全性，因此：

1. **仅在单线程场景下使用**：如果确定程序只有一个线程访问该变量，可以谨慎使用 `static mut`。
2. **多线程场景请使用原子类型**：如果需要在多线程间共享可变计数器或状态，应优先使用 `std::sync::atomic` 模块中的原子类型（如 `AtomicU32`、`AtomicBool` 等），它们提供线程安全的读写操作，不需要 `unsafe`。

```rust,playable
use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);

fn main() {
    COUNTER.fetch_add(1, Ordering::SeqCst);
    println!("计数器：{}", COUNTER.load(Ordering::SeqCst));
}
```

原子类型在多线程环境下是安全的，避免了 `static mut` 的数据竞争风险。

## 58.5 实现不安全 trait

某些 trait 被标记为 `unsafe`，实现它们时需要 `unsafe impl`：

```rust
unsafe trait Foo {
    // 方法
}

unsafe impl Foo for i32 {
    // 实现方法
}
```

## 58.6 访问联合体字段

联合体（union）与结构体类似，但所有字段共享同一块内存。读取联合体字段是不安全的：

```rust,playable
#[repr(C)]
union MyUnion {
    i: i32,
    f: f64,
}

fn main() {
    let u = MyUnion { i: 1 };
    unsafe {
        println!("u.i = {}", u.i);
    }
}
```

### 联合体的未定义行为

读取联合体字段时，程序员必须保证读取的字段与最后一次写入的字段类型一致。如果写入 `i32` 字段后读取 `f64` 字段（或反之），属于**类型模糊读取（type punning）**，是未定义行为。

此外，读取未初始化的联合体字段也是未定义行为。在使用联合体之前，应确保至少有一个字段已被正确初始化。

正确的做法是：始终通过同一字段读写，或使用 `std::mem::MaybeUninit` 等工具处理未初始化内存。

## 58.7 不安全代码的责任

使用 `unsafe` 时，程序员需要自己确保：
- 不创建悬垂指针
- 不造成数据竞争
- 不违反汇编级别的不变量
- 不调用可能导致未定义行为的函数

Rust 编译器不会检查这些，一旦出错，行为是未定义的（可能崩溃、可能静默产生错误结果）。

### 未定义行为（UB）常见场景

在不安全 Rust 中，以下操作会导致未定义行为，程序员必须避免：

1. **解引用空指针或悬垂指针**：解引用 `null` 指针或已释放内存的指针。
2. **违反借用规则**：同时存在多个可变引用，或可变引用与不可变引用共存于同一数据。
3. **未初始化内存读取**：读取未初始化的内存（如 `MaybeUninit<T>` 未正确初始化直接读取）。
4. **破坏数据结构不变量**：例如修改 `Vec` 的长度字段导致与实际分配容量不一致。
5. **数据竞争**：多线程同时对同一内存进行非原子读写，其中至少一次是写操作。

### UB 的后果

未定义行为意味着 Rust 语言规范不保证程序的任何行为。可能的后果包括：

- 程序立即崩溃（段错误、非法指令）
- 静默产生错误结果（难以调试的逻辑错误）
- 优化后的表现与未优化时不同（编译器基于“未发生 UB”的假设进行优化）
- 不同平台、不同编译器版本表现不一致

因此，`unsafe` 块中的代码必须经过仔细审查，必要时使用 Miri 等工具验证。

## 58.8 练习

### 练习 1：裸指针解引用

编写一个程序，创建一个整数变量，获取其不可变裸指针，在 `unsafe` 块中解引用并打印。

### 练习 2：不安全函数

编写一个标记为 `unsafe fn` 的函数，在 `main` 中使用 `unsafe` 块调用它。

### 练习 3：可变静态变量

定义 `static mut COUNTER: i32`，在 `unsafe` 块中修改并打印它，观察多次运行的结果。

### 练习 4：联合体

定义一个包含 `i32` 和 `f64` 的联合体，在 `unsafe` 块中读取不同字段，观察内存重叠的效果。

## 小结

- `unsafe` 允许执行五种操作：解引用裸指针、调用不安全函数、访问可变静态变量、实现不安全 trait、访问联合体字段
- `unsafe` 不关闭借用检查器，程序员需要自己保证内存安全
- `unsafe` 块中的代码可能导致未定义行为，应谨慎使用
- 不安全代码应封装在安全的抽象中，对外提供安全接口

## 参考

- [The Rust Programming Language - 不安全 Rust](https://doc.rust-lang.org/book/ch19-01-unsafe-rust.html)
- [The Rust Nomicon - 不安全 Rust](https://doc.rust-lang.org/nomicon/)
- [Rust 标准库文档 - unsafe](https://doc.rust-lang.org/std/primitive.pointer.html)
