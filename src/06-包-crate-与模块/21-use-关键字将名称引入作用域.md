# 第 21 章：use 关键字将名称引入作用域

&gt; **本章目标**：掌握 `use` 关键字的使用方式，理解如何将模块中的项引入当前作用域，掌握 `pub use` 的重导出机制，了解引入路径的惯用约定，避免名称冲突。

`use` 关键字允许将模块中的项引入当前作用域，避免每次使用都写完整路径。配合 `pub` 可以重导出项，使其成为包的公共 API 一部分。

## 21.1 基本用法

```rust,playable
use std::collections::HashMap;

fn main() {
    let mut map = HashMap::new();
    map.insert(1, 2);
    println!("{:?}", map);
}
```

上面的代码将 `HashMap` 从 `std::collections` 模块引入当前作用域，之后可以直接使用 `HashMap` 而无需写全路径。

## 21.2 引入路径的惯用约定

Rust 社区有明确的 `use` 路径引用惯例，遵循这些约定能让代码更易读：

### 为函数调用使用父模块路径

引入函数的**父模块**，调用时使用 `模块名::函数名()`：

```rust,playable
use std::fmt;
use std::io;

fn main() {
    fmt::format!("hello");
    io::stdin();
}
```

这样调用时读起来像自然语言，且清楚函数来自哪个模块。

### 为结构体、枚举等使用完整路径

直接引入类型本身：

```rust,playable
use std::collections::HashMap;

fn main() {
    let mut map = HashMap::new();
}
```

### 惯例对比

| 项类型 | 推荐 `use` 路径 | 调用方式 |
|--------|----------------|---------|
| 函数 | `use std::io;` | `io::stdin()` |
| 结构体/枚举 | `use std::collections::HashMap;` | `HashMap::new()` |
| trait | `use std::fmt::Display;` | `impl Display for ...` |

## 21.3 使用 `as` 重命名

如果引入的名称与现有名称冲突，或者名称过长，可以使用 `as` 重命名：

```rust,playable
use std::fmt::Result;
use std::io::Result as IoResult;

fn function1() -> Result {
    // ...
}

fn function2() -> IoResult {
    // ...
}
```

## 21.4 重导出：pub use

当你想让外部代码能够通过你的包路径访问某个内部私有模块中的公有项时，可以使用 `pub use` 进行重导出（re-export）：

```rust,playable
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

pub use crate::front_of_house::hosting::add_to_waitlist;
```

这样外部代码可以直接调用 `my_package::add_to_waitlist()`，而不需要知道内部模块结构。

重导出的好处：
1. **隐藏内部结构**：外部调用者不需要知道模块的嵌套层级
2. **稳定公共 API**：即使内部模块重组，只要保持 `pub use` 路径不变，外部代码就不受影响
3. **合并多个模块的导出**：可以将多个子模块的公有项统一导出到包的根路径

## 21.5 使用外部 crate 的项

在 `Cargo.toml` 中添加依赖后，可以在代码中使用 `use` 导入外部 crate 的项：

```toml
# Cargo.toml
[dependencies]
rand = "0.8"
```

```rust,playable
use rand::Rng;

fn main() {
    let secret_number = rand::thread_rng().gen_range(1..=100);
    println!("随机数：{}", secret_number);
}
```

## 21.6 练习

### 练习 1：引入标准库集合

编写一个程序，使用 `use std::collections::HashMap;` 引入 HashMap，插入几个键值对并打印，验证直接使用类型名是否正常。

### 练习 2：函数的父模块导入

编写一个程序，分别尝试两种方式调用标准库函数：
1. `use std::io;` 然后 `io::stdin()`
2. `use std::io::stdin;` 然后 `stdin()`

观察哪种方式更符合 Rust 惯例，并说明理由。

### 练习 3：重导出

创建一个包，内部定义一个私有模块 `internal`，其中包含公有函数 `internal_fn`。使用 `pub use` 将 `internal_fn` 重导出，在另一个文件或集成测试中通过包名直接调用。

### 练习 4：名称冲突解决

同时引入两个同名但来自不同模块的类型（如 `std::io::Result` 和 `std::fmt::Result`），使用 `as` 为其中一个重命名，确保两个都能正常使用。

## 小结

- `use` 将模块中的项引入当前作用域，避免重复书写长路径
- 函数建议引入父模块路径，结构体/枚举建议引入完整路径
- `as` 可用于重命名引入的项，解决名称冲突
- `pub use` 可重导出项，隐藏内部模块结构，稳定公共 API
- 外部 crate 的项需先在 `Cargo.toml` 中添加依赖，再用 `use` 导入

## 参考

- [The Rust Programming Language - 将路径引入作用域的 use 关键字](https://doc.rust-lang.org/book/ch07-05-bringing-paths-into-scope-with-the-use-keyword.html)
- [Rust By Example - use 绑定](https://doc.rust-lang.org/rust-by-example/mod/use.html)
