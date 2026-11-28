# 第 51 章：Pin 与 Unpin：固定内存与自引用类型

> **本章目标**：理解 Pin 与 Unpin 的概念与作用，掌握 `Pin<P>` 的使用方式，理解 `Unpin` trait 与 `!Unpin` 类型，掌握 `Box::pin()` 固定堆上数据，理解 Pin 在自引用结构体和异步编程中的作用，能正确使用 Pin 固定不会被移动的数据。

> **本章深度**：L2 核心机制
> **前置要求**：第 3 章所有权、第 4 章借用、第 13 章生命周期
> **require**：Rust 1.33+ (Pin 稳定)
> **后续关联**：第 52 章 Pin 投影、第 73 章异步编程中的 Pin

---

## 51.1 为什么需要 Pin

Rust 的值默认可以自由移动（move）。当一个值被移动时，其内存地址会改变。如果某个结构体内部有一个字段引用另一个字段（自引用），移动结构体会导致引用指向旧地址，产生悬垂引用。

`Pin` 通过承诺“被固定的数据不会被移动”来解决这个问题，使自引用结构体成为可能。

---

## 51.2 Unpin trait

大多数 Rust 类型都实现了 `Unpin` trait，表示它们可以安全地被移动。未实现 `Unpin` 的类型（称为 `!Unpin`）一旦被 `Pin`，就不能再被移动。

```rust
pub trait Unpin {}
```

`Unpin` 是一个自动 trait（auto trait），大多数类型都会自动实现。它表示“该类型的值可以安全地被移动”。如果一个类型实现了 `Unpin`，那么即使将其 `Pin`，也仍然可以通过 `Pin::get_mut()` 获取可变引用并修改（甚至移动）数据，因为该类型的值在移动后不会破坏任何不变量。

未实现 `Unpin` 的类型（称为 `!Unpin`）一旦被 `Pin`，就不能再被移动。对 `!Unpin` 类型，`Pin` 的声音性依赖于以下不变量：

- **固定不变量**：被 `Pin<P>` 封装的数据，其内存地址在 `Pin` 的生命周期内不得改变。
- **`get_unchecked_mut` 安全契约**：调用 `Pin::get_unchecked_mut()` 获取 `&mut T` 的调用者，必须保证在获取可变引用期间和之后，`T` 的内存地址不会被移动。违反此契约会导致未定义行为（例如自引用结构体的指针指向旧地址，产生悬垂引用）。
- **`Pin` 仅对 `!Unpin` 类型有意义**：对 `Unpin` 类型，`Pin` 不提供额外的移动保护（`get_mut()` 仍可用）；只有对 `!Unpin` 类型，`Pin` 才真正禁止移动。

如果要创建一个 `!Unpin` 的类型，可以使用 `std::marker::PhantomPinned`：

```rust,playable
use std::marker::PhantomPinned;

struct MyType {
    _marker: PhantomPinned, // 使 MyType 成为 !Unpin
}
```

### `!Unpin` 类型的安全契约

```rust
/// # Safety
/// ## 前置条件
/// - 类型包含 `PhantomPinned` 或其他导致 `!Unpin` 的字段
/// - 数据已通过 `Box::pin` 或 `pin!` 宏固定在内存中
/// ## 不变量
/// - 数据地址在 `Pin` 生命周期内永不改变
/// - 结构体内部自引用指针始终指向有效地址
/// ## 后置条件
/// - 数据可被安全地通过 `Pin` 访问而不会产生悬垂引用
/// ## 调用者责任
/// - **绝不移动** 被 `Pin<Box<T>>` 或 `Pin<&mut T>` 固定的数据
/// - 不得同时创建指向固定数据的可变引用
/// ## 违反后果
/// - 未定义行为：自引用指针指向旧地址，访问时崩溃或数据损坏
/// ## 验证方法
/// - Miri: `cargo miri test -p <crate>`
/// - 审查清单: 确认无 `mem::swap`、`mem::replace` 等移动操作
```

---

## 51.3 Pin<P> 类型

`Pin<P>` 封装一个指针 `P`（如 `Box<T>`、`&mut T`），提供对内部数据的受限访问，保证指向的数据不会被移动。

### 创建 Pin

```rust,playable
use std::pin::Pin;

fn main() {
    // 将 Box<T> 固定在堆上
    let mut x = Box::pin(5);
    
    // 可以通过 as_mut() 获得可变引用，但前提是 T: Unpin
    let x_ref: Pin<&mut i32> = x.as_mut();
}
```

