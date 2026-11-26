# 第 2 章：Hello World 与 Cargo 基础

> **本章目标**：编写并运行第一个 Rust 程序，理解 `main` 函数作为程序入口，掌握 Cargo 项目的目录结构和常用命令，能够使用 `cargo new`、`cargo run`、`cargo build`、`cargo check`、`cargo test` 完成编译、运行、检查和测试。

Rust 程序的入口函数是 `main`。我们先编写一个最简单的 "Hello, world!" 程序，再介绍 Cargo —— Rust 的包管理器和构建系统。

## 2.1 手动编译（不使用 Cargo）

创建一个文件 `main.rs`，内容如下：

```rust,playable
fn main() {
    println!("Hello, world!");
}
```

然后在终端中运行：

```bash
rustc main.rs
./main
```

你应该会看到输出：

```
Hello, world!
```

`rustc` 是 Rust 编译器，它将源码编译为机器码，生成一个可执行二进制文件。对于简单的单文件程序，直接用 `rustc` 编译即可；但随着项目变大，手动管理依赖和编译选项会变得非常麻烦，这时就需要 Cargo 了。

## 2.2 使用 Cargo（推荐）

Cargo 是 Rust 的包管理器和构建系统，类似于其他语言中的 npm、pip 或 Maven。它负责编译代码、下载依赖、运行测试、生成文档等。

### 创建新项目

```bash
cargo new hello_rust
cd hello_rust
```

这会创建一个名为 `hello_rust` 的目录，包含以下结构：

```
hello_rust/
├── Cargo.toml   # 项目清单文件，定义依赖和元数据
└── src/
    └── main.rs  # 源代码
```

打开 `src/main.rs`，你会看到 Cargo 已经生成了 Hello World 代码：

```rust,playable
fn main() {
    println!("Hello, world!");
}
```

### 编译运行

```bash
cargo run
```

输出：

```
Hello, world!
```

`cargo run` 会先编译项目（如果有变更），然后运行生成的二进制文件。编译产物默认放在 `target/` 目录下。

### 常用 Cargo 命令

| 命令 | 说明 |
|------|------|
| `cargo new <项目名>` | 创建新项目 |
| `cargo build` | 编译项目（不运行） |
| `cargo run` | 编译并运行项目 |
| `cargo check` | 快速检查代码是否能编译，不生成二进制 |
| `cargo test` | 运行测试 |
| `cargo doc` | 生成文档 |
| `cargo build --release` | 以优化模式编译（生产环境） |

### Cargo.toml 项目清单

打开 `Cargo.toml`，你会看到类似下面的内容：

```toml
[package]
name = "hello_rust"
version = "0.1.0"
edition = "2021"

[dependencies]
```

- `[package]`：定义包的元数据，包括名称、版本、Rust Edition 等
- `[dependencies]`：列出项目依赖的第三方 crate，后续章节会详细介绍如何添加依赖

### Cargo.lock 依赖锁定文件

`Cargo.lock` 文件记录了项目所有依赖的精确版本，确保构建可重复。

**提交策略**：
- **二进制项目（应用程序）**：建议将 `Cargo.lock` 提交到版本控制，确保所有开发者和构建环境使用相同的依赖版本。
- **库项目**：建议不提交 `Cargo.lock`，让依赖的应用程序自行决定依赖版本，避免版本冲突。

`.gitignore` 中通常会对 `Cargo.lock` 做相应配置，根据项目类型选择是否忽略。

### 编译模式：调试 vs 发布

默认情况下，`cargo build` 以调试模式编译，生成的二进制包含调试信息，编译更快但运行性能较低。发布构建使用 `--release` 标志：

```bash
cargo build --release
```

发布构建会启用编译器优化，生成的二进制运行更快，但编译时间更长，适合生产环境发布。

## 2.3 程序的基本结构

Rust 源码文件的扩展名是 `.rs`。一个典型的 Rust 程序由函数组成，`main` 函数是程序的入口：

```rust,playable
fn main() {
    println!("Hello, world!");
}
```

- `fn`：定义函数的关键字
- `main`：函数名，特殊的入口函数，程序从这里开始执行
- `()`：参数列表，`main` 函数不接受参数
- `{}`：函数体，包含要执行的代码
- `println!`：Rust 宏（注意感叹号 `!`），用于向控制台打印文本并换行
- `;`：语句结束符

> `println!` 后面的 `!` 表示这是一个**宏**而不是普通函数。Rust 宏可以生成代码，扩展语法。后续章节会详细介绍宏编程。

## 2.4 练习

### 练习 1：修改 Hello World

将上面的 `println!` 字符串修改为打印你的名字，然后使用 `cargo run` 运行程序，确认输出正确。

### 练习 2：多行输出

编写一个程序，分别打印三行文字：

1. 第一行：`你好，Rust！`
2. 第二行：`这是我的第一个 Rust 程序。`
3. 第三行：`期待学习更多内容。`

使用 `cargo run` 验证输出。

### 练习 3：对比 rustc 与 cargo

分别使用 `rustc main.rs` 和 `cargo run` 运行同一个 Hello World 程序，观察两者在输出、生成文件位置上的差异，并说明为什么更推荐使用 Cargo。

## 小结

- Rust 程序的入口是 `main` 函数
- `rustc` 可直接编译单个 `.rs` 文件，适合简单场景
- Cargo 是 Rust 的包管理器和构建系统，推荐用于实际项目
- `cargo new` 创建项目，`cargo run` 编译并运行，`cargo build` 仅编译，`cargo check` 快速检查
- `Cargo.toml` 定义项目元数据和依赖
- `cargo build --release` 生成优化后的发布版本

## 参考

- [The Rust Programming Language - Hello, World!](https://doc.rust-lang.org/book/ch01-02-hello-world.html)
- [The Rust Programming Language - Hello, Cargo!](https://doc.rust-lang.org/book/ch01-03-hello-cargo.html)
- [Cargo Book - 概述](https://doc.rust-lang.org/cargo/index.html)
