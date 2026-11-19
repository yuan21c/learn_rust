# 第 76 章：Pin 与 Unpin：定海神针

> **本章目标**：理解 Pin 在异步编程中的关键作用，掌握 `Pin<P>` 在 Future 状态机中的应用，理解 `Unpin` 与 `!Unpin`，能使用 `Box::pin()` 固定 Future，理解为什么异步代码中的自引用需要 Pin。

在第 51 章介绍了 Pin 和 Unpin 的基础。本章侧重于 Pin 在异步编程中的核心作用——Future 状态机中的自引用。

## 76.1 为什么异步需要 Pin

异步 `async fn` 在编译期会被转换为一个状态机（状态机结构体）。当 `.await` 一个 Future 时，如果该 Future 持有的数据跨越 `.await` 点，编译器会在状态机中保存该数据的副本或引用。

如果状态机被移动（例如从一个线程移到另一个线程，或从一个栈帧移到另一个），状态机内部的自引用会指向旧地址，产生悬垂引用。

`Pin` 承诺“被固定的数据不会被移动”，因此 Future 必须被 `Pin` 固定，确保自引用始终有效。

### Future 的 poll 签名

```rust
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

注意 `self` 是 `Pin<&mut Self>`，这意味着 Future 在轮询过程中被固定，不能被移动。

## 76.2 Unpin 与 !Unpin

大多数类型都实现了 `Unpin`，表示可以安全移动。异步状态机如果包含跨 `.await` 的自引用，编译器会将其标记为 `!Unpin`（通过 `PhantomPinned`），必须被 `Pin`。

**Pin 的声音性说明**：

- **固定不变量**：被 `Pin<P>` 封装的数据，其内存地址在 `Pin` 的生命周期内不得改变。
- **`get_unchecked_mut` 安全契约**：调用 `Pin::get_unchecked_mut()` 获取 `&mut T` 的调用者，必须保证在获取可变引用期间和之后，`T` 的内存地址不会被移动。违反此契约会导致未定义行为（例如自引用状态机的指针指向旧地址，产生悬垂引用）。
- **`Pin` 仅对 `!Unpin` 类型有意义**：对 `Unpin` 类型，`Pin` 不提供额外的移动保护（`get_mut()` 仍可用）；只有对 `!Unpin` 类型，`Pin` 才真正禁止移动。

异步状态机如果包含跨 `.await` 点的自引用，编译器会将其标记为 `!Unpin`，必须用 `Pin` 固定，否则在轮询过程中若状态机被移动，自引用将指向旧地址，产生未定义行为。

```rust,playable
use std::marker::PhantomPinned;
use std::pin::Pin;

struct MyFuture {
    data: String,
    self_ref: *const String,
    _pin: PhantomPinned, // 使 MyFuture 成为 !Unpin
}
```

## 76.3 Box::pin() 固定 Future

```rust,playable
use std::pin::Pin;

async fn async_task() -> i32 {
    42
}

fn main() {
    let future = Box::pin(async_task()); // 固定在堆上
    // future 是 Pin<Box<dyn Future<Output = i32>>>
}
```

`Box::pin()` 将 Future 分配在堆上并返回 `Pin<Box<T>>`，固定其内存位置。

## 76.4 Pin 的常见操作

| 方法 | 说明 | 前提 |
|------|------|------|
| `Box::pin(x)` | 将 x 固定在堆上 | 无 |
| `pin.as_mut()` | 获得 `Pin<&mut T>` | T: Unpin |
| `pin.get_mut()` | 获得 `&mut T` | T: Unpin |
| `pin.get_unchecked_mut()` | 获得 `&mut T`（不安全） | 无，由调用者保证不移动 |

如果 `T` 是 `!Unpin` 的，不能使用 `get_mut()`，因为这可能导致数据被移动。

## 76.5 异步代码中的 Pin 示例

```rust,playable
use std::pin::Pin;
use std::future::Future;

async fn my_async() -> i32 {
    let x = 42;
    let y = async {
        x + 1 // x 跨越 .await 点
    }.await;
    y
}

// 编译器生成的状态机包含 x 的副本，并且 x 的引用跨越 .await
// 该状态机是 !Unpin 的，必须用 Pin 固定
```

## 76.6 常见误区

| 误区 | 正确理解 |
|------|---------|
| Pin 防止所有修改 | Pin 只防止移动，不防止修改（若 T: Unpin，可修改） |
| 所有 Future 都必须手动 Box::pin | 大多数情况下，执行器（如 Tokio）会自动处理 Pin |
| Pin 只用于异步 | Pin 也用于自引用结构体（第 51 章） |

## 76.7 练习

### 练习 1：Box::pin 基础

编写一个 `async fn`，使用 `Box::pin()` 将其固定，通过 `as_mut()` 获取可变引用并修改内部值。

### 练习 2：Unpin 思考

思考：为什么大多数类型都是 `Unpin` 的，而异步状态机通常是 `!Unpin` 的？

### 练习 3：跨 await 的自引用

编写一个 `async fn`，在其中定义一个变量，在 `.await` 前后都使用该变量，理解编译器如何生成状态机。

## 小结

- `Pin<P>` 固定指针指向的数据，防止其被移动
- 异步 Future 的 `poll()` 接收 `Pin<&mut Self>`，确保轮询期间不被移动
- 跨 `.await` 点的局部变量会导致状态机自引用，必须用 `Pin` 固定
- `Box::pin()` 将 Future 固定在堆上
- 大多数类型是 `Unpin` 的，异步状态机通常是 `!Unpin` 的

## 参考

- [The Rust Asynchronous Programming Book - Pin](https://rust-lang.github.io/async-book/)
- [Rust 标准库文档 - Pin](https://doc.rust-lang.org/std/pin/struct.Pin.html)
- [Rust 标准库文档 - Unpin](https://doc.rust-lang.org/std/marker/trait.Unpin.html)
- [第 51 章：Pin 与 Unpin：固定内存与自引用类型](../15-循环引用与自引用/51-pin-与-unpin-固定内存与自引用类型.md)