### Box::pin()

`Box::pin(value)` 将值分配在堆上并返回 `Pin<Box<T>>`，固定其内存位置：

```rust,playable
use std::pin::Pin;

fn main() {
    let mut x = Box::pin(5);
    
    // 如果 T: Unpin，可以修改值
    if let Some(mut inner) = x.as_mut().get_mut() {
        *inner = 10;
    }
    
    println!("{}", x); // 10
}
```

`get_mut()` 只在 `T: Unpin` 时可用。对于 `!Unpin` 类型，不能通过 `get_mut()` 获取可变引用，因为这可能导致数据被移动。

---

## 51.4 Pin 在自引用结构体中的应用

自引用结构体需要固定内存位置，防止移动导致引用失效：

```rust,playable
use std::pin::Pin;
use std::marker::PhantomPinned;

struct SelfRef {
    text: String,
    ptr_to_text: *const String,
    _marker: PhantomPinned, // 使 SelfRef 成为 !Unpin
}

impl SelfRef {
    fn new(text: String) -> Pin<Box<Self>> {
        let mut boxed = Box::pin(SelfRef {
            text,
            ptr_to_text: std::ptr::null(),
            _marker: PhantomPinned,
        });
        
        let text_ptr = &boxed.text as *const String;
        // Safety: boxed 已被 Pin 固定，地址永不改变
        // ptr_to_text 仅在构造函数内初始化，之后只读
        // SelfRef 实现 !Unpin，编译器禁止移动
        unsafe {
            boxed.as_mut().get_unchecked_mut().ptr_to_text = text_ptr;
        }
        
        boxed
    }
    
    fn get_text(&self) -> &str {
        &self.text
    }
    
    fn get_ptr_text(&self) -> &str {
        // 安全：ptr_to_text 指向自身 text 字段，地址固定
        unsafe { &*self.ptr_to_text }
    }
}

fn main() {
    let s = SelfRef::new(String::from("hello"));
    println!("{}", s.get_text());      // hello
    println!("{}", s.get_ptr_text());  // hello
}
```

### `get_unchecked_mut` 安全契约

```rust
/// # Safety
/// ## 前置条件
/// - `self` 已被 `Pin<Box<Self>>` 固定在堆上
/// - `ptr_to_text` 尚未初始化（为 null）
/// ## 不变量
/// - `SelfRef` 实现 `!Unpin`（通过 `PhantomPinned`）
/// - `ptr_to_text` 一旦初始化永不修改，始终指向 `text` 字段
/// - `text` 字段地址在 `Pin` 生命周期内不变
/// ## 后置条件
/// - `ptr_to_text` 正确指向 `text` 字段
/// ## 调用者责任
/// - **绝不移动** `Pin<Box<SelfRef>>` 指向的数据
/// - 不得在其他地方创建指向 `text` 的可变引用
/// ## 违反后果
/// - 未定义行为：自引用指针指向旧地址，访问时崩溃或数据损坏
/// ## 验证方法
/// - Miri: `cargo miri test -p pin_selfref`
```

---

## 51.5 Pin 在异步编程中的作用

异步编程中的 `Future` 状态机通常包含自引用（生成器将局部变量跨 `.await` 点保存，编译器生成的状态机会有自引用）。因此，`Future` 必须被 `Pin` 固定，防止在轮询过程中被移动。

### 为什么 Future 必须被 Pin 固定？

当 `async fn` 中包含 `.await` 点时，编译器生成的状态机会将局部变量跨 `.await` 点保存。这些局部变量可能包含指向自身其他字段的引用（自引用）。如果 Future 在轮询过程中被移动，这些内部引用会指向旧地址，产生悬垂引用，导致未定义行为。

`Pin` 通过承诺“被固定的数据不会被移动”来解决这个问题，使得 Future 状态机中的自引用引用始终有效。

### `poll` 方法签名

```rust
fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
```

注意 `self` 是 `Pin<&mut Self>`，这确保了 Future 在轮询过程中不会被移动。

### 与第 24 章的关联

第 24 章《async/await 入门》详细介绍了异步编程的基础概念，包括 `async fn`、`.await` 语法和 Tokio 运行时。Pin 是异步编程的基石之一：没有 Pin，Future 状态机就无法安全地在 `.await` 点保存自引用，异步编程也就无法实现。

