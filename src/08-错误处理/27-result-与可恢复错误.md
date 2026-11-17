# 第 23 章：Result 与可恢复错误

&gt; **本章目标**：掌握 `Result<T, E>` 枚举的定义与用法，理解 `Ok` 与 `Err` 的含义，掌握 `match` 处理、`unwrap()`/`expect()`、`?` 算子等多种错误处理方式，能在实际程序中正确选择错误处理策略。

可恢复错误使用 `Result<T, E>` 枚举表示。`Result` 是标准库定义的枚举，有两个变体：`Ok(T)` 表示成功并包含返回值，`Err(E)` 表示失败并包含错误信息。

## 23.1 Result 定义

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

- `Ok(T)`：操作成功，包含返回值 `T`
- `Err(E)`：操作失败，包含错误信息 `E`

## 23.2 匹配 Result

最基本的处理方式是使用 `match`：

```rust,playable
use std::fs::File;

fn main() {
    let f = File::open("hello.txt");

    let f = match f {
        Ok(file) => file,
        Err(error) => panic!("打开文件失败：{:?}", error),
    };
}
```

如果你想根据错误类型做不同处理，可以在 `match` 的分支中判断：

```rust,playable
use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let f = File::open("hello.txt");

    let f = match f {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(fc) => fc,
                Err(e) => panic!("无法创建文件：{:?}", e),
            },
            other_error => panic!("打开文件失败：{:?}", other_error),
        },
    };
}
```

这种嵌套的 `match` 代码较为冗长，Rust 提供了更简洁的方法。

## 23.3 unwrap() 与 expect()

`unwrap()` 是 `Result<T, E>` 的一个方法，如果结果是 `Ok` 就返回内部值，如果是 `Err` 则调用 `panic!`：

```rust,playable
use std::fs::File;

fn main() {
    let f = File::open("hello.txt").unwrap();
}
```

`expect()` 与 `unwrap()` 类似，但允许你自定义 panic 错误信息，更便于调试：

```rust,playable
use std::fs::File;

fn main() {
    let f = File::open("hello.txt")
        .expect("hello.txt 应该存在于当前目录");
}
```

**建议**：在生产代码中谨慎使用 `unwrap()`，因为它会在错误时 panic。`expect()` 至少能提供更有意义的错误信息。

## 23.4 ? 算子与错误传播

当你编写的函数可能返回错误，但不想在这里立即处理，而是将错误传递给调用者时，可以使用 `?` 算子。

`?` 算子只能用于返回值为 `Result` 的函数中。如果结果是 `Ok`，则解包内部值并继续执行；如果是 `Err`，则将错误提前返回，函数立即结束。

### 基本用法

```rust,playable
use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let username_file_result = File::open("hello.txt");

    let mut username_file = match username_file_result {
        Ok(file) => file,
        Err(e) => return Err(e),
    };

    let mut username = String::new();

    match username_file.read_to_string(&mut username) {
        Ok(_) => Ok(username),
        Err(e) => Err(e),
    }
}
```

使用 `?` 算子后，等价代码可以大大简化：

```rust,playable
use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let mut username_file = File::open("hello.txt")?;
    let mut username = String::new();
    username_file.read_to_string(&mut username)?;
    Ok(username)
}
```

可以进一步链式调用：

```rust,playable
use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let mut username = String::new();
    File::open("hello.txt")?.read_to_string(&mut username)?;
    Ok(username)
}
```

### ? 算子的工作原理

`?` 算子在底层调用了 `From` trait，将错误类型转换为函数返回类型中的错误类型。这意味着如果你调用的函数返回 `io::Error`，而你的函数返回 `MyError`，`?` 会尝试将 `io::Error` 转换为 `MyError`（只要 `MyError` 实现了 `From<io::Error>`）。

### ? 与 Option

`?` 也可以用于 `Option<T>`。如果是 `None`，函数会提前返回 `None`；如果是 `Some`，则解包内部值继续执行。

```rust,playable
fn first_char(s: &str) -> Option<char> {
    s.chars().next()
}
```

## 23.5 可恢复错误的处理策略总结

| 方法 | 行为 | 适用场景 |
|------|------|---------|
| `match` | 完整处理 `Ok` 和 `Err` 两种情况 | 需要根据错误类型做不同处理 |
| `unwrap()` | `Ok` 返回值，`Err` panic | 原型开发、确定不会失败的情况 |
| `expect(msg)` | `Ok` 返回值，`Err` panic 并自定义信息 | 原型开发、希望 panic 信息更有意义 |
| `?` | `Ok` 解包继续，`Err` 提前返回 | 函数返回 `Result`，需要将错误传递给调用者 |
| `unwrap_or(default)` | `Ok` 返回值，`Err` 返回默认值 | 需要提供默认值的情况 |
| `unwrap_or_else(closure)` | `Ok` 返回值，`Err` 调用闭包生成默认值 | 默认值需要计算的情况 |

## 23.6 练习

### 练习 1：读取文件内容

编写一个函数 `read_to_string(path: &str) -> Result<String, io::Error>`，读取指定路径的文件并返回其内容。使用 `?` 算子简化错误处理。

在 `main` 函数中调用此函数，并使用 `match` 处理 `Ok` 和 `Err` 两种情况。

### 练习 2：解析整数

编写一个函数 `parse_positive(s: &str) -> Result<i32, String>`，将字符串解析为正整数。如果解析失败或解析结果不是正数，返回 `Err` 错误信息。

**提示**：使用 `s.parse::<i32>()` 解析，然后检查结果是否大于 0。

### 练习 3：组合多个错误源

编写一个函数，同时读取两个文件并将它们的内容拼接。使用 `?` 算子处理每个文件读取可能发生的错误。

**提示**：函数签名可以是 `fn read_two_files(path1: &str, path2: &str) -> Result<String, io::Error>`。

### 练习 4：自定义错误类型

定义一个枚举 `MyError`，包含 `IoError(io::Error)` 和 `ParseError(String)` 两个变体。为 `MyError` 实现 `From<io::Error>`，使 `?` 算子可以自动将 `io::Error` 转换为 `MyError`。

## 小结

- `Result<T, E>` 是可恢复错误的核心类型，有 `Ok(T)` 和 `Err(E)` 两个变体
- `match` 可完整处理两种情况，但代码较冗长
- `unwrap()` 会在 `Err` 时 panic，`expect()` 可自定义 panic 信息
- `?` 算子将错误传递给调用者，函数必须返回 `Result`
- `?` 底层使用 `From` trait 进行错误类型转换
- `?` 也可用于 `Option<T>`，`None` 时提前返回

## 参考

- [The Rust Programming Language - Result 与可恢复错误](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)
- [Rust By Example - Result](https://doc.rust-lang.org/rust-by-example/error/result.html)
