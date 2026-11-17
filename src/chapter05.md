# 第五章：枚举与模式匹配

枚举（enum）允许你定义一种类型，它的值可以是几种可能中的一种。模式匹配（pattern matching）则让你能够根据枚举的不同变体执行不同的代码。这两个特性结合使用，是 Rust 表达式最强大的工具之一。

## 5.1 枚举定义

### 基本枚举

```rust,playable
enum IpAddrKind {
    V4,
    V6,
}
```

枚举的每个值称为**变体（variant）**。你可以创建枚举的实例：

```rust,playable
let four = IpAddrKind::V4;
let six = IpAddrKind::V6;
```

### 带数据的枚举

枚举的变体可以关联数据。这比 C 语言的枚举强大得多：

```rust,playable
enum IpAddr {
    V4(String),
    V6(String),
}

let home = IpAddr::V4(String::from("127.0.0.1"));
let loopback = IpAddr::V6(String::from("::1"));
```

变体还可以关联不同类型和数量的数据：

```rust,playable
enum IpAddr3 {
    V4(u8, u8, u8, u8),
    V6(String),
}

let home = IpAddr3::V4(127, 0, 0, 1);
```

### 枚举与结构体的对比

你可以用结构体实现类似功能，但枚举更简洁：

```rust,playable
struct IpAddr {
    kind: IpAddrKind,
    address: String,
}
```

使用枚举时，数据和类型绑定在一起，不需要单独的 `kind` 字段来标识。

### 带方法的枚举

枚举也可以定义方法：

```rust,playable
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message {
    fn call(&self) {
        println!("消息被调用");
    }
}

let m = Message::Write(String::from("hello"));
m.call();
```

## 5.2 match 控制流

`match` 是 Rust 的控制流运算符，它将一个值与一系列模式进行比对，并根据匹配的模式执行对应代码。`match` 必须**穷举所有可能**，否则编译器会报错。

### 基本用法

```rust,playable
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
}

fn value_in_cents(coin: Coin) -> u32 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("州硬币来自：{:?}", state);
            25
        }
    }
}
```

### 绑定变量

`Coin::Quarter(state)` 表示将 `Quarter` 变体关联的 `UsState` 值绑定到 `state` 变量，在右侧代码块中可以使用。

### `match` 必须穷举

如果你只想处理一种情况，而忽略其他情况，可以使用 `_` 作为“捕获其余情况”的占位符：

```rust,playable
let some_u8_value = 0u8;
match some_u8_value {
    1 => println!("一"),
    3 => println!("三"),
    5 => println!("五"),
    7 => println!("七"),
    _ => (), // 其他情况什么都不做
}
```

`_` 匹配任何值，`()` 是单元类型，表示什么都不做。

## 5.3 if let 与 while let

当你只关心一种模式，不想写完整的 `match` 时，可以使用 `if let`：

```rust,playable
let config_max = Some(3u8);
if let Some(max) = config_max {
    println!("最大值是：{}", max);
}
```

这等价于：

```rust
match config_max {
    Some(max) => println!("最大值是：{}", max),
    _ => (),
}
```

`if let` 更简洁，适合只关心一种情况的场景。

`while let` 则用于在模式匹配成功时持续循环：

```rust,playable
let mut stack = Vec::new();
stack.push(1);
stack.push(2);
stack.push(3);

while let Some(top) = stack.pop() {
    println!("{}", top);
}
```

## 5.4 Option<T> 与 Result<T, E>

### Option<T>

`Option<T>` 是标准库定义的枚举，表示一个值可能存在也可能不存在：

```rust,playable
enum Option<T> {
    Some(T),
    None,
}
```

它有两个变体：
- `Some(T)`：包含一个类型为 `T` 的值
- `None`：不包含值

使用 `Option` 时，你**必须处理 `None` 的情况**，编译器会强制你这么做。这消除了其他语言中常见的“空指针异常”问题。

```rust,playable
let some_number = Some(5);
let some_string = Some("a string");
let absent_number: Option<i32> = None;
```

### Result<T, E>

`Result<T, E>` 用于可恢复的错误处理：

```rust,playable
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

- `Ok(T)`：操作成功，包含返回值 `T`
- `Err(E)`：操作失败，包含错误信息 `E`

```rust,playable
let s = String::from("hello");
let result: Result<&str, &str> = Ok(&s[..]);
match result {
    Ok(value) => println!("OK: {}", value),
    Err(e) => println!("Err: {}", e),
}
```

### 为什么不能直接使用 Option 值

`Option<i32>` 和 `i32` 是不同的类型，不能直接进行数学运算：

```rust,playable
let x: i32 = 5;
let y: Option<i32> = Some(5);
// let sum = x + y; // 编译错误：i32 和 Option<i32> 不能相加
```

你必须先显式地将 `Option` 转换为内部值，例如使用 `unwrap_or`：

```rust,playable
let sum = x + y.unwrap_or(0);
```

## 5.5 练习题

### 练习 1：IP 地址枚举

定义一个枚举 `IpAddrKind`，包含 `V4` 和 `V6` 两个变体。然后编写一个函数 `route(ip_kind: IpAddrKind)`，根据不同的 IP 类型打印不同的路由信息：
- `V4`：打印 "路由到 IPv4 网络"
- `V6`：打印 "路由到 IPv6 网络"

### 练习 2：硬币价值

定义一个枚举 `Coin`，包含 `Penny`、`Nickel`、`Dime`、`Quarter` 四个变体，其中 `Quarter` 关联一个 `UsState` 枚举（包含 `Alabama` 和 `Alaska` 两个州）。编写 `value_in_cents(coin: Coin) -> u32` 函数，返回硬币的面值（分）。

### 练习 3：安全获取第一个元素

编写一个函数 `first_element(list: &[i32]) -> Option<i32>`，返回切片的第一个元素。如果切片为空，返回 `None`。

在 `main` 函数中测试：
1. 非空切片，应该返回 `Some(第一个元素)`
2. 空切片，应该返回 `None`

使用 `match` 或 `if let` 处理返回值。
