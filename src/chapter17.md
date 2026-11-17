# 第十八章：宏编程与元编程

宏是 Rust 元编程的核心工具，允许你在编译时生成代码。Rust 有两种宏：**声明式宏（Declarative Macros）**和**过程宏（Procedural Macros）**。

本章主要讲解声明式宏进阶和过程宏基础。过程宏的进阶内容（属性宏、函数式宏、调试、组织发布）将在第十九章讲解。

## 18.1 声明式宏进阶

声明式宏使用 `macro_rules!` 定义，通过模式匹配来生成代码。它在调用点展开，可以访问调用者的作用域。

### 基础语法回顾

```rust,playable
macro_rules! say_hello {
    () => {
        println!("Hello!");
    };
    ($name:expr) => {
        println!("Hello, {}!", $name);
    };
    ($name:expr, $times:literal) => {
        for _ in 0..$times {
            println!("Hello, {}!", $name);
        }
    };
}
```

宏的每一条规则由**匹配器**（左侧）和**转换器**（右侧，使用 `=>` 分隔）组成。

### 宏的匹配符（Fragment Specifiers）

匹配符指定宏接受的参数类型：

| 匹配符 | 说明 |
|--------|------|
| `item` | 项（函数、结构体、模块等） |
| `block` | 块表达式 `{ ... }` |
| `stmt` | 语句 |
| `pat` | 模式 |
| `expr` | 表达式 |
| `ty` | 类型 |
| `ident` | 标识符（函数名、变量名等） |
| `path` | 路径（如 `foo::bar`） |
| `stmt` | 语句 |
| `tt` | 树标记（单个 token） |
| `literal` | 字面量 |

### 重复匹配：`$(...)*`、`$(...)+`、`$(...)?`

使用重复操作符可以匹配任意数量的参数：

```rust,playable
macro_rules! vec_any {
    ( $( $x:expr ),* ) => {
        {
            let mut temp_vec = Vec::new();
            $(
                temp_vec.push($x);
            )*
            temp_vec
        }
    };
}

fn main() {
    let v = vec_any![1, 2, 3, 4, 5];
    println!("vec: {:?}", v);
}
```

- `$( ... )*`：匹配零次或多次
- `$( ... )+`：匹配一次或多次
- `$( ... )?`：匹配零次或一次

### `stringify!` 宏

`stringify!` 将代码转换为字符串，不求值：

```rust,playable
macro_rules! create_function {
    ($func_name:ident) => {
        fn $func_name() {
            println!("函数 {} 被调用", stringify!($func_name));
        }
    };
}

create_function!(foo);
create_function!(bar);
```

### 宏的作用域

宏默认只在定义它的模块可见。要在其他模块使用，需要使用 `#[macro_export]` 属性：

```rust
#[macro_export]
macro_rules! my_macro {
    () => { ... };
}
```

## 18.2 过程宏简介与 proc-macro crate

过程宏比声明式宏更强大，它是一个函数，接收 `TokenStream` 作为输入，产生 `TokenStream` 作为输出。过程宏有三种类型：

1. **自定义 derive 宏**：`#[derive(MyMacro)]`
2. **类属性宏（Attribute-like macro）**：`#[my_attribute]`
3. **类函数宏（Function-like macro）**：`my_macro!()`

### 过程宏的 crate 组织

过程宏必须放在自己的 crate 中，并且该 crate 必须在 `Cargo.toml` 中声明：

```toml
[lib]
proc-macro = true

[dependencies]
proc-macro2 = "1.0"
quote = "1.0"
syn = "2.0"
```

### TokenStream 基础

`TokenStream` 是一系列编译器 token 的抽象表示。过程宏接收源代码的 token 流，解析后生成新的 token 流，替换原始代码。

### 自定义 derive 宏：Hello World

这是最常见的过程宏类型，用于为结构体或枚举自动实现 trait：

```rust
// 在 my_macro crate 中
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(MyMacro)]
pub fn my_macro_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;

    let expanded = quote! {
        impl MyTrait for #name {
            fn my_method(&self) {
                println!("Hello from {}!", stringify!(#name));
            }
        }
    };

    expanded.into()
}
```

使用方：

```rust
use my_macro::MyMacro;

#[derive(MyMacro)]
struct MyStruct;

fn main() {
    let s = MyStruct;
    s.my_method();
}
```

## 18.3 过程宏的输入输出与返回值

过程宏函数的签名固定为：

```rust
fn my_macro(input: TokenStream) -> TokenStream
```

- 输入：宏调用处的 token 流（不包括宏名称和 `!`）
- 输出：替换宏调用的新 token 流

派生宏的输入是 `DeriveInput` 结构体（通过 `syn` 解析），包含结构体名、字段、泛型参数等信息。

## 18.4 练习题

### 练习 1：编写日志宏

编写一个声明式宏 `log_info!`，接受格式字符串和可选参数，打印带时间戳的日志信息：

```rust
log_info!("程序启动");
log_info!("用户 {} 登录", username);
```

### 练习 2：编写生成 getter 的宏

编写一个声明式宏 `generate_getters!`，为结构体自动生成字段的 getter 方法：

```rust
struct User {
    name: String,
    age: u32,
}

generate_getters!(User);

fn main() {
    let user = User { name: String::from("Alice"), age: 30 };
    println!("{}", user.get_name());
    println!("{}", user.get_age());
}
```

### 练习 3：理解宏展开

使用 `cargo expand`（需要先安装 `cargo install cargo-expand`）查看宏展开后的代码，理解 `macro_rules!` 如何生成实际代码。

### 练习 4：过程宏原理说明

（无需编写代码）请用自己的话解释：声明式宏和过程宏在执行时机、输入输出、能力范围上的主要区别是什么？
