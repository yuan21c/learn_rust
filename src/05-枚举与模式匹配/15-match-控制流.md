# 第 15 章：match 控制流

&gt; **本章目标**：掌握 match 表达式的语法与用法，理解模式匹配的穷举性要求，掌握绑定变量与通配符模式，能使用 match 处理枚举和 Option 等类型。

`match` 表达式是 Rust 中最强大的控制流运算符之一，它允许你将一个值与一系列模式进行比较，并根据匹配的模式执行对应的代码。

## 15.1 match 基础语法

`match` 表达式由一个表达式和若干分支组成，每个分支由模式和表达式构成：

```rust,playable
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}

fn main() {
    println!("{}", value_in_cents(Coin::Quarter)); // 输出：25
}
```

`match` 会按顺序检查每个分支，找到第一个匹配的模式并执行对应的表达式。

## 15.2 绑定变量

模式可以绑定变量，以便在表达式中使用匹配的值：

```rust,playable
enum UsState {
    Alabama,
    Alaska,
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("来自 {:?} 的 quarter 硬币", state);
            25
        }
    }
}
```

在 `Coin::Quarter(state)` 分支中，`state` 绑定到了枚举变体携带的数据。

## 15.3 匹配 Option&lt;T&gt;

`match` 常用于处理 `Option<T>` 类型，确保显式处理 `None` 情况：

```rust,playable
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

fn main() {
    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);
}
```

Rust 强制要求穷举性：必须覆盖所有可能的情况，否则编译会报错。

## 15.4 通配符模式与 _ 占位符

如果只关心某一种情况，可以使用 `_` 匹配其余情况：

```rust,playable
fn main() {
    let some_option_value: Option<i32> = Some(3);

    if let Some(3) = some_option_value {
        println!("匹配到 3");
    } else {
        println!("没有匹配到 3");
    }
}
```

`_` 匹配任何值且不绑定变量，常用于忽略不需要的值。

## 15.5 练习

### 练习 1：匹配枚举

定义一个 `WebEvent` 枚举，包含 `PageLoad`、`PageUnload`、`KeyPress(char)`、`Click { x: i32, y: i32 }` 五个变体。编写一个函数使用 `match` 打印每个变体的信息。

### 练习 2：匹配 Option

编写一个函数 `describe_option(s: Option<&str>)`，如果是 `Some` 则打印内容，如果是 `None` 则打印"无内容"。

### 练习 3：if let 简化

改写一个使用 `match` 匹配 `Option` 的程序，使用 `if let` 使代码更简洁。

## 小结

- `match` 表达式用于模式匹配，必须覆盖所有可能情况
- 模式可以绑定变量，用于访问枚举变体携带的数据
- `_` 通配符匹配任何值且不绑定变量
- `if let` 是 `match` 的简写，适用于只关心一个分支的情况

## 参考

- [The Rust Programming Language - match 控制流运算符](https://doc.rust-lang.org/book/ch06-02-match.html)
- [Rust By Example - match](https://doc.rust-lang.org/rust-by-example/flow_control/match.html)
