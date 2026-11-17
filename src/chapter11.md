# 第十一章：构建命令行程序（I/O 项目）

本章将通过一个完整的命令行程序——“迷你 grep”工具，来讲解如何接受命令行参数、读取文件、处理错误，并对程序进行重构以提升模块化。这个项目是 Rust 官方教程中的经典入门项目。

## 11.1 接受命令行参数

Rust 标准库提供了 `std::env::args` 来获取命令行参数。`args()` 返回一个迭代器，第一个元素是程序本身的路径，后续元素是用户传入的参数。

### 基础示例

```rust,playable
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("用法：{} <查询字符串> <文件路径>", args[0]);
        process::exit(1);
    }

    let query = &args[1];
    let file_path = &args[2];

    println!("查询字符串：{}", query);
    println!("文件路径：{}", file_path);
}
```

### 关键点

- `env::args()` 返回迭代器，`collect()` 将其收集为 `Vec<String>`
- `args[0]` 总是程序可执行文件的路径
- `eprintln!` 将错误信息输出到标准错误（stderr），而不是标准输出（stdout）
- `process::exit(1)` 以非零退出码终止程序，表示发生错误

## 11.2 读取文件

使用 `std::fs::read_to_string` 可以一次性读取整个文件内容为 `String`。

### 读取文件并按行查找

```rust,playable
use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("用法：{} <查询字符串> <文件路径>", args[0]);
        process::exit(1);
    }

    let query = &args[1];
    let file_path = &args[2];

    let contents = fs::read_to_string(file_path).unwrap_or_else(|err| {
        eprintln!("读取文件 {} 失败：{}", file_path, err);
        process::exit(1);
    });

    println!("文件内容：");
    for line in contents.lines() {
        if line.contains(query) {
            println!("{}", line);
        }
    }
}
```

### 关键点

- `fs::read_to_string(file_path)` 返回 `Result<String, io::Error>`
- 使用 `unwrap_or_else` 处理错误：如果读取失败，打印错误信息并退出
- `contents.lines()` 返回文件的每一行（不包含换行符）
- `line.contains(query)` 检查行是否包含查询字符串

## 11.3 重构以提升模块化与错误处理

随着程序变大，将所有代码都放在 `main` 函数中会难以维护。我们需要进行重构：

1. 将程序配置（查询字符串、文件路径）封装成结构体
2. 将业务逻辑提取为独立函数
3. 使用 `Result` 统一处理错误，避免多处 `process::exit`
4. 将 `main` 函数变为薄薄的一层，只负责调用核心逻辑并处理顶层错误

### 重构后的版本

```rust,playable
use std::env;
use std::fs;
use std::process;

struct Config {
    query: String,
    file_path: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("参数不足：需要提供查询字符串和文件路径");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        Ok(Config { query, file_path })
    }
}

fn run(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    for line in contents.lines() {
        if line.contains(&config.query) {
            println!("{}", line);
        }
    }

    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("解析参数失败：{}", err);
        process::exit(1);
    });

    if let Err(e) = run(config) {
        eprintln!("程序运行出错：{}", e);
        process::exit(1);
    }
}
```

### 重构说明

1. **`Config` 结构体**：将查询字符串和文件路径封装在一起，`build` 方法负责从参数数组中解析配置，返回 `Result` 而非直接 panic
2. **`run` 函数**：包含核心业务逻辑，返回 `Result<(), Box<dyn std::error::Error>>`，使用 `?` 算子传播文件读取错误
3. **`main` 函数**：变得非常薄，只负责解析参数、调用 `run`、处理顶层错误

### 错误类型 `Box<dyn std::error::Error>`

`Box<dyn std::error::Error>` 是一个 trait 对象，表示“可以是任何实现了 `std::error::Error` trait 的错误类型”。这让 `run` 函数可以返回不同类型的错误（如 `io::Error`），而不需要明确列出每一种。

## 11.4 练习题

### 练习 1：支持不区分大小写搜索

添加一个可选参数，支持不区分大小写的搜索。例如：
- `minigrep hello file.txt`：区分大小查找 "hello"
- `minigrep -i hello file.txt`：不区分大小写查找 "hello"，会匹配 "Hello"、"HELLO" 等

**提示**：在 `Config` 中增加一个 `case_sensitive: bool` 字段，根据是否传入 `-i` 参数设置。在比较时，可以将行和查询字符串都转换为小写再比较。

### 练习 2：将匹配行写入输出文件

除了在控制台打印匹配行，还支持将结果写入指定的输出文件。增加第三个参数作为输出文件路径，将匹配的行写入该文件。

**提示**：使用 `std::fs::write` 或 `std::fs::File` 与 `std::io::Write` trait 来写入文件。

### 练习 3：更好的错误信息

当文件不存在时，除了打印错误信息，还可以检查文件路径是否为空、是否包含非法字符等，给出更具体的错误提示。

**提示**：在 `Config::build` 中增加对文件路径的验证逻辑。
