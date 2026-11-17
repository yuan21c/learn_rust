# 第 66 章：TokenStream 基础

&gt; **本章目标**：理解 `TokenStream` 的概念与作用，掌握 `TokenStream`、`TokenTree`、`Ident`、`Literal`、`Punct`、`Group` 等核心类型，了解过程宏中如何解析和生成 `TokenStream`，能使用 `syn` 和 `quote` 处理 token 流。

`TokenStream` 是 Rust 过程宏的核心数据类型，代表一段 Rust 代码的“标记流”（token stream），即经过词法分析后的 token 序列。过程宏接收 `TokenStream` 作为输入，输出转换后的 `TokenStream`。

## 66.1 什么是 TokenStream

Rust 编译器在处理宏之前，首先将源代码分解为 token 流。每个 token 代表一个最小的语法单元，如标识符、字面量、标点符号、分组（括号等）。

`proc_macro::TokenStream` 是过程宏使用的 token 流类型，它是 `Vec<TokenTree>` 的封装。

## 66.2 TokenTree 枚举

`TokenTree` 是 token 流中的单元，有四种形式：

```rust
pub enum TokenTree {
    Ident(Ident),        // 标识符，如函数名、变量名
    Punct(Punct),        // 标点符号，如 `+`, `,`, `::`
    Literal(Literal),    // 字面量，如 `42`, `"hello"`
    Group(Group),        // 分组，如 `(...)`, `{...}`, `[...]`
}
```

### 遍历 TokenStream

```rust,playable
use proc_macro2::TokenStream;
use proc_macro2::{Ident, TokenTree};

fn main() {
    let tokens: TokenStream = quote::quote!(hello + 42);
    
    for tree in tokens {
        match tree {
            TokenTree::Ident(ident) => println!("标识符：{}", ident),
            TokenTree::Punct(punct) => println!("标点：{}", punct),
            TokenTree::Literal(literal) => println!("字面量：{}", literal),
            TokenTree::Group(group) => println!("分组：{}", group.stream()),
        }
    }
}
```

注意：`proc_macro::TokenStream` 在过程宏 crate 中使用，`proc_macro2::TokenStream` 则可用于测试和非过程宏上下文，两者可相互转换。

## 66.3 Ident、Literal、Punct、Group

### Ident（标识符）

代表变量名、函数名、类型名等：

```rust
use proc_macro2::Ident;

let ident = Ident::new("my_func", proc_macro2::Span::call_site());
println!("{}", ident); // my_func
```

### Literal（字面量）

代表字符串、数字、字符等字面量：

```rust
use proc_macro2::Literal;

let lit = Literal::u32_unsuffixed(42);
println!("{}", lit); // 42
```

### Punct（标点符号）

代表单个字符标点，如 `+`, `-`, `,`, `::`, `=>`：

```rust
use proc_macro2::Punct;
use proc_macro2::Spacing;

let plus = Punct::new('+', Spacing::Alone);
println!("{}", plus); // +
```

### Group（分组）

代表用括号包围的 token 组，如 `(...)`, `{...}`, `[...]`：

```rust
use proc_macro2::{Group, Delimiter};

let group = Group::new(Delimiter::Parenthesis, quote::quote!(a, b, c));
println!("{}", group); // (a, b, c)
```

## 66.4 Span（跨度）

每个 token 都关联一个 `Span`，表示源代码中的位置信息，用于错误报告和宏的卫生（hygiene）：

```rust
use proc_macro2::Span;

let span = Span::call_site(); // 当前调用位置
let span = Span::def_site();  // 定义位置
```

## 66.5 TokenStream 与 proc_macro2 的关系

| 类型 | 使用场景 |
|------|---------|
| `proc_macro::TokenStream` | 过程宏 crate 的输入输出，只能在过程宏函数中使用 |
| `proc_macro2::TokenStream` | 可用于测试、非过程宏上下文，功能更完整，可与 `proc_macro::TokenStream` 互转 |

在过程宏中，通常使用 `proc_macro2` 进行 token 流的操作（因为 `proc_macro` 功能较受限），最后再转回 `proc_macro::TokenStream` 输出：

```rust
use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;

#[proc_macro]
pub fn my_macro(input: TokenStream) -> TokenStream {
    let input2: TokenStream2 = input.into(); // 转换为 proc_macro2
    // ... 使用 proc_macro2 处理 ...
    let output2: TokenStream2 = quote::quote!(42);
    output2.into() // 转换回 proc_macro::TokenStream
}
```

## 66.6 练习

### 练习 1：遍历 TokenStream

编写一个函数，接收 `TokenStream`，打印每个 token 的类型和内容。

### 练习 2：构建 TokenStream

使用 `quote!` 宏构建一个 `TokenStream`，表示代码 `fn main() { println!("hello"); }`，并打印出来。

### 练习 3：Ident 与 Span

创建一个 `Ident`，指定不同的 `Span`（`call_site()` 和 `def_site()`），理解跨度的概念。

### 练习 4：Group 嵌套

构建一个嵌套的 `Group`，如 `((1, 2), (3, 4))`，并遍历打印其内部结构。

## 小结

- `TokenStream` 是过程宏的核心数据类型，代表 Rust 代码的标记流
- `TokenTree` 有四种形式：`Ident`、`Punct`、`Literal`、`Group`
- `proc_macro::TokenStream` 用于过程宏输入输出，`proc_macro2::TokenStream` 功能更完整且可用于测试
- `Span` 表示 token 在源码中的位置，用于错误报告和卫生
- `quote!` 宏用于构建 `TokenStream`，`syn` 用于解析

## 参考

- [proc_macro2 crate 文档](https://docs.rs/proc-macro2)
- [quote crate 文档](https://docs.rs/quote)
- [proc_macro crate 文档](https://doc.rust-lang.org/std/macro/index.html) (注：过程宏相关)
- [The Little Book of Rust Macros - TokenStream](https://danielkeep.github.io/tlborm/book/macro-design.html)
