# 第十九章：过程宏进阶

过程宏比声明式宏更强大，它是一个真正的 Rust 函数，接收 `TokenStream` 作为输入，产生 `TokenStream` 作为输出。过程宏有三种类型：

1. **自定义 derive 宏**：`#[derive(MyMacro)]`
2. **类属性宏（Attribute-like macro）**：`#[my_attribute]`
3. **类函数宏（Function-like macro）**：`my_macro!()`

本章详细讲解这三种过程宏的编写、调试，以及过程宏 crate 的组织与发布。

## 19.1 过程宏 crate 的组织

过程宏必须放在自己的 crate 中，并且该 crate 必须在 `Cargo.toml` 中声明 `proc-macro = true`：

```toml
[lib]
proc-macro = true

[dependencies]
proc-macro2 = "1.0"
quote = "1.0"
syn = { version = "2.0", features = ["full"] }
```

### 关键依赖

- **`proc-macro`**：标准库 crate，提供 `TokenStream` 类型和过程宏属性宏
- **`proc-macro2`**：`proc-macro` 的封装，可以在非过程宏上下文中使用（如测试）
- **`quote`**：将 `syn` 的数据结构转回 `TokenStream`
- **`syn`**：解析 Rust 代码为 `TokenStream` 的数据结构（如 `DeriveInput`、`ItemFn` 等）

## 19.2 类属性宏（Attribute-like macro）

类属性宏类似于自定义属性，可以附加在函数、结构体等上。它接收两个参数：属性参数和被修饰的项。

```rust,playable
// 在过程宏 crate 中
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn};

#[proc_macro_attribute]
pub fn route(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);
    let name = &input.sig.ident;
    let gen = quote! {
        #[allow(dead_code)]
        #input
        impl #name {
            pub fn route_info(&self) -> &'static str {
                stringify!(#name)
            }
        }
    };
    gen.into()
}
```

使用方：

```rust
use my_macro::route;

#[route]
fn my_handler() {
    println!("处理请求");
}

fn main() {
    println!("{}", my_handler.route_info());
}
```

## 19.3 类函数宏（Function-like macro）

类函数宏像函数一样调用，使用 `!` 后跟括号：

```rust,playable
// 在过程宏 crate 中
use proc_macro::TokenStream;
use quote::quote;

#[proc_macro]
pub fn sql(input: TokenStream) -> TokenStream {
    let input_str = input.to_string();
    let gen = quote! {
        {
            println!("执行 SQL: {}", #input_str);
            #input_str
        }
    };
    gen.into()
}
```

使用方：

```rust
use my_macro::sql;

fn main() {
    let query = sql!("SELECT * FROM users");
    println!("{}", query);
}
```

## 19.4 自定义 derive 宏

derive 宏是最常见的过程宏，用于为结构体或枚举自动实现 trait：

```rust,playable
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(HelloMacro)]
pub fn hello_macro_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;

    let gen = quote! {
        impl HelloMacro for #name {
            fn hello_macro(&self) {
                println!("Hello, Macro! My name is {}", stringify!(#name));
            }
        }
    };

    gen.into()
}
```

使用方：

```rust
use my_macro::HelloMacro;

#[derive(HelloMacro)]
struct MyStruct;

fn main() {
    let s = MyStruct;
    s.hello_macro();
}
```

### derive 宏的输入结构

`DeriveInput` 包含：
- `ident`：结构体/枚举名称
- `data`：数据定义（结构体字段或枚举变体）
- `generics`：泛型参数
- `attrs`：属性

## 19.5 过程宏内部原理与调试

### TokenStream 流程

1. 编译器将宏调用处的源代码解析为 `TokenStream`
2. 过程宏函数接收这个 `TokenStream`
3. 过程宏使用 `syn` 将 `TokenStream` 解析为结构化数据（如 `DeriveInput`）
4. 过程宏根据解析结果生成新的代码，使用 `quote!` 宏转回 `TokenStream`
5. 编译器将新的 `TokenStream` 插入到原代码位置继续编译

### 调试过程宏

过程宏的调试比较困难，因为宏在编译期展开。常用方法：

1. 使用 `cargo expand` 查看宏展开后的代码：
   ```bash
   cargo install cargo-expand
   cargo expand
   ```

2. 在过程宏中打印调试信息（会在编译时显示）：
   ```rust
   eprintln!("调试信息：{:?}", input);
   ```

3. 检查 `syn` 解析错误，确保输入的代码结构正确

## 19.6 过程宏的 crate 组织与发布

### 完整的目录结构

```
my_proc_macro/
├── Cargo.toml          # proc-macro = true
├── src/
│   └── lib.rs          # 过程宏实现
└── my_proc_macro_derive/  # 可选：重导出 trait
    └── Cargo.toml
```

### 发布到 Crates.io

1. 确保 `Cargo.toml` 中包含所有必要字段
2. 运行 `cargo publish --dry-run` 检查
3. 运行 `cargo publish` 发布

### 版本兼容性

过程宏 crate 通常需要与 `syn` 和 `quote` 的特定版本配合使用。发布前请确保依赖版本范围合理，避免给用户带来编译问题。

## 19.7 练习题

### 练习 1：编写自定义 derive 宏

编写一个过程宏 crate `my_derive`，提供 `#[derive(Describe)]` 宏，为结构体自动生成 `describe()` 方法，返回结构体名和字段名的字符串表示。

### 练习 2：编写类属性宏

编写一个类属性宏 `#[log_calls]`，记录函数的调用参数和返回值。例如：

```rust
#[log_calls]
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

调用 `add(2, 3)` 时打印 `调用 add(2, 3) -> 5`。

### 练习 3：编写类函数宏

编写一个类函数宏 `html!`，将简单的 HTML 模板字符串转换为 Rust 字符串：

```rust
let page = html!("<div><h1>标题</h1></div>");
```

### 练习 4：使用 cargo expand 查看宏展开

安装 `cargo-expand`，在使用过程宏的项目中运行 `cargo expand`，观察宏展开后的代码结构。
