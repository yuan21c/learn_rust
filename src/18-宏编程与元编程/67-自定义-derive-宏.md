# 第 67 章：自定义 derive 宏

&gt; **本章目标**：掌握自定义派生宏（derive macro）的完整编写流程，理解 `syn` 解析 `DeriveInput`、`quote` 生成代码、宏 crate 的组织，能为自定义 trait 编写 `#[derive(MyTrait)]` 宏并实现自动代码生成。

派生宏是最常用的过程宏类型，使用 `#[derive(TraitName)]` 语法自动为结构体或枚举实现 trait。本章通过完整示例讲解如何编写自定义 derive 宏。

## 67.1 derive 宏的完整流程

编写 derive 需要三个 crate：

1. **宏定义 crate**（`proc-macro = true`）：编写宏逻辑
2. ** trait 定义 crate**：定义要自动实现的 trait
3. **使用 crate**：使用 `#[derive(Trait)]`

### 示例：自定义 `HelloMacro` trait

#### 第一步：定义 trait crate（`hello_macro`）

```toml
# hello_macro/Cargo.toml
[package]
name = "hello_macro"
version = "0.1.0"
edition = "2021"

[dependencies]
```

```rust
// hello_macro/src/lib.rs
pub trait HelloMacro {
    fn hello_macro(&self);
}
```

#### 第二步：定义宏 crate（`hello_macro_derive`）

```toml
# hello_macro_derive/Cargo.toml
[package]
name = "hello_macro_derive"
version = "0.1.0"
edition = "2021"

[lib]
proc-macro = true

[dependencies]
syn = "2.0"
quote = "1.0"
proc-macro2 = "1.0"
```

```rust
// hello_macro_derive/src/lib.rs
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(HelloMacro)]
pub fn hello_macro_derive(input: TokenStream) -> TokenStream {
    // 解析输入的 Rust 代码为 DeriveInput 语法树
    let input = parse_macro_input!(input as DeriveInput);
    
    // 获取结构体或枚举的名称
    let name = &input.ident;
    
    // 生成 impl 代码
    let expanded = quote! {
        impl HelloMacro for #name {
            fn hello_macro(&self) {
                println!("你好，来自 {} 的宏！", stringify!(#name));
            }
        }
    };
    
    TokenStream::from(expanded)
}
```

#### 第三步：使用 derive 宏

```toml
# 使用 crate/Cargo.toml
[dependencies]
hello_macro = { path = "../hello_macro" }
hello_macro_derive = { path = "../hello_macro_derive" }
```

```rust
use hello_macro::HelloMacro;
use hello_macro_derive::HelloMacro;

#[derive(HelloMacro)]
struct Pancakes;

fn main() {
    let p = Pancakes;
    p.hello_macro(); // 输出：你好，来自 Pancakes 的宏！
}
```

## 67.2 处理结构体字段

derive 宏通常需要处理输入类型的字段。`syn` 提供 `Data` 枚举来区分结构体、枚举和联合体：

```rust,playable
use syn::{Data, Fields, DeriveInput};

fn process_fields(input: &DeriveInput) {
    match &input.data {
        Data::Struct(data_struct) => {
            match &data_struct.fields {
                Fields::Named(fields) => {
                    for field in &fields.named {
                        let name = &field.ident;
                        let ty = &field.ty;
                        println!("字段名：{:?}, 类型：{}", name, ty);
                    }
                }
                Fields::Unnamed(fields) => {
                    for (i, field) in fields.unnamed.iter().enumerate() {
                        let ty = &field.ty;
                        println!("元组字段 {}：{}", i, ty);
                    }
                }
                Fields::Unit => {
                    println!("单元结构体");
                }
            }
        }
        Data::Enum(_) => {
            println!("这是一个枚举");
        }
        Data::Union(_) => {
            println!("这是一个联合体");
        }
    }
}
```

## 67.3 生成基于字段的代码

例如，为每个字段生成一个打印语句：

```rust
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, Data, Fields};

#[proc_macro_derive(PrintFields)]
pub fn print_fields_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    
    // 收集字段名
    let field_names = match &input.data {
        Data::Struct(data_struct) => {
            match &data_struct.fields {
                Fields::Named(fields) => {
                    fields.named.iter().map(|f| f.ident.as_ref().unwrap()).collect::<Vec<_>>()
                }
                _ => vec![],
            }
        }
        _ => vec![],
    };
    
    // 为每个字段生成打印语句
    let field_print = field_names.iter().map(|field_name| {
        quote! {
            println!("{}: {:?}", stringify!(#field_name), self.#field_name);
        }
    });
    
    let expanded = quote! {
        impl PrintFields for #name {
            fn print_fields(&self) {
                #(#field_print)*
            }
        }
    };
    
    TokenStream::from(expanded)
}
```

`#(#field_print)*` 是 `quote!` 的重复语法，对 `field_print` 中的每个元素生成代码。

## 67.4 宏的错误处理

derive 宏在解析失败时应返回编译错误而非 panic。使用 `syn::Error`：

```rust
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, Error};

#[proc_macro_derive(HelloMacro)]
pub fn hello_macro_derive(input: TokenStream) -> TokenStream {
    let input = match parse_macro_input!(input as DeriveInput) {
        Ok(input) => input,
        Err(e) => return TokenStream::from(e.to_compile_error()),
    };
    
    // ... 正常处理
    TokenStream::from(expanded)
}
```

`e.to_compile_error()` 将解析错误转换为编译错误 token 流。

## 67.5 宏 crate 的组织建议

实际项目中，derive 宏通常拆分为三个 crate：

| crate | 用途 |
|-------|------|
| `my_trait` | 定义 trait |
| `my_trait_derive` | 过程宏实现（`proc-macro = true`） |
| `my_trait_derive_internals`（可选） | 宏内部共享逻辑，供测试使用 |

使用 `proc-macro2` 替代 `proc_macro` 编写核心逻辑，可使宏逻辑在普通测试中可调用。

## 67.6 练习

### 练习 1：自定义 derive 宏

定义一个 `Describe` trait，包含 `describe(&self) -> String` 方法。编写 `#[derive(Describe)]` 宏，自动生成返回结构体名称和字段信息的实现。

### 练习 2：处理元组结构体

编写一个 derive 宏，能处理元组结构体（如 `struct Point(i32, i32)`），为每个字段生成访问方法。

### 练习 3：错误处理

修改 derive 宏，当输入不是结构体（如枚举）时返回友好的编译错误，而不是 panic。

### 练习 4：生成构造函数

编写一个 derive 宏，为结构体自动生成一个 `new()` 构造函数，参数为所有字段。

## 小结

- 派生宏使用 `#[proc_macro_derive(TraitName)]` 定义
- `syn::parse_macro_input!` 将 `TokenStream` 解析为 `DeriveInput` AST
- `quote!` 生成输出代码，`#name` 语法插入变量
- `quote!` 中的 `#(#item)*` 用于重复生成代码
- `syn::Error::to_compile_error()` 将错误转换为编译错误
- 实际项目通常拆分为 trait crate、derive crate 和（可选）internals crate

## 参考

- [The Little Book of Rust Macros - Derive Macros](https://danielkeep.github.io/tlborm/book/proc-macros/derives.html)
- [syn crate 文档](https://docs.rs/syn)
- [quote crate 文档](https://docs.rs/quote)
- [proc-macro crate 文档](https://doc.rust-lang.org/std/macro/index.html)
