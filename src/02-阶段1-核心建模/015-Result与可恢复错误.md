# 第 015 章：Result 与可恢复错误

> **本章目标**：基于第 013 章介绍的 `Result<T, E>`，理解可恢复错误的含义，掌握根据错误种类采取不同处理策略的方法，并能在当前层处理错误或将错误交给调用者决定。

第 013 章介绍了 `Result<T, E>` 的两个变体。本章不再重复枚举定义，而是讨论一个实际问题：操作失败时，程序应该如何响应？

可恢复错误并不意味着错误一定可以重试，而是指程序能够通过返回值表达失败，让调用者决定下一步行为，而不必立即终止整个程序。

## 1. 由调用者决定如何处理失败

以打开文件为例，`File::open` 返回 `Result<File, io::Error>`。调用者可以选择显示错误、使用备用文件，或尝试创建文件：

```rust,playable
use std::fs::File;
use std::io;

fn open_or_create(path: &str) -> Result<File, io::Error> {
    match File::open(path) {
        Ok(file) => Ok(file),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            File::create(path)
        }
        Err(error) => Err(error),
    }
}

fn main() {
    match open_or_create("notes.txt") {
        Ok(_file) => println!("文件已打开"),
        Err(error) => eprintln!("无法准备文件：{error}"),
    }
}
```

这个例子只对“文件不存在”采取创建操作；权限不足、路径无效等其他错误仍然返回给调用者。不能把所有错误都当成“文件不存在”。

## 2. 根据错误类型采取不同策略

标准库错误通常携带比错误文本更稳定的分类信息。以 `io::Error` 为例，可以通过 `kind()` 获取 `ErrorKind`：

```rust
use std::io::{self, ErrorKind};

fn describe_error(error: &io::Error) -> &'static str {
    match error.kind() {
        ErrorKind::NotFound => "目标不存在",
        ErrorKind::PermissionDenied => "没有访问权限",
        ErrorKind::AlreadyExists => "目标已经存在",
        _ => "其他 I/O 错误",
    }
}
```

错误处理策略应由业务语义决定：

- **恢复并继续**：存在明确且安全的备用路径。
- **向调用者返回**：当前函数不知道应该如何决定。
- **记录并终止当前操作**：操作无法继续，但不一定需要终止整个进程。
- **重试**：只有在错误具有暂时性、操作可安全重试且有重试边界时才考虑。

不要仅凭错误发生了就无限重试，也不要为了让程序继续运行而静默忽略错误。

## 3. 返回错误与错误边界

一个函数可以把错误交给调用者，而不在本层决定如何展示或恢复：

```rust
use std::fs;
use std::io;

fn read_config(path: &str) -> Result<String, io::Error> {
    fs::read_to_string(path)
}
```

调用者根据应用场景选择响应：

```rust
fn main() {
    match read_config("app.conf") {
        Ok(contents) => println!("读取到 {} 个字节", contents.len()),
        Err(error) => eprintln!("读取配置失败：{error}"),
    }
}
```

这种分层能让底层函数专注于执行操作和报告失败，让更了解用户需求的上层决定如何处理。

在某些场景中，调用者需要区分多个错误来源。此时可以定义自己的错误类型，并把底层错误作为其中一个变体保存。错误类型转换与使用 `?` 传播错误，将在[第 016 章：算子与错误传播](016-算子与错误传播.md)中展开。

## 4. panic 与 Result 的边界

`Result` 用于向调用者报告预期内、可以表达的失败；`panic!` 用于表示程序无法按当前逻辑继续执行的情况。两者不能简单按“严重/不严重”区分，关键在于当前层是否能够以返回值表达失败并交由调用者处理。

`unwrap()` 和 `expect()` 在遇到 `Err` 时会触发 panic。它们的行为和适用边界见[第 014 章：panic 与不可恢复错误](014-panic与不可恢复错误.md)。在需要向调用者报告失败的函数中，通常不应随意用它们替代错误返回。

## 5. 练习

1. 编写一个读取文件的函数，返回 `Result<String, io::Error>`，由调用者决定如何显示失败信息。
2. 对 `io::ErrorKind::NotFound` 和 `PermissionDenied` 采取不同响应。
3. 设计一个场景，说明为什么“重试”并不总是安全的。
4. 将错误处理放在调用层，而不是在底层读取函数中直接 panic；解释这种分层的好处。

## 小结

- `Result<T, E>` 让函数能够将失败作为返回值交给调用者。
- 可恢复错误的重点是保留决策空间，而不是保证一定可以重试。
- 应根据错误种类和业务语义选择恢复、返回、记录或重试。
- `panic!`、`unwrap()` 和 `expect()` 的行为见第 014 章。
- `?` 与错误类型转换属于下一章的主题。

## 参考

- [The Rust Programming Language：Recoverable Errors with Result](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)
- [Rust By Example：Result](https://doc.rust-lang.org/rust-by-example/error/result.html)