---

### 相关阅读

- [第 24 章：async/await 入门](../04-高级系统编程/24-async-await入门.md) - 异步编程基础概念与语法
- [第 76 章：异步编程中的 Pin](专题库/Pin投影与异步状态机.md) - Pin 在异步编程中的深入应用（专题库）

---

## 51.6 常见误区

| 误区 | 正确做法 |
|------|---------|
| 认为 `Pin` 能防止所有修改 | `Pin` 只防止移动，不防止修改（若 `T: Unpin`，仍可通过 `get_mut()` 修改） |
| 任何类型都可以 `Pin` | 只有指针类型（`Box<T>`、`&mut T` 等）可以封装为 `Pin` |
| `Pin::new_unchecked` 是安全的 | 它是 `unsafe` 的，调用者需保证数据不会被移动 |
| `Unpin` 与 `Pin` 无关 | `Unpin` 决定了类型能否在被 `Pin` 后仍被移动 |

---

## 51.7 练习

### 练习 1：Box::pin 基础

编写一个程序，使用 `Box::pin(42)` 创建一个固定的堆上整数，通过 `as_mut()` 获取可变引用并修改其值并打印。

### 练习 2：PhantomPinned

定义一个包含 `PhantomPinned` 字段的结构体，确认它是 `!Unpin` 的。尝试将其放入 `Box::pin` 中，验证可以创建 `Pin<Box<YourType>>`。

### 练习 3：自引用结构体（安全版本）

使用索引范围而非直接引用，编写一个自引用风格的结构体，避免使用 `unsafe` 但实现相似功能（如文本持有者 + 范围切片）。

### 练习 4：Pin 与移动

思考：如果一个 `Pin<Box<T>>` 所指向的 `T` 是 `!Unpin` 的，能否将 `Pin<Box<T>>` 本身移动给另一个变量？（提示：可以，因为移动的是 `Box` 指针，不是 `T` 数据本身）

---

## 小结

- `Pin<P>` 固定指针指向的数据，防止其被移动
- `Unpin` trait 表示类型可以安全移动，大多数类型都实现了 `Unpin`
- `PhantomPinned` 可用于创建 `!Unpin` 类型
- `Box::pin()` 将值固定在堆上，返回 `Pin<Box<T>>`
- 自引用结构体需要 `Pin` 防止移动导致引用失效
- `Future` 状态机在异步编程中需要 `Pin`（第 73–86 章详解）
- 所有 `unsafe` 操作（如 `get_unchecked_mut`）必须附带标准化安全契约

---

## 参考

- [The Rust Programming Language - Pin 和 Unpin](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html) (注：相关内容)
- [Rust By Example - Pin](https://doc.rust-lang.org/rust-by-example/std/pin.html)
- [Rust 标准库文档 - Pin](https://doc.rust-lang.org/std/pin/struct.Pin.html)
- [Rust 标准库文档 - Unpin](https://doc.rust-lang.org/std/marker/trait.Unpin.html)
- [docs/unsafe-safety-contract-template.md](../docs/unsafe-safety-contract-template.md) - 标准化安全契约模板

---

## 标准化安全契约模板

```rust
/// # Safety
///
/// ## 前置条件
/// - [调用前必须满足的条件，如指针有效、对齐、生命周期等]
/// - 示例：`ptr` 必须非空、正确对齐、指向有效内存
///
/// ## 不变量
/// - [代码维护的不变量，如数据结构完整性、所有权状态等]
/// - 示例：队列节点形成有效链表、无循环引用
///
/// ## 后置条件
/// - [执行后保证的状态，如返回值有效、状态更新等]
/// - 示例：返回的指针指向已初始化内存
///
/// ## 调用者责任
/// - [调用者必须保证的条件，如不移动数据、不同时访问等]
/// - 示例：调用者必须保证 `Pin<Box<T>>` 指向的数据永不移动
///
/// ## 违反后果
/// - 未定义行为：[具体 UB 类型，如悬垂指针、双重释放、数据竞争等]
/// - 可能导致：崩溃、数据损坏、安全漏洞、编译器优化导致的逻辑错误
///
/// ## 验证方法
/// - Miri: `cargo miri test -p <crate>`
/// - 审查清单: [关键审查点]
/// - 测试用例: [覆盖边界情况的测试]
```