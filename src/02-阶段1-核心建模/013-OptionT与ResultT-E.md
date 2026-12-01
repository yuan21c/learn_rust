# 第 013 章：Option 与 Result 基础模型

> **本章目标**：理解 `Option<T>` 如何表示可能缺失的值，理解 `Result<T, E>` 如何表示成功或失败，能通过模式匹配处理两种枚举，并认识常用的组合方法。

Rust 不使用空指针值表示普通意义上的“没有值”。当一个值可能不存在时，通常使用 `Option<T>`；当一次操作可能成功也可能失败时，通常使用 `Result<T, E>`。

本章建立这两个类型的基础模型。不可恢复错误见[第 014 章](014-panic与不可恢复错误.md)，可恢复错误的处理策略见[第 015 章](015-Result与可恢复错误.md)，`?` 和错误转换见[第 016 章](016-算子与错误传播.md)。

## 1. Option：可能存在的值

`Option<T>` 是标准库定义的枚举，核心结构如下：

```rust
enum Option<T> {
    Some(T),
    None,
}
```

- `Some(value)`：存在一个类型为 `T` 的值。
- `None`：没有值。

例如，字符串可能为空，因此读取第一个字符时，结果可能存在也可能不存在：

```rust,playable
fn first_char(text: &str) -> Option<char> {
    text.chars().next()
}

fn main() {
    match first_char("Rust") {
        Some(ch) => println!("第一个字符：{ch}"),
        None => println!("字符串为空"),
    }
}
```

`match` 必须覆盖枚举的所有变体，因此调用者需要明确处理“有值”和“无值”两种情况。

## 2. Result：成功或失败

`Result<T, E>` 也是标准库定义的枚举：

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

- `Ok(value)`：操作成功，包含结果值。
- `Err(error)`：操作失败，包含错误值。

例如，将字符串解析为整数时，输入可能不符合整数格式：

```rust,playable
fn main() {
    let parsed: Result<i32, _> = "42".parse();

    match parsed {
        Ok(number) => println!("解析结果：{number}"),
        Err(error) => println!("解析失败：{error}"),
    }
}
```

`E` 是错误值的类型。不同操作可以使用不同错误类型，例如整数解析错误和文件 I/O 错误。这里的错误不是必须为字符串；它可以携带结构化信息，供调用者判断和处理。

## 3. 用 match 处理枚举结果

`Option` 和 `Result` 都可以使用 `match` 处理：

```rust,playable
fn divide(numerator: i32, denominator: i32) -> Option<i32> {
    if denominator == 0 {
        None
    } else {
        Some(numerator / denominator)
    }
}

fn main() {
    match divide(10, 2) {
        Some(value) => println!("结果：{value}"),
        None => println!("除数不能为 0"),
    }
}
```

`Option` 表示值是否存在；`Result` 表示操作成功还是失败。它们都使用枚举变体表达分支，但语义不同，选择时应根据实际问题决定。

## 4. 常用组合方法

当不需要立即拆开枚举时，可以使用方法对内部值进行转换。

### 4.1 Option::map

`map` 只在 `Some` 时执行转换；遇到 `None` 时仍然得到 `None`：

```rust,playable
let length = Some("Rust").map(|text| text.len());
assert_eq!(length, Some(4));

let absent: Option<&str> = None;
let absent_length = absent.map(|text| text.len());
assert_eq!(absent_length, None);
```

### 4.2 Option::and_then

当转换函数本身也返回 `Option` 时，可以使用 `and_then`：

```rust,playable
fn first_char(text: &str) -> Option<char> {
    text.chars().next()
}

let result = Some("Rust").and_then(first_char);
assert_eq!(result, Some('R'));
```

### 4.3 提供默认值

`unwrap_or(default)` 在值存在时返回内部值，在值缺失时返回默认值：

```rust,playable
let configured_port = Some(8080);
let default_port = None;

assert_eq!(configured_port.unwrap_or(3000), 8080);
assert_eq!(default_port.unwrap_or(3000), 3000);
```

对于 `Result`，也存在类似的默认值方法，但是否应该忽略错误需要根据业务语义决定。错误处理策略会在第 015 章进一步讨论。

## 5. Option 与 Result 的转换

当“没有值”需要被解释为一个具体错误时，可以使用 `ok_or` 将 `Option` 转为 `Result`：

```rust,playable
let username: Option<&str> = None;
let result = username.ok_or("缺少用户名");

assert_eq!(result, Err("缺少用户名"));
```

反方向可以使用 `Result::ok`，但它会丢弃错误信息：

```rust,playable
let parsed: Result<i32, _> = "42".parse();
let optional_number = parsed.ok();

assert_eq!(optional_number, Some(42));
```

只有在确实不需要错误原因时，才应丢弃错误信息。

## 6. 练习

1. 编写 `first_char(text: &str) -> Option<char>`，并分别测试空字符串和非空字符串。
2. 使用 `str::parse` 将字符串解析为整数，并用 `match` 区分成功和失败。
3. 编写一个返回 `Option<i32>` 的安全除法函数，除数为 0 时返回 `None`。
4. 将一个可能缺失的配置值转换为 `Result`，并提供有意义的错误值。

## 小结

- `Option<T>` 用 `Some(T)` 和 `None` 表示值是否存在。
- `Result<T, E>` 用 `Ok(T)` 和 `Err(E)` 表示操作成功或失败。
- `match` 可以显式处理所有变体。
- `map`、`and_then` 和 `unwrap_or` 能组合或提取 `Option` 中的值。
- 本章建立类型基础；错误恢复策略和错误传播分别见第 015、016 章。

## 参考

- [The Rust Programming Language：Enums](https://doc.rust-lang.org/book/ch06-00-enums.html)
- [Rust By Example：Option](https://doc.rust-lang.org/rust-by-example/custom_types/enum_option.html)
- [Rust By Example：Result](https://doc.rust-lang.org/rust-by-example/error/result.html)
