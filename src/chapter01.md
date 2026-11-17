# 第一章：入门

本章将带你编写第一个完整的 Rust 程序——猜数字游戏。通过这个实战项目，你会初步接触 Rust 的基础语法、变量、输入输出、条件判断和循环。

> 建议：先通读本章概念，然后跟着代码在本地运行一遍，最后尝试完成节后练习题。

## 1.1 猜数字游戏完整代码

这是本章的最终程序：计算机随机生成一个 1 到 100 之间的整数，玩家不断猜测，程序提示“太小了”或“太大了”，直到猜中为止。

```rust,playable
use std::io;
use rand::Rng;
use std::cmp::Ordering;

fn main() {
    println!("猜数字游戏！");
    println!("请输入一个 1 到 100 之间的数字：");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {
        print!("请输入你的猜测：");
        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("无法读取输入");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("请输入一个有效的整数！");
                continue;
            }
        };

        println!("你猜测的数字是：{}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("太小了，再试一次！"),
            Ordering::Greater => println!("太大了，再试一次！"),
            Ordering::Equal => {
                println!("恭喜，你猜中了！答案是 {}", secret_number);
                break;
            }
        }
    }
}
```

### 如何运行

1. 创建新项目：`cargo new guessing_game`
2. 在 `Cargo.toml` 中添加依赖：`rand = "0.8"`
3. 将上面的代码写入 `src/main.rs`
4. 运行：`cargo run`

> `rand` 是一个第三方 Crate，用于生成随机数。我们在第十三章会详细讲解如何添加和管理依赖。

## 1.2 代码逐行解析

### `use std::io;`

导入标准库的输入输出模块，用于从终端读取用户输入。

### `use rand::Rng;`

`rand` 是第三方 Crate，`Rng` 是一个 trait（特征），提供随机数生成方法（如 `gen_range`）。

### `use std::cmp::Ordering;`

`Ordering` 是一个枚举，有三个值：`Less`、`Greater`、`Equal`，用于比较两个值的大小关系。

### `fn main()`

Rust 程序的入口函数。

### `let secret_number = rand::thread_rng().gen_range(1..=100);`

生成一个 1 到 100（包含）之间的随机整数。`let` 创建一个不可变变量，默认不可修改。

### `loop { ... }`

`loop` 是一个无限循环，只有遇到 `break` 才会退出。

### `let mut guess = String::new();`

创建一个可变的空字符串，用于存储用户输入。`mut` 表示“可变”。

### `io::stdin().read_line(&mut guess).expect(...);`

从标准输入读取一行文本，存入 `guess`。如果读取失败，`expect` 会打印错误信息并退出程序。

### `guess.trim().parse()`

- `trim()` 去除字符串两端的空白字符（包括输入后的换行符）。
- `parse()` 尝试将字符串解析为数字。返回 `Result<u32, ParseIntError>`。

### `match guess.cmp(&secret_number)`

`cmp` 比较两个值，返回 `Ordering` 枚举。`match` 对三种情况分别处理：
- `Less`：猜测小于答案
- `Greater`：猜测大于答案
- `Equal`：猜中，打印消息并 `break` 跳出循环

## 1.3 关键概念回顾

| 概念 | 说明 |
|------|------|
| `let` | 创建不可变变量（默认） |
| `let mut` | 创建可变变量 |
| `loop` | 无限循环，需手动 `break` |
| `match` | 模式匹配，处理多种情况 |
| `Result` | 表示可能成功或失败的操作 |
| `expect` | 如果 `Result` 是错误，打印消息并 panic 退出 |
| `Cargo.toml` | 项目依赖和元数据配置文件 |

## 1.4 练习题

### 练习 1：限制猜测次数

修改程序，最多允许玩家猜 5 次。如果 5 次都没猜中，打印“游戏结束，正确答案是 X”。

**提示**：引入一个计数器变量，每次循环递增，当达到 5 时 `break`。

### 练习 2：记录猜测历史

在每次猜测后，打印出玩家此前所有猜测过的数字。

**提示**：使用 `Vec<u32>` 存储历史猜测，在循环开始时创建，每次循环末尾 `push` 新猜测。

### 练习 3：自定义范围

让玩家在游戏开始时输入猜测范围的上限（例如 1 到 50，或 1 到 1000）。

**提示**：在 `loop` 之前先读取用户输入的上限，解析为 `u32`，然后传给 `gen_range`。
