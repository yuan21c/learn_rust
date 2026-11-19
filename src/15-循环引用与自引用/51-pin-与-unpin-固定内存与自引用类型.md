# 第 51 章：Pin 与 Unpin：固定内存与自引用类型

> **本章目标**：理解 Pin 与 Unpin 的概念与作用，掌握 `Pin<P>` 的使用方式，理解 `Unpin` trait 与 `!Unpin` 类型，掌握 `Box::pin()` 固定堆上数据，理解 Pin 在自引用结构体和异步编程中的作用，能正确使用 Pin 固定不会被移动的数据。

`Pin` 是 Rust 用于固定内存位置的机制，防止数据被移动。它主要用于自引用结构体（一个字段引用另一个字段）和异步编程中的状态机。

## 51.1 为什么需要 Pin

Rust 的值默认可以自由移动（move）。当一个值被移动时，其内存地址会改变。如果某个结构体内部有一个字段引用另一个字段（自引用），移动结构体会导致引用指向旧地址，产生悬垂引用。

`Pin` 通过承诺“被固定的数据不会被移动”来解决这个问题，使自引用结构体成为可能。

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

## 51.3 Pin&lt;P> 类型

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
        unsafe {
            boxed.as_mut().get_unchecked_mut().ptr_to_text = text_ptr;
        }
        
        boxed
    }
    
    fn get_text(&self) -> &str {
        &self.text
    }
    
    fn get_ptr_text(&self) -> &str {
        unsafe { &*self.ptr_to_text }
    }
}

fn main() {
    let s = SelfRef::new(String::from("hello"));
    println!("{}", s.get_text());      // hello
    println!("{}", s.get_ptr_text());  // hello
}
```

> 注意：使用 `get_unchecked_mut()` 是不安全的，需要程序员自己保证不会移动数据。在实际代码中，应谨慎使用 `unsafe`。

## 51.5 Pin 在异步编程中的作用

异步编程中的 `Future` 状态机通常包含自引用（生成器将局部变量跨 `.await` 点保存，编译器生成的状态机会有自引用）。因此，`Future` 必须被 `Pin` 固定，防止在轮询过程中被移动。

`poll` 方法的签名：

```rust
fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
```

注意 `self` 是 `Pin<&mut Self>`，这确保了 Future 在轮询过程中不会被移动。

异步编程的详细内容在第 73–86 章会重点介绍。

## 51.6 常见误区

| 误区 | 正确做法 |
|------|---------|
| 认为 `Pin` 能防止所有修改 | `Pin` 只防止移动，不防止修改（若 `T: Unpin`，仍可通过 `get_mut()` 修改） |
| 任何类型都可以 `Pin` | 只有指针类型（`Box<T>`、`&mut T` 等）可以封装为 `Pin` |
| `Pin::new_unchecked` 是安全的 | 它是 `unsafe` 的，调用者需保证数据不会被移动 |
| `Unpin` 与 `Pin` 无关 | `Unpin` 决定了类型能否在被 `Pin` 后仍被移动 |

## 51.7 练习

### 练习 1：Box::pin 基础

编写一个程序，使用 `Box::pin(42)` 创建一个固定的堆上整数，通过 `as_mut()` 获取可变引用并修改其值并打印。

### 练习 2：PhantomPinned

定义一个包含 `PhantomPinned` 字段的结构体，确认它是 `!Unpin` 的。尝试将其放入 `Box::pin` 中，验证可以创建 `Pin<Box<YourType>>`。

### 练习 3：自引用结构体（安全版本）

使用索引范围而非直接引用，编写一个自引用风格的结构体，避免使用 `unsafe` 但实现相似功能（如文本持有者 + 范围切片）。

### 练习 4：Pin 与移动

思考：如果一个 `Pin<Box<T>>` 所指向的 `T` 是 `!Unpin` 的，能否将 `Pin<Box<T>>` 本身移动给另一个变量？（提示：可以，因为移动的是 `Box` 指针，不是 `T` 数据本身）

## 小结

- `Pin<P>` 固定指针指向的数据，防止其被移动
- `Unpin` trait 表示类型可以安全移动，大多数类型都实现了 `Unpin`
- `PhantomPinned` 可用于创建 `!Unpin` 类型
- `Box::pin()` 将值固定在堆上，返回 `Pin<Box<T>>`
- 自引用结构体需要 `Pin` 防止移动导致引用失效
- `Future` 状态机在异步编程中需要 `Pin`（第 73–86 章详解）

## 参考

- [The Rust Programming Language - Pin 和 Unpin](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html) (注：相关内容)
- [Rust By Example - Pin](https://doc.rust-lang.org/rust-by-example/std/pin.html)
- [Rust 标准库文档 - Pin](https://doc.rust-lang.org/std/pin/struct.Pin.html)
- [Rust 标准库文档 - Unpin](https://doc.rust-lang.org/std/marker/trait.Unpin.html)
