# 第 068 章：自定义 Derive 宏

## 学习目标

- 掌握 derive 宏从输入解析到代码生成的流程。
- 使用 Syn 2 处理结构体、枚举和泛型。
- 正确处理不支持的输入并生成编译错误。
- 处理 trait crate 的依赖重命名。

## 1. Derive 宏的 crate 结构

一个常见项目包含：
- trait/API crate：定义 trait，并可重导出 derive 宏。
- derive crate：声明 `proc-macro = true`，实现宏入口。
- 使用 crate：依赖 API crate 并使用 `#[derive(...)]`。

不一定必须拆成三个 crate；只有当共享宏逻辑需要独立测试或复用时，才需要额外的 internals crate。

## 2. 定义 trait

```rust
pub trait HelloMacro {
    fn hello_macro(&self);
}
```

API crate 可以重导出 derive 宏，使使用方只需依赖一个 crate：

```rust
pub use hello_macro_derive::HelloMacro;
```

Rust 的 trait 名称与 derive 宏名称位于不同命名空间，因此同名重导出是常见组织方式。

## 3. 最小 derive 实现

Syn 2 的 DeriveInput 包含标识符、泛型和数据结构。对于泛型类型，生成 impl 时必须使用 split_for_impl 保留泛型参数和 where 子句。

```rust
use proc_macro::TokenStream;
use proc_macro_crate::{crate_name, FoundCrate};
use proc_macro2::Span;
use quote::{format_ident, quote};
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(HelloMacro)]
pub fn derive_hello_macro(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_hello_macro(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn expand_hello_macro(
    input: DeriveInput,
) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) =
        input.generics.split_for_impl();

    let api_path = match crate_name("hello_macro") {
        Ok(FoundCrate::Itself) => quote!(crate),
        Ok(FoundCrate::Name(name)) => {
            let ident = format_ident!("{}", name, span = Span::call_site());
            quote!(::#ident)
        }
        Err(_) => {
            return Err(syn::Error::new_spanned(
                name,
                "无法定位 hello_macro crate，请检查依赖配置",
            ));
        }
    };

    Ok(quote! {
        impl #impl_generics #api_path::HelloMacro
            for #name #ty_generics #where_clause
        {
            fn hello_macro(&self) {
                println!("Hello from {}", stringify!(#name));
            }
        }
    })
}
```

这里的 `parse_macro_input!` 会在输入无法解析时自动生成编译错误并提前返回，不会返回 Result。因此不要把它写成 `match parse_macro_input!(...) { Ok(..), Err(..) }`。

如果希望自行控制解析错误，可直接调用 `syn::parse::<DeriveInput>(input)`，匹配其 Result，并在 Err 分支调用 `error.into_compile_error().into()`。

## 4. 处理结构体、枚举和联合体

DeriveInput.data 是 Data 枚举：
- Data::Struct：结构体，可继续区分 Fields::Named、Unnamed、Unit。
- Data::Enum：枚举，包含多个 Variant。
- Data::Union：联合体，字段访问有额外安全约束。

宏应明确声明支持哪些输入。若只支持结构体，应为枚举和联合体返回 syn::Error，而不是忽略它们或生成不完整代码。

```rust
use syn::{Data, DeriveInput, Error};

fn require_struct(input: &DeriveInput) -> syn::Result<()> {
    match &input.data {
        Data::Struct(_) => Ok(()),
        Data::Enum(_) => Err(Error::new_spanned(
            &input.ident,
            "HelloMacro 当前只支持结构体",
        )),
        Data::Union(_) => Err(Error::new_spanned(
            &input.ident,
            "HelloMacro 不支持 union",
        )),
    }
}
```

## 5. 解析错误与语义错误

过程宏至少有两类错误：
1. 语法解析错误：输入 token 不是合法的目标语法，由 syn::parse 或 parse_macro_input! 处理。
2. 宏自身不支持的输入：语法有效，但不满足宏的设计约束，应使用 syn::Error::new_spanned 等 API 产生定位明确的编译错误。

不要用 unwrap、expect 或 panic 处理用户输入错误。它们会让诊断信息难以理解。

## 6. quote 的重复语法

`quote!` 支持插值和重复：

```rust
let statements = fields.iter().map(|field| {
    let ident = &field.ident;
    quote! {
        println!("{} = {:?}", stringify!(#ident), self.#ident);
    }
});

let expanded = quote! {
    fn print_fields(&self) {
        #(#statements)*
    }
};
```

实际代码应根据 Fields::Named、Fields::Unnamed 和 Fields::Unit 分别生成访问表达式；不能对没有字段标识符的元组字段直接使用 field.ident。

## 7. 测试策略

建议将宏展开核心逻辑写成接收 proc_macro2::TokenStream 或 syn AST 的普通函数，放在可测试的普通 crate 或宏 crate 的私有模块中。测试至少覆盖：
- 普通结构体；
- 泛型结构体和 where 子句；
- 单元结构体；
- 不支持的枚举/union；
- 依赖 crate 被重命名的使用方。

过程宏入口仍然必须位于 proc-macro crate。proc_macro2 让逻辑更容易在普通测试上下文中运行，但不能代替最终在真实调用 crate 中的集成测试。

## 8. 练习

1. 为泛型结构体生成 trait impl，并保留 where 子句。
2. 为命名字段结构体生成字段输出代码。
3. 对枚举输入返回带类型名称的错误。
4. 将 trait crate 在使用方重命名，验证生成路径仍然有效。

## 小结

Syn 2 的 DeriveInput 提供标识符、泛型和数据结构；split_for_impl 保留泛型签名。parse_macro_input! 失败时会生成 compile_error token 并提前返回，不返回 Result。宏自身的限制应通过 syn::Error 报告。
