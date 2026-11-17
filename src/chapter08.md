# 第八章：错误处理

Rust 将错误分为两大类：**不可恢复错误**（unrecoverable errors）和**可恢复错误**（recoverable errors）。不可恢复错误通常意味着程序出现了 bug 或不该发生的情况，应该立即停止；可恢复错误则是操作失败的可能，程序可以选择重试、报错或使用默认值继续。

Rust 没有异常（exception）机制。相反，它使用 `panic!` 宏处理不可恢复错误，使用 `Result<T, E>` 枚举处理可恢复错误。

## 8.1 panic! 与不可恢复错误

当程序遇到无法继续的情况时，可以使用 `panic!` 宏。`panic!` 会打印错误信息，展开并清理栈上的数据，然后退出程序。

```rust,playable
fn main() {
    // panic!("崩溃了！"); // 取消注释会导致程序立即退出
}
```

默认情况下，`panic!` 会开始“展开”（unwinding）过程，沿着调用栈逐层清理每个函数的栈帧。如果你希望程序在 panic 时直接终止而不清理，可以在 `Cargo.toml` 中设置：

```toml
[profile.release]
panic = 'abort'
```

### 什么时候使用 panic

- 原型开发或编写示例代码时，不想处理错误
- 代码进入了“不可能发生”的状态（比如根据逻辑推断不可能为空的值却为空）
- 调用外部代码时，传入了无效参数

## 8.2 Result 与可恢复错误

可恢复错误使用 `Result<T, E>` 枚举表示：

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

- `Ok(T)`：操作成功，包含返回值 `T`
- `Err(E)`：操作失败，包含错误信息 `E`

### 匹配 Result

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

### 使用闭包和 unwrap / expect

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

## 8.3 ? 算子与错误传播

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

## 8.4 练习题

### 练习 1：读取文件内容

编写一个函数 `read_to_string(path: &str) -> Result<String, io::Error>`，读取指定路径的文件并返回其内容。使用 `?` 算子简化错误处理。

在 `main` 函数中调用此函数，并使用 `match` 处理 `Ok` 和 `Err` 两种情况。

### 练习 2：解析整数

编写一个函数 `parse_positive(s: &str) -> Result<i32, String>`，将字符串解析为正整数。如果解析失败或解析结果不是正数，返回 `Err` 错误信息。

**提示**：使用 `s.parse::<i32>()` 解析，然后检查结果是否大于 0。

### 练习 3：组合多个错误源

编写一个函数，同时读取两个文件并将它们的内容拼接。使用 `?` 算子处理每个文件读取可能发生的错误。

**提示**：函数签名可以是 `fn read_two_files(path1: &str, path2: &str) -> Result<String, io::Error>`。
