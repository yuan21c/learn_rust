# 第 76 章：Pin 与 Unpin：定海神针

> **本章目标**：理解 Pin 在异步编程中的关键作用，掌握 `Pin<P>` 在 Future 状态机中的应用，理解 `Unpin` 与 `!Unpin`，能使用 `Box::pin()` 固定 Future，理解为什么异步代码中的自引用需要 Pin。

> **本章深度**：L2 核心机制
> **前置要求**：第 51 章 Pin 与 Unpin：固定内存与自引用类型
> **require**：Rust 1.33+ (Pin 稳定)
> **后续关联**：第 73-86 章异步编程、专题库 Pin 投影

---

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

---

## 76.2 异步状态机与 !Unpin

大多数类型都实现了 `Unpin`，表示可以安全移动。异步状态机如果包含跨 `.await` 的自引用，编译器会将其标记为 `!Unpin`（通过 `PhantomPinned`），必须被 `Pin`。

异步状态机如果包含跨 `.await` 点的自引用，编译器会将其标记为 `!Unpin`，必须用 `Pin` 固定，否则在轮询过程中若状态机被移动，自引用将指向旧地址，产生未定义行为。

Pin 的基础用法（`Box::pin()`、`Pin::get_unchecked_mut()` 等）请参考第 51 章。

### 异步状态机的 !Unpin 契约

```rust
/// # Safety
/// ## 前置条件
/// - 状态机包含跨 `.await` 点的自引用字段
/// - 编译器自动标记为 `!Unpin`（通过生成的代码包含 `PhantomPinned`）
/// ## 不变量
/// - 状态机在 `Pin<&mut Self>` 被轮询期间地址不变
/// - 跨 `.await` 保存的引用/指针始终指向有效地址
/// ## 后置条件
/// - 状态机可被安全轮询而不会产生悬垂引用
/// ## 调用者责任
/// - **绝不移动** 被 `Pin<&mut Self>` 固定的状态机
/// - 不得在轮询间隙手动移动状态机
/// ## 违反后果
/// - 未定义行为：自引用指针指向旧地址
/// ## 验证方法
/// - Miri: `cargo miri test -p <crate>`
```

---

## 76.3 Box::pin() 固定 Future

在异步编程中，通常使用 `Box::pin()` 将 Future 固定在堆上，返回 `Pin<Box<T>>`：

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

### Box::pin Future 安全契约

```rust
/// # Safety
/// ## 前置条件
/// - Future 可能包含跨 `.await` 的自引用（由编译器自动标记 `!Unpin`）
/// - Future 已通过 `Box::pin` 固定在堆上
/// ## 不变量
/// - Future 地址在 `Pin<Box<Future>>` 生命周期内不变
/// - 跨 `.await` 保存的引用/指针始终指向有效地址
/// ## 后置条件
/// - Future 可被安全轮询而不会产生悬垂引用
/// ## 调用者责任
/// - **绝不移动** `Pin<Box<Future>>` 指向的 Future
/// - 不得在轮询间隙手动移动 Future
/// ## 违反后果
/// - 未定义行为：自引用指针指向旧地址
/// ## 验证方法
/// - Miri: `cargo miri test -p <crate>`
```

---

## 76.4 异步代码中的 Pin 示例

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

---

## 76.5 常见误区

| 误区 | 正确理解 |
|------|---------|
| Pin 防止所有修改 | Pin 只防止移动，不防止修改（若 `T: Unpin`，可修改） |
| 所有 Future 都必须手动 Box::pin | 大多数情况下，执行器（如 Tokio）会自动处理 Pin |
| Pin 只用于异步 | Pin 也用于自引用结构体（第 51 章） |

---

## 76.6 练习

### 练习 1：Box::pin 基础

编写一个 `async fn`，使用 `Box::pin()` 将其固定，通过 `as_mut()` 获取可变引用并修改内部值。

### 练习 2：Unpin 思考

思考：为什么大多数类型都是 `Unpin` 的，而异步状态机通常是 `!Unpin` 的？

### 练习 3：跨 await 的自引用

编写一个 `async fn`，在其中定义一个变量，在 `.await` 前后都使用该变量，理解编译器如何生成状态机。

---

## 小结

- `Pin<P>` 固定指针指向的数据，防止其被移动
- 异步 Future 的 `poll()` 接收 `Pin<&mut Self>`，确保轮询期间不被移动
- 跨 `.await` 点的局部变量会导致状态机自引用，必须用 `Pin` 固定
- `Box::pin()` 将 Future 固定在堆上
- 大多数类型是 `Unpin` 的，异步状态机通常是 `!Unpin` 的
- 所有 `unsafe` 操作（如 `get_unchecked_mut`）必须附带标准化安全契约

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

---

## 参考

- [The Rust Asynchronous Programming Book - Pin](https://rust-lang.github.io/async-book/)
- [Rust 标准库文档 - Pin](https://doc.rust-lang.org/std/pin/struct.Pin.html)
- [Rust 标准库文档 - Unpin](https://doc.rust-lang.org/std/marker/trait.Unpin.html)
- [第 51 章：Pin 与 Unpin：固定内存与自引用类型](../15-循环引用与自引用/51-pin-与-unpin-固定内存与自引用类型.md)
- [docs/unsafe-safety-contract-template.md](../docs/unsafe-safety-contract-template.md) - 标准化安全契约模板