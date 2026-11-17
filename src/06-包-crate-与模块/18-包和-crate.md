# 第 18 章：包和 Crate

&gt; **本章目标**：理解 Rust 中“包（Package）”与“Crate”的区别，掌握 Cargo.toml 中 package 与 crate 的定义方式，了解二进制 crate 与库 crate 的用途，能正确创建和组织包。

在 Rust 的生态系统中，**包（Package）**和**Crate** 是两个容易混淆但含义不同的概念。本章详细讲解它们的区别、关系，以及如何通过 Cargo 定义和管理包。

## 18.1 包 vs Crate

- **Crate**：编译的最小单位。每次 `rustc` 编译一个输入文件，就会生成一个 crate。crate 可以是二进制的（可执行文件）或库的（可被其他项目依赖）。
- **包（Package）**：提供一组功能的 Cargo 项目。一个包包含一个 `Cargo.toml` 清单文件，用于说明如何构建该包中的 crate。一个包最多包含一个**库 crate**，但可以包含任意数量的**二进制 crate**。

## 18.2 包的结构

一个典型的包目录结构如下：

```
my_package/
├── Cargo.toml        # 包的清单，定义元数据与依赖
├── Cargo.lock        # 锁定依赖版本（应用项目应提交，库项目可选）
└── src/
    ├── main.rs       # 二进制 crate 的入口（如果存在）
    └── lib.rs        # 库 crate 的入口（如果存在）
```

关键规则：
- 如果 `src/` 中只有 `main.rs`，则包只包含一个二进制 crate
- 如果 `src/` 中只有 `lib.rs`，则包只包含一个库 crate
- 如果 `src/` 中同时有 `main.rs` 和 `lib.rs`，则包同时包含一个二进制 crate 和一个库 crate，二进制 crate 可以通过库 crate 的公有 API 来使用该库
- 其他文件放在 `src/bin/` 目录下，每个文件都是一个独立的二进制 crate

## 18.2 二进制 Crate 与 库 Crate

### 二进制 crate（Binary Crate）

二进制 crate 可以编译为可执行文件，是可以运行的程序。入口是 `src/main.rs` 中的 `main` 函数。第 2 章（Hello World 与 Cargo 基础）中的项目就是一个二进制 crate。

### 库 crate（Library Crate）

库 crate 不可运行，只能被其他项目依赖使用。入口是 `src/lib.rs`，其中定义的公有项（`pub`）可以被其他包使用。

创建一个库包：

```bash
cargo new --lib my_library
```

生成的 `src/lib.rs` 内容如下：

```rust,playable
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

### 混合包

一个包可以同时包含库 crate 和二进制 crate。二进制 crate 可以调用库 crate 中的公有函数：

```
my_package/
├── Cargo.toml
└── src/
    ├── main.rs    # 二进制 crate，可调用 my_package::add
    └── lib.rs     # 库 crate，定义 add 函数
```

在 `main.rs` 中使用本包的库：

```rust,playable
use my_package::add;

fn main() {
    println!("2 + 3 = {}", add(2, 3));
}
```

&gt; 注意：`my_package` 是包名，在 `Cargo.toml` 的 `[package]` 部分定义的 `name` 字段。使用时通过包名导入库中的公有项。

## 18.3 Cargo.toml 中的 Package 定义

打开 `Cargo.toml`，可以看到类似下面的内容：

```toml
[package]
name = "my_package"
version = "0.1.0"
edition = "2021"

[dependencies]
```

- `name`：包的名称，用于在代码中导入该包的库 crate，也是发布到 crates.io 时的标识符
- `version`：包的版本号，遵循语义化版本（SemVer）
- `edition`：Rust Edition（版本），如 2021，决定了语言的某些行为差异

## 18.4 依赖管理

包可以在 `[dependencies]` 中列出依赖的第三方 crate。例如使用 `rand` 库：

```toml
[dependencies]
rand = "0.8"
```

运行 `cargo build` 或 `cargo run` 时，Cargo 会自动下载并编译依赖，并将版本锁定在 `Cargo.lock` 中。

## 18.5 如何选择

| 需求 | 推荐 crate 类型 |
|------|----------------|
| 编写可运行的程序（如 CLI 工具、服务器） | 二进制 crate（`src/main.rs`） |
| 编写可被他人复用的库代码 | 库 crate（`src/lib.rs`） |
| 库 + 示例/工具程序 | 混合包（同时有 `main.rs` 和 `lib.rs`） |

## 18.6 练习

### 练习 1：创建库包

使用 `cargo new --lib math_utils` 创建一个库包，在 `src/lib.rs` 中定义一个公共函数 `multiply(a: i32, b: i32) -> i32`，返回两个数的乘积。

### 练习 2：在二进制中使用库

创建一个新的二进制包，在 `Cargo.toml` 中通过路径依赖引用上面的 `math_utils` 库，在 `main.rs` 中调用 `multiply` 并打印结果。

### 练习 3：混合包实践

在一个包中同时创建 `src/lib.rs` 和 `src/main.rs`，库中定义一个公共常量，二进制 crate 中引用并打印该常量。

## 小结

- Crate 是编译的最小单位，分为二进制 crate 和库 crate
- 包（Package）是一个 Cargo 项目，包含 `Cargo.toml` 和源代码
- 一个包最多包含一个库 crate，但可包含多个二进制 crate
- 二进制 crate 入口是 `src/main.rs`，库 crate 入口是 `src/lib.rs`
- `Cargo.toml` 中的 `name` 字段定义包名，用于代码中导入库

## 参考

- [The Rust Programming Language - 包和 Crate](https://doc.rust-lang.org/book/ch07-01-packages-and-crates.html)
- [Cargo Book - 清单格式](https://doc.rust-lang.org/cargo/reference/manifest.html)
