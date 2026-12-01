# 第 066 章：过程宏简介与 proc-macro-crate

## 学习目标

- 区分函数式、属性和派生过程宏。
- 理解过程宏 crate 的编译期边界和导出规则。
- 使用 Syn 2 解析输入并用 quote 生成 TokenStream。
- 理解 proc-macro-crate 如何处理调用方对依赖 crate 的重命名。

## 1. 过程宏是什么

过程宏在编译期间接收 TokenStream，并生成新的 TokenStream。它不是普通运行时函数，也不是宏展开后在程序运行时继续执行的代码。

Rust 提供三类过程宏：

| 类型 | 调用形式 | 典型用途 |
|---|---|---|
| 函数式宏 | `make_answer!(...)` | 根据输入 token 生成代码 |
| 属性宏 | `#[route(...)]` | 转换被标记的 item |
| 派生宏 | `#[derive(MyTrait)]` | 为类型生成 trait 实现 |

过程宏在构建时运行，通常用于生成代码、校验声明或提供声明式 API。宏实现应尽量确定、快速，并避免不必要的文件、环境或网络副作用。

## 2. proc-macro crate 的规则

过程宏必须定义在单独的 crate 中，并在 Cargo.toml 中声明：

```toml
[lib]
proc-macro = true
```

过程宏 crate 的关键限制是：对外只能导出过程宏入口（函数式宏、属性宏、派生宏），不能像普通 library crate 一样导出任意普通 Rust API 供调用方使用。它仍然可以在 crate 内部定义私有辅助函数和模块，也可以依赖普通 crate。依赖是否可用取决于它们能否在构建宏的 host target 上编译，并非只能依赖 syn、quote 等少数指定 crate。

典型依赖：

```toml
[dependencies]
proc-macro2 = "1"
quote = "1"
syn = { version = "2", features = ["full"] }
proc-macro-crate = "3"
```

## 3. 函数式过程宏

```rust
use proc_macro::TokenStream;
use quote::quote;

#[proc_macro]
pub fn make_answer(_input: TokenStream) -> TokenStream {
    quote! {
        fn answer() -> u32 {
            42
        }
    }
    .into()
}
```

使用方依赖宏 crate 并导入宏：

```rust
use my_proc_macro::make_answer;

make_answer!();

fn main() {
    println!("{}", answer());
}
```

## 4. 派生宏

派生宏通常需要与被实现的 trait 分开组织。下面仅展示宏入口的基本形式：

```rust
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(HelloMacro)]
pub fn hello_macro(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    quote! {
        impl HelloMacro for #name {
            fn hello_macro(&self) {
                println!("Hello from {}", stringify!(#name));
            }
        }
    }
    .into()
}
```

这里假定使用方能够解析到 HelloMacro trait。真实 derive 还应考虑泛型、where 子句、字段类型约束、crate 路径和不支持的数据类型；后续章节会展开。

## 5. 属性宏

属性宏接收属性参数和被标记 item：

```rust
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn};

#[proc_macro_attribute]
pub fn keep_function(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let function = parse_macro_input!(item as ItemFn);
    quote!(#function).into()
}
```

这个示例只解析后原样输出函数，没有添加行为。修改函数时，应在 syn AST 上进行有目的的转换，再用 quote 生成结果。

## 6. Syn 与 quote

- syn 将 TokenStream 解析为 Rust 语法树，例如 DeriveInput、ItemFn。
- quote 使用插值和重复语法生成 TokenStream。
- proc_macro2 提供可在普通 crate 和测试环境中使用的 TokenStream 类型。
- proc_macro 是编译器提供的过程宏 API，入口函数使用它的 TokenStream 类型。

对于可恢复的输入错误，使用 syn::Error 并转换为 compile_error! token；不要用 panic! 代替用户可理解的诊断。

## 7. proc-macro-crate：处理依赖重命名

宏生成代码时，若直接写死 `::hello_macro`，调用方把依赖重命名后，生成代码可能无法解析：

```toml
[dependencies]
my_api = { package = "hello_macro", version = "0.1" }
```

proc-macro-crate 可以根据包名查询调用方实际使用的 crate 名：

```rust
use proc_macro2::Span;
use proc_macro_crate::{crate_name, FoundCrate};
use quote::format_ident;

fn api_crate_path() -> proc_macro2::TokenStream {
    match crate_name("hello_macro") {
        Ok(FoundCrate::Itself) => quote::quote!(crate),
        Ok(FoundCrate::Name(name)) => {
            let ident = format_ident!("{}", name, span = Span::call_site());
            quote::quote!(::#ident)
        }
        Err(_) => quote::quote!(::hello_macro),
    }
}
```

实际项目应将包名与生成路径策略集中管理，并为依赖重命名场景添加编译测试。proc-macro-crate 查询的是调用方 Cargo crate 的依赖名称，不会替你定义 trait，也不会自动修复错误的生成代码。

## 8. 常见误区

- 过程宏在运行时执行：错误，它在编译期间执行。
- proc-macro crate 不能包含任何普通代码：错误，限制的是对外导出普通 API；私有辅助逻辑可以存在。
- 过程宏只能依赖 syn/quote：错误，依赖需要能在 host 构建环境编译。
- 属性宏返回 syn::ItemFn：错误，入口必须返回 proc_macro::TokenStream。
- 写死依赖 crate 名总是可靠：错误，调用方可以重命名依赖。

## 9. 练习

1. 编写函数式过程宏，生成一个返回常量的函数。
2. 编写属性宏，解析 ItemFn 并原样输出。
3. 将宏内部纯逻辑移到普通 crate，使用 proc_macro2 TokenStream 编写单元测试。
4. 在使用方 Cargo.toml 中重命名 trait crate，使用 proc-macro-crate 生成正确路径。

## 小结

过程宏在编译期间转换 TokenStream，必须定义在 proc-macro crate。Syn 负责解析，quote 负责生成。proc-macro crate 可有私有辅助代码和普通依赖，但对外导出受限。proc-macro-crate 用于识别调用方重命名后的依赖路径。
