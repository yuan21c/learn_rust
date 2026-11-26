# 第 42 章：条件编译 Features

> **本章目标**：理解 Cargo Features（特性）的概念与作用，掌握在 `Cargo.toml` 中定义和使用 feature 的语法，掌握代码中的 `#[cfg(feature = "...")]` 属性，理解默认特性与可选依赖，能为 crate 设计灵活的特性系统。

Features（特性）是 Cargo 提供的条件编译机制，允许你根据用户的需求选择性地编译代码。通过特性，可以将 crate 的功能拆分为多个可选模块，减少不必要的依赖和编译产物。

## 42.1 定义特性

在 `Cargo.toml` 的 `[features]` 部分定义特性：

```toml
[package]
name = "my_crate"
version = "0.1.0"
edition = "2021"

[features]
default = ["std"]       # 默认启用 std 特性
std = []                # 标准库支持
serde = ["dep:serde"]   # 启用 serde 支持，并启用 serde 依赖
```

### 特性语法

```toml
[features]
# 简单特性，不带依赖
feature_a = []

# 特性依赖另一个特性
feature_b = ["feature_a"]

# 特性启用一个可选依赖
feature_c = ["dep:some_crate"]
```

## 42.2 可选依赖

可选依赖是在 `Cargo.toml` 的 `[dependencies]` 部分标记 `optional = true` 的依赖，只有当对应的特性启用时才会编译和链接：

```toml
[dependencies]
serde = { version = "1.0", optional = true }

[features]
default = []
serde = ["dep:serde"]
```

当用户启用 `serde` 特性时，`serde` crate 才会被编译；否则不会下载和编译 `serde`。

## 42.3 代码中的条件编译

使用 `#[cfg(feature = "...")]` 属性在代码中根据特性条件编译：

```rust,playable
// 仅在启用 "serde" 特性时才编译此代码
#[cfg(feature = "serde")]
impl serde::Serialize for MyStruct {
    // ...
}

// 多个特性同时满足时编译
#[cfg(all(feature = "feature_a", feature = "feature_b"))]
fn only_when_both_enabled() {}

// 至少一个特性满足时编译
#[cfg(any(feature = "feature_a", feature = "feature_b"))]
fn when_either_enabled() {}

#[cfg(not(feature = "feature_a"))]
fn when_feature_a_disabled() {}
```

### `cfg!` 宏

除了 `#[cfg(...)]` 属性，还可以使用 `cfg!` 宏在表达式中进行条件编译：

```rust,playable
fn main() {
    if cfg!(feature = "serde") {
        println!("serde 特性已启用");
    } else {
        println!("serde 特性未启用");
    }
}
```

## 42.4 默认特性

`default` 特性决定了 crate 默认启用哪些特性。如果不希望任何特性默认启用，可以设置 `default = []`：

```toml
[features]
default = []

# 用户可以手动启用
std = []
serde = ["dep:serde"]
```

### 禁用默认特性

在依赖其他 crate 时，可以禁用其默认特性，只启用需要的特性：

```toml
[dependencies]
my_crate = { version = "0.1", default-features = false, features = ["serde"] }
```

这可以减少不必要的依赖，缩短编译时间。

## 42.5 特性的传递性

特性是传递的：如果 crate A 依赖 crate B，且 B 启用了某个特性，那么 A 的构建会包含 B 的该特性。不同 crate 对同一个依赖启用不同特性时，Cargo 会合并特性（特性是累加的，不会互斥）。

例如：
- crate X 依赖 `serde`，启用 `serde/derive` 特性
- crate Y 依赖 `serde`，启用 `serde/rc` 特性
- 最终 `serde` 会同时启用 `derive` 和 `rc` 特性

## 42.6 常见使用场景

| 场景 | 实现方式 |
|------|---------|
| 可选的序列化支持 | `serde` 可选依赖 + `#[cfg(feature = "serde")]` |
| 标准库 vs `no_std` 支持 | `std` 特性控制是否使用标准库 |
| 后端选择（如不同数据库驱动） | 多个互斥特性，每个对应一个后端 |
| 调试日志 | `logging` 特性控制是否包含日志代码 |
| 实验性功能 | `experimental` 特性，默认关闭 |

### no_std 示例

```toml
[features]
default = ["std"]
std = []
```

```rust
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "std")]
use std::println;

#[cfg(not(feature = "std"))]
use core::println;
```

## 42.7 练习

### 练习 1：定义特性

创建一个库包，在 `Cargo.toml` 中定义两个特性：`serde` 和 `compression`。`serde` 特性启用 `serde` 可选依赖，`compression` 特性启用 `flate2` 可选依赖。

### 练习 2：条件编译代码

在库代码中，为启用 `serde` 特性时实现 `Serialize` 和 `Deserialize` trait；为启用 `compression` 特性时提供压缩函数。使用 `#[cfg(feature = "...")]` 控制编译。

### 练习 3：默认特性与禁用

尝试不同的 `default` 特性设置（`default = ["serde"]` 和 `default = []`），观察 `cargo build` 时的差异。尝试使用 `default-features = false` 依赖你的 crate，确认特性是否按预期启用。

### 练习 4：多特性组合

编写一个函数，只有当同时启用 `serde` 和 `compression` 特性时才可用，使用 `#[cfg(all(feature = "serde", feature = "compression"))]`。

## 小结

- Features 是 Cargo 的条件编译机制，在 `Cargo.toml` 的 `[features]` 中定义
- 可选依赖使用 `optional = true` 标记，特性可通过 `dep:名称` 启用可选依赖
- 代码中使用 `#[cfg(feature = "...")]` 属性进行条件编译
- `default` 特性控制默认启用哪些特性，`default = []` 表示不启用任何默认特性
- 依赖时可用 `default-features = false` 禁用默认特性，再手动启用需要的特性
- 特性是传递且累加的，不会互斥

## 参考

- [Cargo Book - 特性](https://doc.rust-lang.org/cargo/reference/features.html)
- [The Rust Programming Language - 条件编译](https://doc.rust-lang.org/book/ch14-04-installing-binaries.html) (注：相关内容)
- [serde crate 特性文档](https://docs.serde.rs/)
