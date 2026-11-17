# 第 72 章 章：过程宏的 crate 组织与发布

&gt; **本章目标**：理解过程宏 crate 的组织结构，掌握三crate 拆分模式（trait 定义 crate、derive 宏 crate、internals crate），掌握 `proc-macro = true` 的配置与依赖限制，了解过程宏 crate 的发布与使用方式。

过程宏必须定义在声明了 `proc-macro = true` 的独立 crate 中。由于过程宏 crate 有一些限制（如不能包含普通代码、依赖受限等），实际项目中通常采用三crate 拆分模式来组织代码。

## 72.1 过程宏 crate 的限制

声明了 `proc-macro = true` 的 crate 有以下限制：

1. **不能包含普通代码**：该 crate 只能导出过程宏，不能有普通的库代码供其他 crate 直接使用
2. **依赖受限**：只能依赖少数几个 crate（如 `proc-macro2`、`quote`、`syn`），且这些依赖也需要支持 proc-macro 环境
3. **编译期执行**：过程宏代码在编译期运行，不能访问运行时的文件系统、网络等（除非通过构建脚本）

### Cargo.toml 配置示例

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
proc-macro2 = "1.0"
```

## 72.2 三crate 拆分模式

为了克服过程宏 crate 的限制，并方便测试，实际项目通常将过程宏拆分为三个 crate：

```
my_macro/
├── Cargo.toml                  # 重导出 crate，对外暴露宏
├── my_macro_derive/            # 过程宏实现（proc-macro = true）
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs
└── my_macro_internals/         # 宏内部共享逻辑（可选，可用于测试）
    ├── Cargo.toml
    └── src/
        └── lib.rs
```

### 三个 crate 的职责

| crate | 用途 | 特点 |
|-------|------|------|
| `my_macro` | 重导出，对外接口 | 依赖 `my_macro_derive`，向用户暴露 `#[derive]` |
| `my_macro_derive` | 过程宏实现 | `proc-macro = true`，编写宏逻辑 |
| `my_macro_internals` | 共享逻辑（可选） | 普通 crate，可编写单元测试，供 `my_macro_derive` 依赖 |

### 示例：HelloMacro 三crate 结构

#### 1. trait 定义 crate（`hello_macro`）

```toml
# hello_macro/Cargo.toml
[package]
name = "hello_macro"
version = "0.1.0"
edition = "2021"

[dependencies]
hello_macro_derive = { path = "./hello_macro_derive" }
```

```rust
// hello_macro/src/lib.rs
pub use hello_macro_derive::HelloMacro;
pub trait HelloMacro {
    fn hello_macro(&self);
}
```

#### 2. 过程宏实现 crate（`hello_macro_derive`）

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
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    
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

#### 3. 使用 crate

```toml
# 使用者/Cargo.toml
[dependencies]
hello_macro = { path = "../hello_macro" }
```

```rust
use hello_macro::HelloMacro;
use hello_macro::hello_macro_derive::HelloMacro; // 或通过重导出

#[derive(HelloMacro)]
struct Pancakes;

fn main() {
    Pancakes.hello_macro();
}
```

## 72.3 使用 `proc-macro2` 方便测试

`proc_macro::TokenStream` 只能在过程宏 crate 中使用，且难以在单元测试中直接构建。`proc_macro2` 提供了功能相同的 `TokenStream`，可用于普通 crate 和测试中。

### 在 internals crate 中编写可测试逻辑

```rust
// my_macro_internals/src/lib.rs
use proc_macro2::TokenStream;
use quote::quote;

pub fn expand_my_macro(input: TokenStream) -> TokenStream {
    quote! {
        // 生成代码
        42
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_expand() {
        let input: TokenStream = quote!(hello);
        let output = expand_my_macro(input);
        assert!(!output.to_string().is_empty());
    }
}
```

然后在 `my_macro_derive` 中调用：

```rust
// hello_macro_derive/src/lib.rs
use proc_macro::TokenStream;
use my_macro_internals::expand_my_macro;

#[proc_macro_derive(MyMacro)]
pub fn my_macro_derive(input: TokenStream) -> TokenStream {
    let input2: proc_macro2::TokenStream = input.into();
    let output2 = expand_my_macro(input2);
    output2.into()
}
```

## 72.4 发布过程宏 crate

过程宏 crate 可以像普通 crate 一样发布到 Crates.io。发布前需要确保：

1. `Cargo.toml` 中 `[lib]` 声明了 `proc-macro = true`
2. 所有依赖都已正确声明（`syn`、`quote`、`proc-macro2` 等）
3. `Cargo.lock` 已生成（应用项目应提交，库项目可选）

发布命令：

```bash
cargo publish
```

### 使用者的依赖方式

```toml
[dependencies]
hello_macro = "0.1.0"
```

用户不需要知道过程宏的内部实现，只需依赖重导出的 `hello_macro` crate 即可。

## 72.5 常见问题

| 问题 | 原因 | 解决方案 |
|------|------|---------|
| `proc-macro crate` 不能有普通代码 | 限制 | 将普通代码放入 `internals` crate |
| `syn` 版本不匹配 | 过程宏和使用者使用不同版本的 `syn` | 统一版本，或在 `internals` 中统一管理 |
| 过程宏调试困难 | 编译期执行，不易调试 | 使用 `cargo expand`、`eprintln!` |
| 宏不生效 | 没有导入宏 | 确保 `use` 导入了过程宏 trait 或宏函数 |

## 72.6 练习

### 练习 1：三crate 拆分

创建一个三crate 结构的过程宏项目：`my_trait`（trait 定义）、`my_trait_derive`（过程宏实现）、`my_trait_internals`（共享逻辑）。在 `my_trait_derive` 中实现 `#[derive(MyTrait)]`。

### 练习 2：internals 测试

在 `my_trait_internals` crate 中编写单元测试，测试宏展开逻辑的正确性。

### 练习 3：发布准备

运行 `cargo publish --dry-run`，检查过程宏 crate 是否可以正常打包，查看会包含哪些文件。

### 练习 4：使用者视角

创建一个独立的使用 crate，依赖你的 `my_trait` crate，使用 `#[derive(MyTrait)]`，确认宏可以正常工作。

## 小结

- 过程宏必须在 `proc-macro = true` 的独立 crate 中定义
- 过程宏 crate 有依赖和代码限制，推荐采用三crate 拆分模式
- `proc-macro2` 可用于编写可测试的宏逻辑
- 过程宏 crate 可正常发布到 Crates.io
- 使用者只需依赖重导出的 trait crate，无需关心过程宏内部实现

## 参考

- [The Little Book of Rust Macros - Proc Macro Crates](https://danielkeep.github.io/tlborm/book/proc-macros/crates.html)
- [proc-macro2 crate 文档](https://docs.rs/proc-macro2)
- [Cargo Book - proc-macro](https://doc.rust-lang.org/cargo/reference/manifest.html#the-proc-macro-keyword)
- [syn crate 文档](https://docs.rs/syn)
