# 第 22 章：panic! 与不可恢复错误

&gt; **本章目标**：理解 Rust 中不可恢复错误与可恢复错误的区别，掌握 `panic!` 宏的使用场景与行为，了解 panic 时的栈展开与立即终止两种策略，并能在 Cargo.toml 中配置 panic 策略。

Rust 将错误分为两大类：**不可恢复错误（unrecoverable errors）**和**可恢复错误（recoverable errors）**。不可恢复错误意味着程序遇到了无法继续的情况，应该立即停止；可恢复错误则是操作失败的可能，程序可以选择重试、报错或使用默认值继续。第 23 章会详细讲解可恢复错误的 `Result<T, E>`，本章聚焦不可恢复错误的 `panic!`。

## 22.1 panic! 宏

当程序遇到无法继续的情况时，可以使用 `panic!` 宏。`panic!` 会打印错误信息，开始展开并清理栈上的数据，然后退出程序：

```rust,playable
fn main() {
    // panic!("崩溃了！"); // 取消注释会导致程序立即退出
}
```

### panic 的行为

默认情况下，`panic!` 会开始“展开”（unwinding）过程，沿着调用栈逐层清理每个函数的栈帧。展开过程中，Rust 会回收每个栈帧上的数据，确保不会泄漏内存。

如果你希望程序在 panic 时直接终止而不清理，可以在 `Cargo.toml` 中设置：

```toml
[profile.release]
panic = 'abort'
```

这样发布构建时，panic 会立即中止进程，不进行栈展开，二进制文件体积也会更小。

## 22.2 什么时候使用 panic

以下情况适合使用 `panic!`：

1. **原型开发或编写示例代码时，不想处理错误**：快速验证想法时，可以用 `panic!` 避免编写冗长的错误处理代码
2. **代码进入了“不可能发生”的状态**：比如根据逻辑推断不可能为空的值却为空，这通常意味着程序有 bug
3. **调用外部代码时，传入了无效参数**：比如函数要求参数必须是正数，但调用者传入了负数，这属于调用方错误

### 示例：访问数组越界

```rust,playable
fn main() {
    let v = vec![1, 2, 3];
    let index = 100;
    // 如果 index 超出范围，Rust 会自动 panic
    println!("{}", v[index]);
}
```

运行会输出类似：

```
thread 'main' panicked at 'index out of bounds: the len is 3 but the index is 100'
```

这里 Rust 自动 panic，因为访问越界会导致内存安全问题，属于不可恢复错误。

### 示例：自定义 panic 信息

```rust,playable
fn main() {
    let v = vec![1, 2, 3];
    let index = 100;
    if index >= v.len() {
        panic!("索引 {} 超出范围，向量长度为 {}", index, v.len());
    }
    println!("{}", v[index]);
}
```

## 22.3 回溯信息（Backtrace）

当程序 panic 时，Rust 会打印 panic 发生的位置。如果想看到完整的调用栈回溯，可以设置环境变量 `RUST_BACKTRACE`：

```bash
RUST_BACKTRACE=1 cargo run
```

这会显示从程序入口到 panic 点的完整调用链，便于调试定位问题。

&gt; 在生产环境中通常不需要开启回溯，因为它会暴露内部调用信息；在开发和测试阶段很有用。

## 22.4 panic 与可恢复错误的对比

| 特性 | `panic!`（不可恢复） | `Result<T, E>`（可恢复） |
|------|---------------------|------------------------|
| 行为 | 打印信息，展开栈，退出程序 | 返回错误值，由调用者决定如何处理 |
| 适用场景 | 编程错误、不可能的状态、无效参数 | 预期的失败情况（如文件不存在、网络超时） |
| 调用方能否处理 | 不能，程序终止 | 能，使用 `match`、`?` 等处理 |
| 第几章详解 | 本章（第 22 章） | 第 23 章 |

## 22.5 练习

### 练习 1：触发 panic

编写一个程序，定义一个函数 `access_element(v: &[i32], index: usize) -> i32`，在 `index` 超出范围时使用 `panic!` 抛出自定义错误信息，否则返回元素。在 `main` 中测试有效索引和无效索引两种情况。

### 练习 2：配置 abort 策略

在 `Cargo.toml` 的 `[profile.release]` 中添加 `panic = 'abort'`，编写一个会 panic 的程序，分别用 `cargo run`（调试模式）和 `cargo run --release`（发布模式）运行，观察 panic 行为的差异（调试模式会展开栈，发布模式会直接终止）。

### 练习 3：查看回溯

编写一个会 panic 的程序，设置 `RUST_BACKTRACE=1` 运行，观察打印的调用栈回溯信息，理解如何利用回溯定位问题。

## 小结

- `panic!` 宏用于处理不可恢复错误，会打印信息、展开栈并退出程序
- 默认 panic 会清理栈帧；设置 `panic = 'abort'` 可直接终止进程
- 适合用于原型开发、不可能的状态、无效参数等场景
- `RUST_BACKTRACE=1` 可查看完整的调用栈回溯
- 可恢复错误使用 `Result<T, E>`，将在第 23 章详解

## 参考

- [The Rust Programming Language - panic! 与不可恢复错误](https://doc.rust-lang.org/book/ch09-01-unrecoverable-errors-with-panic.html)
- [Rust By Example - panic](https://doc.rust-lang.org/rust-by-example/error/panic.html)
