# 第 16 章：if let 与 while let

&gt; **本章目标**：掌握 `if let` 和 `while let` 语法，理解它们与 `match` 的关系，能在只关心单一模式时使用更简洁的语法编写代码。

`if let` 和 `while let` 是 Rust 提供的语法糖，用于在只关心单一模式时简化 `match` 表达式。

## 16.1 if let 语法

`if let` 用于匹配单一模式，如果匹配成功则执行对应代码块，否则什么都不做：

```rust,playable
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

enum UsState {
    Alabama,
    Alaska,
}

fn main() {
    let coin = Coin::Quarter(UsState::Alabama);
    
    // 使用 match
    match coin {
        Coin::Quarter(state) => println!("来自 {:?} 的 quarter 硬币", state),
        _ => (),
    }
    
    // 使用 if let（更简洁）
    if let Coin::Quarter(state) = coin {
        println!("来自 {:?} 的 quarter 硬币", state);
    }
}
```

`if let` 等价于只关心一个分支的 `match`，省略了其他分支的处理。

## 16.2 if let 与 else

可以给 `if let` 添加 `else` 分支，在不匹配时执行：

```rust,playable
fn main() {
    let coin = Coin::Penny;
    
    if let Coin::Quarter(state) = coin {
        println!("来自 {:?} 的 quarter 硬币", state);
    } else {
        println!("不是 quarter 硬币");
    }
}
```

## 16.3 while let 语法

`while let` 用于在模式匹配成功时重复执行代码块，适用于可选值的循环处理：

```rust,playable
fn main() {
    let mut stack = Vec::new();
    stack.push(1);
    stack.push(2);
    stack.push(3);

    while let Some(top) = stack.pop() {
        println!("{}", top);
    }
}
```

`while let` 会不断从 `stack` 弹出元素，直到栈为空（`pop` 返回 `None`），然后退出循环。

## 16.4 let 链（Rust 2021+）

Rust 2021 版本引入了 `let` 链，允许在 `if let` 和 `while let` 中使用逻辑运算符组合多个条件：

```rust,playable
fn main() {
    let favorite_color: Option<&str> = None;
    let is_tuesday = false;
    let age: Result<u8, _> = "34".parse();

    if let Some(color) = favorite_color {
        println!("使用你喜欢的颜色 {} 作为背景", color);
    } else if is_tuesday {
        println!("星期二是绿色日！");
    } else if let Ok(age) = age {
        if age > 30 {
            println!("使用紫色作为背景");
        } else {
            println!("使用橙色作为背景");
        }
    } else {
        println!("使用蓝色作为背景");
    }
}
```

## 16.5 练习

### 练习 1：if let 基础

定义一个 `Option<i32>` 变量，使用 `if let` 打印其值（如果存在）。

### 练习 2：while let 遍历

使用 `while let` 遍历一个 `Vec<i32>`，从末尾弹出并打印所有元素。

### 练习 3：match vs if let

编写一个匹配 `Option<String>` 的程序，分别使用 `match` 和 `if let` 两种方式实现，对比代码简洁性。

## 小结

- `if let` 用于匹配单一模式，忽略其他情况
- `while let` 在模式匹配成功时重复执行
- `if let` 适合只关心某一特定模式的情况
- `let` 链允许组合多个 `if let` 条件

## 参考

- [The Rust Programming Language - if let 简洁控制流](https://doc.rust-lang.org/book/ch06-03-if-let.html)
- [Rust By Example - if let](https://doc.rust-lang.org/rust-by-example/flow_control/if_let.html)
