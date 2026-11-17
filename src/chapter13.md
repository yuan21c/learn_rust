# 第十三章：Cargo 与 Crates.io 更多内容

本章深入讲解 Cargo 的进阶功能：发布 Crate 到 Crates.io、工作区（Workspace）管理、构建脚本（build.rs）和条件编译（Features）。这些功能在开发中大型 Rust 项目时非常有用。

## 13.1 发布 Crate 到 Crates.io

Crates.io 是 Rust 社区的官方包注册中心。你可以将自己的库发布到 Crates.io，供其他开发者使用。

### 准备发布

在 `Cargo.toml` 中确保包含以下字段：

```toml
[package]
name = "你的 crate 名称"          # 必须是唯一的，在 crates.io 上不能重复
version = "0.1.0"
edition = "2021"
authors = ["你的名字 <你的邮箱>"]
description = "对 crate 的简短描述"
license = "MIT OR Apache-2.0"
repository = "https://github.com/你的用户名/你的仓库"
```

### 登录并发布

```bash
# 登录 crates.io（需要 API token）
cargo login

# 检查是否可以发布（不会真正上传）
cargo publish --dry-run

# 真正发布
cargo publish
```

发布后，你的 crate 就可以被其他项目通过 `cargo add 你的 crate 名称` 引用了。

### 版本管理

使用 [语义化版本控制（SemVer）](https://semver.org/):
- 主版本号：不兼容的 API 修改
- 次版本号：向后兼容的功能性新增
- 修订号：向后兼容的问题修正

## 13.2 工作区（Workspace）

工作区允许你将多个 Crate 组织在一起，共享 `target/` 目录和 `Cargo.lock` 文件。适用于大型项目或需要紧密协作的多个库。

### 创建工作区

在工作区根目录创建 `Cargo.toml`：

```toml
[workspace]
members = [
    "adder",
    "display",
]
```

每个成员是一个独立的 crate，有自己的 `Cargo.toml` 和源代码目录：

```
workspace/
├── Cargo.toml          # 工作区根清单
├── adder/
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs
└── display/
    ├── Cargo.toml
    └── src/
        └── main.rs
```

### 在工作区中引用成员

成员之间可以通过 `path` 依赖引用：

```toml
# display/Cargo.toml
[dependencies]
adder = { path = "../adder" }
```

然后在工作区根目录运行 `cargo build`，所有成员会被一起编译。

###  resolver 设置

如果工作区成员使用了 edition 2021，建议在工作区根 `Cargo.toml` 中显式指定：

```toml
[workspace]
resolver = "2"
members = [
    "adder",
    "display",
]
```

## 13.3 构建脚本 build.rs

构建脚本允许你在 Cargo 编译 crate 之前执行自定义代码。常见用途包括：生成 Rust 代码、编译 C/C++ 代码、查找系统库等。

### 使用构建脚本

在 crate 根目录创建 `build.rs`：

```rust
fn main() {
    println!("cargo:rerun-if-changed=src/template.txt");
    
    // 在这里编写构建逻辑
}
```

`cargo:rerun-if-changed` 告诉 Cargo 只在指定文件变化时重新运行构建脚本，避免每次都重新编译。

### 输出 cargo 指令

构建脚本可以通过 `println!` 输出特殊指令，通知 Cargo 如何处理：

| 指令 | 说明 |
|------|------|
| `cargo:rustc-link-lib=库名` | 链接指定的库 |
| `cargo:rustc-link-search=路径` | 添加库搜索路径 |
| `cargo:rerun-if-changed=路径` | 仅在路径变化时重新运行构建脚本 |
| `cargo:warning=信息` | 显示警告 |

构建脚本生成的文件可以通过 `std::env::var("OUT_DIR")` 获取输出目录。

## 13.4 条件编译 Features

Features 允许你有条件地编译代码，类似于其他语言的“编译开关”。适用于可选依赖、平台特定代码等。

### 定义 Features

在 `Cargo.toml` 中：

```toml
[package]
name = "mylib"
version = "0.1.0"
edition = "2021"

[features]
default = ["std"]          # 默认启用 std feature
std = []                   # 标准库支持
serde = ["dep:serde"]      # 启用 serde 支持，同时启用 serde 依赖

[dependencies]
serde = { version = "1.0", optional = true }
```

### 在代码中使用

```rust,playable
#[cfg(feature = "serde")]
fn serialize_data(data: &str) -> String {
    serde_json::to_string(data).unwrap()
}

#[cfg(not(feature = "serde"))]
fn serialize_data(data: &str) -> String {
    data.to_string()
}
```

### 启用 Features

```bash
# 安装带 serde feature 的 crate
cargo add mylib --features serde

# 或在 Cargo.toml 中指定
[dependencies]
mylib = { version = "0.1", features = ["serde"] }
```

## 13.4 练习题

### 练习 1：创建工作区

创建一个包含两个 crate 的工作区：一个库 crate `math_utils`（提供加减乘除函数）和一个二进制 crate `math_cli`（调用库 crate 的功能并在命令行运行）。在工作区根目录运行 `cargo build` 确保两个 crate 都能编译通过。

### 练习 2：自定义构建脚本

为一个 crate 编写 `build.rs`，在构建时打印一条信息（如 `cargo:warning=正在构建自定义版本`），并验证 `cargo build` 时能看到这条信息。

### 练习 3：条件编译 Features

为一个 crate 定义两个 feature：`debug` 和 `release`。当启用 `debug` 时，编译额外的调试日志代码；当启用 `release` 时，编译优化后的代码。在 `Cargo.toml` 中测试不同 feature 组合的编译结果。
