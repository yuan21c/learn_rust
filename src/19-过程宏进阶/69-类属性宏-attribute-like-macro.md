# 第 69 章 章：类属性宏（Attribute-like macro）

&gt; **本章目标**：理解类属性宏的概念与用法，掌握 `#[proc_macro_attribute]` 的定义方式，理解属性宏接收两个参数（属性参数和被标记项）的机制，能编写类属性宏来修改函数、结构体等项的行为。

类属性宏（Attribute-like macro）使用 `#[proc_macro_attribute]` 标记，语法形式为 `#[attr_name]`，可以附加在函数、结构体、枚举等项上。它接收两个 `TokenStream` 参数：第一个是属性本身的参数（括号内的内容），第二个是被标记项的完整定义。

## 69.1 类属性宏的基本结构

```rust,playable
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn, AttributeArgs, NestedMeta, Meta};

#[proc_macro_attribute]
pub fn log_calls(args: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(args as AttributeArgs);
    let input = parse_macro_input!(item as ItemFn);
    
    // 解析属性参数（例如 #[log_calls(level = "info")]）
    let mut level = String::from("debug");
    for arg in args {
        if let NestedMeta::Meta(Meta::NameValue(name_value)) = arg {
            if name_value.path.is_ident("level") {
                if let syn::Lit::Str(s) = name_value.lit {
                    level = s.value();
                }
            }
        }
    }
    
    let fn_name = &input.sig.ident;
    let fn_block = &input.block;
    
    let expanded = quote! {
        #input
        
        // 原函数已定义，这里可以添加包装逻辑
        // 但属性宏通常直接修改 input 并返回
    };
    
    expanded.into()
}
```

### 使用

```rust
use my_proc_macro::log_calls;

#[log_calls(level = "info")]
fn my_function() {
    println!("函数体");
}
```

## 69.2 类属性宏的两个参数

| 参数 | 类型 | 含义 |
|------|------|------|
| `args` | `TokenStream` | 属性括号内的内容，如 `#[my_attr(arg1, arg2)]` 中的 `arg1, arg2` |
| `item` | `TokenStream` | 被标记项的完整定义，如整个函数或结构体 |

### 解析属性参数

属性参数可以使用 `syn::parse_macro_input!(args as AttributeArgs)` 解析为属性参数列表，每个参数是 `NestedMeta` 枚举：

```rust
use syn::{AttributeArgs, NestedMeta, Meta};

let args = parse_macro_input!(args as AttributeArgs);
for arg in args {
    match arg {
        NestedMeta::Meta(Meta::Path(path)) => {
            // 简单标志，如 #[my_attr(flag)]
        }
        NestedMeta::Meta(Meta::NameValue(nv)) => {
            // 键值对，如 #[my_attr(level = "info")]
        }
        NestedMeta::Lit(lit) => {
            // 字面量，如 #[my_attr(42)]
        }
    }
}
```

## 69.3 完整示例：执行时间记录宏

编写一个 `#[time_it]` 宏，记录函数的执行时间：

```rust,playable
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn, Block, Signature};

#[proc_macro_attribute]
pub fn time_it(_args: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);
    let sig = &input.sig;
    let block = &input.block;
    let fn_name = &sig.ident;
    
    // 构造包装后的函数：在原函数前后记录时间
    let expanded = quote! {
        #sig {
            let start = std::time::Instant::now();
            let result = (|| #block)();
            let duration = start.elapsed();
            eprintln!("函数 {} 耗时：{:?}", stringify!(#fn_name), duration);
            result
        }
    };
    
    TokenStream::from(expanded)
}
```

### 使用

```rust
use my_proc_macro::time_it;

#[time_it]
fn slow_function() {
    std::thread::sleep(std::time::Duration::from_millis(100));
    println!("慢函数执行中");
}

fn main() {
    slow_function();
}
```

## 69.4 修改被标记项的限制

类属性宏可以：
1. **修改**被标记项的定义（如添加参数、修改函数体）
2. **生成**额外的代码（如辅助函数、impl 块）
3. **返回修改后的项**作为输出

但不能：
1. 删除被标记项（必须返回包含原项的有效代码）
2. 跨模块访问不可见的项

## 69.5 类属性宏 vs 派生宏 vs 函数式宏

| 宏类型 | 语法 | 作用对象 | 参数 |
|--------|------|---------|------|
| 函数式宏 | `macro_name!(...)` | 表达式位置 | 宏调用时的 token |
| 派生宏 | `#[derive(Trait)]` | 结构体/枚举 | 被标记项的定义 |
| 类属性宏 | `#[attr_name]` | 函数、结构体等任意项 | 属性参数 + 被标记项的定义 |

## 69.6 练习

### 练习 1：简单日志宏

编写一个 `#[log_entry_exit]` 类属性宏，在函数入口和退出时打印日志。

### 练习 2：带参数的属性宏

编写一个 `#[repeat(n = 3)]` 宏，使被标记函数执行 n 次。

### 练习 3：修改函数可见性

编写一个 `#[pub_fn]` 宏，将被标记的私有函数改为公开（或添加 `pub` 修饰符）。

### 练习 4：条件编译属性

编写一个 `#[cfg_debug]` 宏，只在调试模式下保留函数，发布模式下生成空函数。

## 小结

- 类属性宏使用 `#[proc_macro_attribute]` 标记
- 接收两个参数：属性参数（`args`）和被标记项（`item`）
- 可修改被标记项并返回，也可生成额外代码
- `syn::AttributeArgs` 用于解析属性参数
- 常用于为函数添加日志、计时、重试等横切关注点逻辑

## 参考

- [The Little Book of Rust Macros - Attribute Macros](https://danielkeep.github.io/tlborm/book/proc-macros/attr.html)
- [syn crate 文档 - ItemFn](https://docs.rs/syn/latest/syn/struct.ItemFn.html)
- [proc_macro crate 文档](https://doc.rust-lang.org/std/macro/index.html)
