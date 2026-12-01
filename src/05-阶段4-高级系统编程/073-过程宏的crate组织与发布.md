# 第 073 章：过程宏的 Crate 组织与发布

## 学习目标

- 设计 trait/API crate 与 derive proc-macro crate 的边界。
- 理解 proc-macro crate 的导出限制，而不是误解为不能包含普通私有代码。
- 了解何时需要独立 internals crate。
- 掌握重导出、依赖关系和发布前检查。

## 1. proc-macro crate 的边界

过程宏必须在单独 crate 中定义，并在 Cargo.toml 中设置：

```toml
[lib]
proc-macro = true
```

该 crate 对外导出的项目受到限制：只能导出过程宏入口，不能把普通函数或 trait 作为常规公共 API 导出给下游使用。crate 内部仍可定义私有函数、模块和类型，也可以依赖普通 crate。依赖并非限定为少数几个固定 crate；它们需要能够在构建过程宏的 host 环境中编译。

过程宏在编译期间执行。它可以访问构建环境提供的能力，因此宏实现应避免不必要的文件、网络或环境副作用，并尽量保证可重复构建。

## 2. 推荐的 crate 组织

最常见的是两个 crate：

```text
hello_macro/
├── Cargo.toml
└── src/lib.rs                 # trait/API，并重导出 derive 宏

hello_macro_derive/
├── Cargo.toml
└── src/lib.rs                 # proc-macro = true
```

只有当宏展开逻辑需要跨多个宏复用，或希望在普通 crate 中进行更完整的单元测试时，才增加可选的 internals crate：

```text
hello_macro_internals/
├── Cargo.toml
└── src/lib.rs                 # proc_macro2 + syn + quote 的普通库逻辑
```

职责如下：

| crate | 职责 |
|---|---|
| hello_macro | 定义 trait/API，重导出 derive 宏 |
| hello_macro_derive | 只负责过程宏入口与编译期桥接 |
| hello_macro_internals（可选） | 保存可复用、可测试的宏展开逻辑 |

## 3. Trait/API crate

```toml
[package]
name = "hello_macro"
version = "0.1.0"
edition = "2021"

[dependencies]
hello_macro_derive = { path = "../hello_macro_derive" }
```

```rust
pub use hello_macro_derive::HelloMacro;

pub trait HelloMacro {
    fn hello_macro(&self);
}
```

同名 trait 和 derive 宏可以在不同命名空间中共存。调用方只需依赖 hello_macro，并导入 HelloMacro。

## 4. Derive crate

```toml
[package]
name = "hello_macro_derive"
version = "0.1.0"
edition = "2021"

[lib]
proc-macro = true

[dependencies]
proc-macro2 = "1"
quote = "1"
syn = { version = "2", features = ["full"] }
proc-macro-crate = "3"
```

入口示例：

```rust
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(HelloMacro)]
pub fn derive_hello_macro(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    quote! {
        impl ::hello_macro::HelloMacro for #name {
            fn hello_macro(&self) {
                println!("Hello from {}", stringify!(#name));
            }
        }
    }
    .into()
}
```

上例为展示最小结构，生成路径写死为 `::hello_macro`。正式发布的宏应考虑调用方重命名依赖，并使用 proc-macro-crate 解析实际 crate 名；相关实现见第 066 章。

## 5. 使用方

```toml
[dependencies]
hello_macro = { path = "../hello_macro" }
```

```rust
use hello_macro::HelloMacro;

#[derive(HelloMacro)]
struct Pancakes;

fn main() {
    Pancakes.hello_macro();
}
```

若 API crate 没有重导出 derive 宏，使用方才需要分别依赖并导入 trait crate 与 derive crate。推荐重导出可以简化使用者接口。

## 6. proc_macro2 与可测试逻辑

proc_macro::TokenStream 是过程宏入口使用的编译器 API。proc_macro2::TokenStream 与其互转，且可在普通 crate 的测试中构造和检查。

可把解析和代码生成放入普通函数，入口只负责类型转换与错误返回。只有当这段逻辑确实需要跨 crate 复用或隔离测试时，才值得增加 internals crate；不要为了凑“三 crate 模式”增加不必要的包。

## 7. 发布前检查

发布前确认：
- derive crate 的 Cargo.toml 声明 proc-macro = true。
- trait/API crate 正确依赖并重导出 derive crate。
- 生成代码中的 trait 路径在依赖重命名时仍有效。
- 宏对不支持的输入返回清晰编译错误。
- 泛型、where 子句和目标数据类型均有测试。
- cargo package / publish --dry-run 中包含所需文件。
- README、文档和版本号符合实际发布接口。

库项目通常不要求提交 Cargo.lock；应用项目是否提交锁文件应遵循项目策略。

## 8. 练习

1. 创建 trait/API crate 与 derive crate，并从 API crate 重导出宏。
2. 为泛型结构体生成 trait 实现。
3. 增加可选 internals crate，并为宏展开逻辑写单元测试。
4. 在调用方重命名依赖，修复生成代码路径。
5. 运行 cargo publish --dry-run，检查打包内容。

## 小结

过程宏 crate 的限制重点在公共导出边界，而不是禁止私有辅助代码或任意普通依赖。常见项目只需 trait/API crate 与 derive crate；internals crate 是可选的测试/复用边界。对外重导出宏能简化使用者依赖。
