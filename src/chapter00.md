# 第 0 章：前言与安装

本章介绍如何安装 Rust 工具链，编写第一个 Rust 程序，并了解 Cargo 的基本用法。所有代码示例都可以直接在浏览器中运行，无需复制到本地。

## 0.1 为什么要学习 Rust

Rust 是一门注重安全、并发和性能的系统编程语言。它通过所有权系统在编译期消除大类内存安全问题，无需垃圾回收器，同时提供与 C/C++ 相当的运行时性能。

如果你已经掌握了一门或多门编程语言（如 Python、Java、C++、Go 或 JavaScript），学习 Rust 的主要挑战不在于语法，而在于**所有权与借用**这套独特的内存管理模型。我们会在后面的章节详细讲解。

## 0.2 安装 Rust (rustup)

官方推荐的安装方式是使用 `rustup` —— Rust 的工具链管理器。它可以同时管理多个 Rust 版本（稳定版、测试版、每日构建版），并方便地切换。

### 在 Linux 或 macOS 上安装

打开终端，运行以下命令：

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

安装完成后，按照提示将 Rust 的二进制目录（通常是 `~/.cargo/bin`）添加到 `PATH` 环境变量中，然后重新打开终端。

### 在 Windows 上安装

下载并运行 [rustup-init.exe](https://rustup.rs/)，按照向导完成安装。

### 验证安装

安装完成后，在终端中运行以下命令，应该能看到版本号：

```bash
rustc --version
cargo --version
```

如果输出类似如下内容，说明安装成功：

```
rustc 1.99.1
cargo 1.99.1
```

## 0.3 Hello World 与 Cargo 基础

Rust 程序的入口函数是 `main`。我们先编写一个最简单的 "Hello, world!" 程序。

### 手动编译（不使用 Cargo）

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

### 使用 Cargo（推荐）

Cargo 是 Rust 的包管理器和构建系统，类似于其他语言中的 npm、pip 或 Maven。它负责编译代码、下载依赖、运行测试等。

#### 创建新项目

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

#### 编译运行

```bash
cargo run
```

输出：

```
Hello, world!
```

#### 常用 Cargo 命令

| 命令 | 说明 |
|------|------|
| `cargo new <项目名>` | 创建新项目 |
| `cargo build` | 编译项目（不运行） |
| `cargo run` | 编译并运行项目 |
| `cargo check` | 快速检查代码是否能编译，不生成二进制 |
| `cargo test` | 运行测试 |
| `cargo doc` | 生成文档 |
| `cargo build --release` | 以优化模式编译（生产环境） |

## 0.4 练习题

### 练习 1：安装验证

在你的终端中运行 `rustc --version` 和 `cargo --version`，确认 Rust 工具链已正确安装。如果看到了版本号，说明安装成功。

### 练习 2：修改 Hello World

将上面的 `println!` 字符串修改为打印你的名字，然后使用 `cargo run` 运行程序，确认输出正确。

### 练习 3：多行输出

编写一个程序，分别打印三行文字：
1. 第一行：`你好，Rust！`
2. 第二行：`这是我的第一个 Rust 程序。`
3. 第三行：`期待学习更多内容。`

使用 `cargo run` 验证输出。
