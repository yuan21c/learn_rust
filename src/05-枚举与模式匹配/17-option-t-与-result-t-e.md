# 第 17 章：Option&lt;T&gt; 与 Result&lt;T, E&gt;

&gt; **本章目标**：掌握 Option&lt;T&gt; 和 Result&lt;T, E&gt; 枚举的定义与用法，理解可选值与可恢复错误的处理方式，掌握 map、and_then、unwrap_or 等常用方法，能安全地处理可选值和错误。

Rust 没有空值（null），而是使用 `Option<T>` 和 `Result<T, E>` 枚举来表示可选值和可恢复错误。

## 17.1 Option&lt;T&gt;：可选值

`Option<T>` 表示一个值可能存在也可能不存在：

```rust
enum Option<T> {
    Some(T),
    None,
}
```

使用示例：

```rust,playable
fn main() {
    let some_number = Some(5);
    let some_string = Some("a string");
    let absent_number: Option<i32> = None;
    
    match some_number {
        Some(i) => println!("有值：{}", i),
        None => println!("没有值"),
    }
}
```

### 常用方法

| 方法 | 说明 |
|------|------|
| `unwrap()` | 返回 `Some` 内部的值，`None` 时 panic |
| `expect(msg)` | 与 `unwrap` 类似，但 panic 消息可自定义 |
| `unwrap_or(default)` | 返回内部值，`None` 时返回默认值 |
| `map(f)` | 如果是 `Some`，对内部值应用函数 `f` |
| `and_then(f)` | 链式调用返回 `Option` 的函数 |

```rust,playable
fn main() {
    let x = Some(5);
    let y = None;
    
    println!("{}", x.unwrap_or(0));    // 5
    println!("{}", y.unwrap_or(0));    // 0
    
    let doubled = x.map(|v| v * 2);    // Some(10)
    let doubled_none = y.map(|v| v * 2); // None
}
```

## 17.2 Result&lt;T, E&gt;：可恢复错误

`Result<T, E>` 表示操作可能成功也可能失败：

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

使用示例：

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

### 常用方法

| 方法 | 说明 |
|------|------|
| `unwrap()` | 返回 `Ok` 内部值，`Err` 时 panic |
| `expect(msg)` | 与 `unwrap` 类似，自定义 panic 消息 |
| `unwrap_or(default)` | 返回 `Ok` 内部值，`Err` 时返回默认值 |
| `map_err(f)` | 对错误值应用函数 `f` |

## 17.3 将 Result 转换为 Option

可以使用 `ok()` 将 `Result` 转换为 `Option`，丢弃错误信息：

```rust,playable
use std::fs::File;

fn main() {
    let f = File::open("hello.txt").ok(); // 成功则 Some(file)，失败则 None
}
```

相反，可以使用 `ok_or()` 将 `Option` 转换为 `Result`：

```rust,playable
fn main() {
    let x: Option<i32> = None;
    let y = x.ok_or("没有值"); // Err("没有值")
}
```

## 17.4 练习

### 练习 1：Option 基础

定义一个函数 `first_char(s: &str) -> Option<char>`，返回字符串的第一个字符，空字符串返回 `None`。

### 练习 2：Result 处理文件

编写一个函数 `read_username(path: &str) -> Result<String, std::io::Error>`，读取文件内容并返回。

### 练习 3：unwrap_or 使用

编写一个程序，使用 `Option::unwrap_or` 为可能缺失的配置项提供默认值。

## 小结

- `Option<T>` 表示可选值，有 `Some(T)` 和 `None` 两个变体
- `Result<T, E>` 表示可恢复错误，有 `Ok(T)` 和 `Err(E)` 两个变体
- 使用 `match` 或 `if let` 处理 `Option` 和 `Result`
- `unwrap()` 在值不存在时会 panic，生产代码中应谨慎使用
- `unwrap_or()` 提供默认值，避免 panic

## 参考

- [The Rust Programming Language - Option&lt;T&gt; 与 Result&lt;T, E&gt;](https://doc.rust-lang.org/book/ch06-01-enums.html)
- [Rust By Example - Option](https://doc.rust-lang.org/rust-by-example/custom_types/enum_option.html)
- [Rust By Example - Result](https://doc.rust-lang.org/rust-by-example/error/result.html)
