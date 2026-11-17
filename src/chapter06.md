# 第六章：包、Crate 与模块

Rust 的模块系统用于组织代码，控制作用域和私有性。如果你的项目越来越大，模块系统能帮你将代码拆分成多个文件，避免单个文件过于臃肿。

本章主要讲解：包和 Crate、定义模块、路径、use 关键字、将模块分割成多个文件。

## 6.1 包和 Crate

在 Rust 中，**Crate** 是编译的最小单位。一个 Crate 可以生成可执行文件（binary crate）或库（library crate）。

**包（Package）** 是包含 `Cargo.toml` 文件的目录，一个包可以包含一个或多个 Crate。当你运行 `cargo new` 创建项目时，就创建了一个包。

- 根目录下的 `src/main.rs` 是 binary crate 的入口
- 根目录下的 `src/lib.rs` 是 library crate 的入口

## 6.2 定义模块控制作用域与私有性

使用 `mod` 关键字定义模块。模块可以嵌套，形成模块树。默认情况下，模块中的项是**私有**的，只能在当前模块及其子模块中访问。如果想让其他模块访问，需要使用 `pub` 关键字将其设为公有。

```rust,playable
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
        fn seat_at_table() {} // 私有，只在 hosting 模块内可见
    }

    pub mod serving {
        fn take_order() {}
        fn serve_order() {}
        fn take_payment() {}
    }
}

fn main() {
    crate::front_of_house::hosting::add_to_waitlist();
    front_of_house::hosting::add_to_waitlist();
}
```

### 私有性规则

Rust 的私有性规则是：**子模块可以访问其祖先模块中的私有项，但祖先模块不能访问子模块的私有项。**

换句话说，一个模块中的项对其子孙模块是可见的，但对其父模块和兄弟模块不可见（除非用 `pub`）。

## 6.3 路径用于引用模块树中的项

路径用于在模块树中定位某个项。有两种形式：

### 绝对路径

从 crate 根开始，使用 `crate` 关键字：

```rust
crate::front_of_house::hosting::add_to_waitlist()
```

### 相对路径

从当前模块开始，使用 `self`、`super` 或模块名：

```rust
use crate::front_of_house::hosting::add_to_waitlist;
// 在当前模块中可以直接调用
add_to_waitlist();
```

## 6.4 use 关键字将名称引入作用域

`use` 关键字可以将某个路径引入当前作用域，避免每次都写完整的路径：

```rust,playable
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

use crate::front_of_house::hosting::add_to_waitlist;

fn main() {
    add_to_waitlist(); // 直接调用，不需要写完整路径
}
```

### 习惯用法

- 对于函数，使用 `use` 引入函数的父模块，然后调用时写函数名：
  ```rust
  use crate::front_of_house::hosting;
  hosting::add_to_waitlist();
  ```
- 对于结构体、枚举等，通常直接引入类型本身：
  ```rust
  use std::collections::HashMap;
  ```

### 使用 `as` 重命名

如果引入的名字与现有名字冲突，可以使用 `as` 重命名：

```rust
use std::io::Result as IoResult;
```

### 使用 `pub use` 重导出

`pub use` 可以将一个名称重新导出，让外部代码也能通过当前模块访问：

```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

pub use crate::front_of_house::hosting;

// 外部代码可以使用 hosting::add_to_waitlist()
```

## 6.5 将模块分割成多个文件

当模块变大时，可以将其移到单独的文件中。

### 将模块移到单独文件

假设你有 `front_of_house` 模块，可以创建 `src/front_of_house.rs` 文件，将模块内容移入：

```rust
// src/front_of_house.rs
pub mod hosting {
    pub fn add_to_waitlist() {}
    fn seat_at_table() {}
}
```

然后在 `src/main.rs` 中声明：

```rust
mod front_of_house;

// 现在可以使用 front_of_house::hosting::add_to_waitlist()
```

### 将子模块移到子目录

如果 `front_of_house` 下面还有子模块，可以创建目录 `src/front_of_house/`，并在其中放置 `mod.rs` 文件：

```
src/
├── main.rs
└── front_of_house/
    ├── mod.rs          # front_of_house 模块的定义
    ├── hosting.rs      # hosting 子模块
    └── serving.rs      # serving 子模块
```

`src/front_of_house/mod.rs` 的内容：

```rust
pub mod hosting;
pub mod serving;
```

`src/front_of_house/hosting.rs` 的内容：

```rust
pub fn add_to_waitlist() {}
fn seat_at_table() {}
```

## 6.6 练习题

### 练习 1：模块私有性

创建一个包含两个模块的程序：`restaurant` 和 `front_of_house`。在 `front_of_house` 中定义一个公有函数 `add_to_waitlist()` 和一个私有函数 `seat_at_table()`。在 `main` 函数中调用公有函数，观察私有函数无法从外部访问。

### 练习 2：use 导入路径

在 `src/main.rs` 中使用 `use` 导入 `front_of_house::hosting::add_to_waitlist`，然后在 `main` 中直接调用 `add_to_waitlist()`，不需要写完整路径。

### 练习 3：多文件模块

将 `front_of_house` 模块拆分到单独的文件 `src/front_of_house.rs` 中，确保程序仍能正常编译和运行。

**提示**：在 `src/main.rs` 中使用 `mod front_of_house;` 声明模块，然后将模块内容写入 `src/front_of_house.rs`。
