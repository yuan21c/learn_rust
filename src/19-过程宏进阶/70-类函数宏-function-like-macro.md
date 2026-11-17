# 第 70 章 章：类函数宏（Function-like macro）

&gt; **本章目标**：理解类函数过程宏的概念与用法，掌握 `#[proc_macro]` 的定义方式，理解类函数宏接收单个 `TokenStream` 参数并返回 `TokenStream` 的机制，能编写类函数过程宏生成任意代码。

类函数过程宏（Function-like procedural macro）使用 `#[proc_macro]` 标记，语法形式为 `macro_name!(...)`，可以在表达式、语句、项等位置调用。它接收一个 `TokenStream` 参数（宏调用括号内的内容），返回转换后的 `TokenStream`。

## 70.1 类函数过程宏的基本结构

```rust,playable
use proc_macro::TokenStream;
use quote::quote;

#[proc_macro]
pub fn sql(input: TokenStream) -> TokenStream {
    // input 是宏调用括号内的内容，例如 "SELECT * FROM users"
    let input_str = input.to_string();
    
    let expanded = quote! {
        {
            let query = #input_str;
            println!("执行 SQL：{}", query);
            query
        }
    };
    
    TokenStream::from(expanded)
}
```

### 使用

```rust
use my_proc_macro::sql;

fn main() {
    let query = sql!("SELECT * FROM users WHERE id = 1");
    println!("{}", query);
}
```

## 70.2 类函数宏的参数

类函数过程宏接收一个 `TokenStream` 参数，即宏调用括号内的所有 token：

```rust
#[proc_macro]
pub fn my_macro(input: TokenStream) -> TokenStream {
    // input 包含 ! 后面括号内的所有内容
    // 例如 my_macro!(a + b) 中 input 为 `a + b`
}
```

## 70.3 完整示例：生成结构体构造函数

编写一个 `#[proc_macro]` 宏 `new_struct!`，根据传入的字段列表生成一个带构造函数的结构体：

```rust,playable
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemStruct, Field, Fields};

#[proc_macro]
pub fn new_struct(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as ItemStruct);
    let name = &input.ident;
    
    // 收集字段名和类型
    let fields = match &input.fields {
        Fields::Named(fields) => &fields.named,
        _ => panic!("new_struct 仅支持命名字段结构体"),
    };
    
    let field_names: Vec<_> = fields.iter().map(|f| f.ident.as_ref().unwrap()).collect();
    let field_types: Vec<_> = fields.iter().map(|f| &f.ty).collect();
    
    // 生成构造函数
    let constructor_params = field_names.iter().zip(field_types.iter()).map(|(name, ty)| {
        quote! { #name: #ty }
    });
    
    let constructor_body = field_names.iter().map(|name| {
        quote! { #name }
    });
    
    let expanded = quote! {
        #input
        
        impl #name {
            pub fn new(#(#constructor_params),*) -> Self {
                Self {
                    #(#constructor_body),*
                }
            }
        }
    };
    
    TokenStream::from(expanded)
}
```

### 使用

```rust
use my_proc_macro::new_struct;

new_struct! {
    struct User {
        name: String,
        age: u32,
        email: String,
    }
}

fn main() {
    let user = User::new(
        String::from("Alice"),
        30,
        String::from("alice@example.com"),
    );
    println!("{} {}", user.name, user.age);
}
```

## 70.3 类函数宏 vs 声明式宏

| 特性 | 声明式宏 (`macro_rules!`) | 类函数过程宏 (`#[proc_macro]`) |
|------|-------------------------|-------------------------------|
| 定义位置 | 任意 crate | `proc-macro` crate |
| 输入 | 模式匹配片段 | `TokenStream` |
| 输出 | 模板代码 | 任意 `TokenStream` |
| 解析能力 | 有限（片段说明符） | 完整（可用 `syn` 解析 AST）|
| 灵活性 | 较低 | 极高 |
| 编译错误定位 | 较好 | 较难 |

## 70.4 返回值的所有权

类函数过程宏返回的 `TokenStream` 会被编译器插入到宏调用位置。返回的代码必须是有效的 Rust 代码片段，否则会导致编译错误。

## 70.5 常见使用场景

| 场景 | 示例 |
|------|------|
| 嵌入式 DSL | `sql!("SELECT ...")`, `html!(...)`, `css!(...)` |
| 代码生成 | `new_struct!(...)`, `builder!(...)` |
| 测试辅助 | `test_case!(...)`, `bench!(...)` |
| 序列化格式 | `json!("...")`, `toml!("...")` |

## 70.6 练习

### 练习 1：SQL 查询宏

编写一个 `sql!` 类函数过程宏，接收一个字符串字面量，生成打印查询语句并返回查询字符串的代码。

### 练习 2：HTML 模板宏

编写一个 `html!` 宏，接收简单的 HTML 标记，生成 `String` 类型的 HTML 内容。

### 练习 3：重试宏

编写一个 `retry!(n, { ... })` 宏，将代码块包装在重试逻辑中，最多重试 n 次。

### 练习 4：日志宏

编写一个 `log_calls!` 宏，在代码块执行前后打印日志。

## 小结

- 类函数过程宏使用 `#[proc_macro]` 标记
- 语法形式为 `macro_name!(...)`，可在表达式位置调用
- 接收一个 `TokenStream` 参数（宏调用括号内的内容）
- 返回 `TokenStream`，插入到宏调用位置
- 可使用 `syn` 解析输入，`quote` 生成输出
- 适合构建 DSL、代码生成等场景

## 参考

- [The Little Book of Rust Macros - Function-like Macros](https://danielkeep.github.io/tlborm/book/proc-macros/fn-like.html)
- [syn crate 文档](https://docs.rs/syn)
- [quote crate 文档](https://docs.rs/quote)
- [proc_macro crate 文档](https://doc.rust-lang.org/std/macro/index.html)
