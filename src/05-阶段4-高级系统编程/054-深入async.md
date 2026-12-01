# 第 054 章：深入 async
## 本章定位

本章建立在第 051 章的 Future/Waker 模型和第 052 章的 async/await 使用基础之上，进一步讨论编译器生成的状态机、跨 await 点保存的状态、Pin、Send、'static 与取消语义。这里关注语言与运行时交界处的机制，不重复介绍异步 I/O 的一般动机。


## 学习目标

- 理解 async/await 如何被编译为状态机 Future。
- 识别跨越 await 点的局部变量。
- 正确理解 Pin、Unpin 和自引用状态机。
- 区分 Future 的 Send/'static 约束与 Pin 的地址稳定保证。

## 1. async fn 的状态机模型

`async fn` 调用时返回一个匿名 Future。编译器会把函数体转换为状态机：每个可能挂起的位置都需要保存足够的状态，使 Future 下一次被 poll 时能从正确位置继续。

示例：

```rust
async fn calculate() -> i32 {
    let left = task_a().await;
    let right = task_b(left).await;
    left + right
}
```

概念上，生成的状态机会保存：
- 当前执行到哪个 await 阶段；
- 挂起后仍然需要使用的局部变量；
- 当前等待的子 Future。

编译器生成的具体结构和状态数量属于实现细节，不能简单断言“每个 await 点恰好对应一个独立状态”。

## 2. 跨 await 点的局部变量

在 await 之后仍会使用的局部变量，需要保存在 Future 的状态中：

```rust
async fn example() {
    let text = String::from("hello");
    tokio::task::yield_now().await;
    println!("{text}");
}
```

这里 text 必须在任务挂起期间保持存活，因此会成为 Future 状态的一部分。若某个局部变量在 await 之后不再使用，编译器通常不需要让它跨越该挂起点存活。

## 3. Pin、Unpin 与地址稳定

Future::poll 的签名接收 `Pin<&mut Self>`。这是因为某些 Future 可能包含自引用状态；一旦这类值被固定，安全代码不能再随意移动它。

要点：
- Unpin 类型可以在 Pin 包装下安全地移动其值；Pin 对其不提供额外的禁止移动效果。
- !Unpin 类型一旦被 Pin 固定，就必须保持其内存地址稳定，直到该 Pin 保证结束。
- Pin 不会自动创建自引用，也不会让一个错误的指针变正确。
- 并非每个 async Future 都必然包含自引用；是否 Unpin 取决于生成状态及其捕获/持有的类型。

Pin 保护的是被固定对象的移动约束，不是“所有字段都永远不能改变”。字段仍可按类型规则被修改；不能移动的是会破坏 !Unpin 对象地址稳定保证的整体值。

## 4. 为什么 tokio::spawn 需要 Send + 'static

Tokio 多线程运行时可能把任务从一个工作线程迁移到另一个线程，因此 `tokio::spawn` 要求任务 Future 满足 Send。spawn 的任务也可能比当前函数调用存活更久，因此 Future 必须是 'static，即不能借用当前栈帧中可能提前失效的数据。

这两个约束与 Pin 的作用不同：
- Send：Future 可以安全地在线程间移动。
- 'static：Future 不包含短于 'static 的外部借用。
- Pin：固定 !Unpin Future 的地址，避免移动破坏自引用。

例如：

```rust
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let value = Arc::new(String::from("shared"));

    let task_value = Arc::clone(&value);
    let handle = tokio::spawn(async move {
        println!("{task_value}");
    });

    handle.await.unwrap();
}
```

若 Future 在 await 之间持有 Rc<T> 等非 Send 值，就可能不满足 spawn 的 Send 约束。将非 Send 值的作用域限制在 await 之前、使用适当的线程安全类型，或选择支持本地任务的 API，才是针对约束的处理方式。

## 5. 取消与析构

Future 被 drop 时，其状态会被销毁，已持有的资源按 Rust 的析构规则释放。但这不意味着异步操作已经“回滚”：若 Future 在 drop 前已经向远端发送请求、写入文件或修改外部状态，这些副作用可能已经发生。

因此，取消安全是 API 行为的一部分：
- 有些操作在被取消后可以安全重试；
- 有些操作可能已经消费了部分输入或产生部分输出；
- 对不具备取消安全性的操作，应避免在可能被 select! 取消的路径中直接反复创建和丢弃。

## 6. 练习

1. 编写一个含两个 await 点的 async fn，标出哪些局部变量需要跨挂起点保存。
2. 比较一个只含整数的 Future 与一个持有非 Unpin 字段的 Future，理解 Unpin 的差异。
3. 解释 Send、'static 和 Pin 分别解决什么问题。
4. 讨论一个异步写入操作在 Future 被 drop 时是否可能留下部分外部副作用。

## 小结

async/await 生成状态机 Future；跨 await 仍然需要的值保存在状态中。Pin 为 !Unpin Future 提供地址稳定保证。Send 和 'static 是任务迁移与生命周期约束，不应与 Pin 混为一谈。Future 被取消时会 drop，但外部副作用不一定回滚。
