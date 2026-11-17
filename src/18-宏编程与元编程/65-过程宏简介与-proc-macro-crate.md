# 第 65 章：过程宏简介与 proc-macro crate

&gt; **本章目标**：理解过程宏的概念与分类，掌握三种过程宏（函数式宏、属性宏、派生宏）的定义方式，了解 `proc-macro` crate 与 `quote`、`syn` 生态，能编写简单的过程宏并理解宏在编译期的代码转换机制。

过程宏（procedural macro）比声明式宏更强大，它是一个在编译期执行的 Rust 函数，接收 `TokenStream` 作为输入，输出转换后的 `TokenStream`。过程宏必须定义在专门的 `proc-macro` crate 中。

## 65.1 过程宏的三种类型

| 类型 | 语法 | 用途 |
|------|------|------|
| 函数式宏（函数-like macro） | `macro_name!(input)` | 像函数一样调用，生成代码 |
| 属性宏（Attribute-like macro） | `#[attr_name]` | 附加在项上，修改项的行为 |
| 派生宏（Derive macro） | `#[derive(TraitName)]` | 自动为类型实现 trait |

## 65.2 proc-macro crate 结构

过程宏必须放在独立的 crate 中，且该 crate 在 `Cargo.toml` 中声明 `proc-macro = true`：

```
my_proc_macro/
├── Cargo.toml
└── src/
    └── lib.rs
```

`Cargo.toml`：

```toml
[package]
name = "my_proc_macro"
version = "0.1.0"
edition = "2021"

[lib]
proc-macro = true

[dependencies]
syn = "2.0"
quote = "1.0"
```

### 示例：函数式过程宏

```rust
// my_proc_macro/src/lib.rs
use proc_macro::TokenStream;
use quote::quote;

#[proc_macro]
pub fn make_answer(input: TokenStream) -> TokenStream {
    let _ = input; // 忽略输入
    let expanded = quote! {
        fn answer() -> i32 {
            42
        }
    };
    expanded.into()
}
```

### 在其他 crate 中使用

```toml
# Cargo.toml
[dependencies]
my_proc_macro = { path = "../my_proc_macro" }
```

```rust
use my_proc_macro::make_answer;

make_answer!();

fn main() {
    println!("{}", answer()); // 42
}
```

## 65.3 派生宏示例

派生宏用于自动实现 trait。下面是一个简化版的 `#[derive(HelloMacro)]`：

```rust
// my_proc_macro/src/lib.rs
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(HelloMacro)]
pub fn hello_macro_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    
    let expanded = quote! {
        impl HelloMacro for #name {
            fn hello_macro() {
                println!("你好，来自 {} 的宏！", stringify!(#name));
            }
        }
    };
    
    TokenStream::from(expanded)
}
```

### 使用派生宏

```rust
use my_proc_macro::HelloMacro;

#[derive(HelloMacro)]
struct Pancakes;

fn main() {
    Pancakes::hello_macro();
}
```

## 65.4 属性宏示例

属性宏可以修改被标记的项，例如添加日志、修改函数行为：

```rust
#[proc_macro_attribute]
pub fn log_calls(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as syn::ItemFn);
    // ... 修改函数，添加日志打印
    // 省略具体实现，需使用 syn 解析函数结构
    input.into()
}
```

## 65.5 syn 与 quote 生态

过程宏开发通常依赖两个核心 crate：

| crate | 作用 |
|-------|------|
| `syn` | 解析 Rust 代码为语法树（`TokenStream` → AST） |
| `quote` | 将语法树或 Rust 代码片段转回 `TokenStream` |

`syn` 提供 `parse_macro_input!` 宏将 `TokenStream` 解析为具体的 AST 类型（如 `DeriveInput`、`ItemFn`）；`quote!` 宏则用于生成输出代码，支持 `#var` 插值语法。

## 65.6 过程宏的局限

1. **必须在独立 crate 中**：过程宏 crate 必须声明 `proc-macro = true`，不能包含普通代码
2. **编译期执行**：过程宏在编译期运行，错误处理需要返回 `TokenStream` 或调用 `panic!`（会显示为编译错误）
3. **调试困难**：过程宏的错误信息有时不够直观，需要仔细处理 `syn` 解析错误

## 65.7 练习

### 练习 1：函数式过程宏

编写一个 `#[proc_macro]` 函数式宏 `say_hello`，输出一个打印 "Hello from proc macro!" 的函数。

### 练习 2：派生宏实现 Display

编写一个 `#[proc_macro_derive(MyDisplay)]`，为结构体自动实现一个 `my_display()` 方法，打印结构体名称。

### 练习 3：属性宏

编写一个 `#[proc_macro_attribute]` 属性宏 `log_execution`，在被标记函数的入口和退出处打印日志。

### 练习 4：syn 解析练习

使用 `syn` 解析一个 `ItemFn`，打印函数名和参数列表。

## 小结

- 过程宏是编译期执行的 Rust 函数，接收并输出 `TokenStream`
- 三种过程宏：函数式宏、`#[proc_macro_derive]`、属性宏
- 过程宏必须在 `proc-macro = true` 的独立 crate 中定义
- `syn` 用于解析代码，`quote` 用于生成代码
- 派生宏常用于自动实现 trait，属性宏可修改项行为

## 参考

- [The Rust Programming Language - 过程宏](https://doc.rust-lang.org/book/ch19-06-macros.html)
- [Rust By Example - 过程宏](https://doc.rust-lang.org/rust-by-example/macros.html)
- [syn crate 文档](https://docs.rs/syn)
- [quote crate 文档](https://docs.rs/quote)
- [The Little Book of Rust Macros - 过程宏](https://danielkeep.github.io/tlborm/book/proc-macros.html)
