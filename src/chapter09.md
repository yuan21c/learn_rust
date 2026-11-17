# 第九章：泛型、Trait 与生命周期

本章介绍 Rust 三种核心抽象机制：**泛型（Generics）**、**Trait（特征）**和**生命周期（Lifetimes）**。它们让你能够编写适用于多种类型的代码，同时仍然在编译期保持类型安全和内存安全。

## 9.1 泛型

泛型允许你为函数、结构体、枚举和方法定义占位符类型，在编译时根据实际使用的类型进行具体化。这避免了为每种类型重复编写相同逻辑。

### 泛型函数

```rust,playable
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];
    for &item in list.iter() {
        if item > largest {
            largest = item;
        }
    }
    largest
}
```

`<T>` 声明了一个泛型参数 `T`。`T: PartialOrd + Copy` 是**trait bound（特征约束）**，表示 `T` 必须实现 `PartialOrd`（可比较大小）和 `Copy`（可复制）两个 trait。这样 `largest` 函数就可以作用于 `i32`、`char`、`f64` 等任何满足约束的类型。

```rust,playable
fn main() {
    let number_list = vec![34, 50, 25, 100, 65];
    let result = largest(&number_list);
    println!("最大数字是：{}", result);

    let char_list = vec!['y', 'm', 'a', 'q'];
    let result = largest(&char_list);
    println!("最大字符是：{}", result);
}
```

### 泛型结构体

结构体也可以使用泛型：

```rust,playable
struct Point<T> {
    x: T,
    y: T,
}
```

这个 `Point` 可以存储任意类型，但 `x` 和 `y` 必须是同一种类型：

```rust,playable
let integer = Point { x: 5, y: 10 };
let float = Point { x: 1.0, y: 4.0 };
```

如果 `x` 和 `y` 可以是不同类型，可以使用多个泛型参数：

```rust
struct Point<T, U> {
    x: T,
    y: U,
}
```

### 泛型枚举

`Option<T>` 和 `Result<T, E>` 就是标准库中泛型枚举的典型例子：

```rust
enum Option<T> {
    Some(T),
    None,
}

enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

### 在 impl 块中使用泛型

为泛型结构体定义方法时，需要在 `impl` 后面声明泛型参数：

```rust,playable
impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}
```

也可以为特定类型实现方法（如只为 `Point<f32>` 实现）：

```rust,playable
impl Point<f32> {
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}
```

### 泛型的性能

Rust 的泛型使用**单态化（monomorphization）**实现：编译器会为每种实际使用的类型生成一份专门的代码。因此泛型在运行时没有任何性能开销。

## 9.2 Trait：定义共享行为

Trait 告诉 Rust 某个类型拥有哪些功能，可以与其他语言的“接口”类比。你可以为自定义类型实现标准库的 trait，也可以定义自己的 trait。

### 定义 trait

```rust,playable
pub trait Summary {
    fn summarize(&self) -> String;
}
```

### 为类型实现 trait

```rust,playable
struct NewsArticle {
    headline: String,
    location: String,
    author: String,
    content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

struct Tweet {
    username: String,
    content: String,
    reply: bool,
    retweet: bool,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}
```

### 将 trait 作为参数

可以使用 `impl Trait` 语法接受任何实现了该 trait 的类型：

```rust,playable
fn notify(item: &impl Summary) {
    println!("突发新闻：{}", item.summarize());
}
```

也可以使用更明确的 trait bound 语法：

```rust,playable
fn notify2<T: Summary>(item: &T) {
    println!("突发新闻：{}", item.summarize());
}
```

两者在功能上等价，但 trait bound 语法更适合需要多个约束的情况：

```rust,playable
use std::fmt::Display;

fn notify3(item: &(impl Summary + Display)) {}
```

### 多个 trait bound 和 where 子句

当约束过多时，可以使用 `where` 子句让签名更清晰：

```rust,playable
use std::fmt::{Display, Debug};

fn some_function<T, U>(t: T, u: U) -> i32
where
    T: Display + Clone,
    U: Clone + Debug,
{
    0
}
```

### 返回实现了 trait 的类型

可以使用 `impl Trait` 作为返回类型，表示“返回某种实现了该 trait 的具体类型，但不指定是哪一种”：

```rust,playable
fn returns_summarizable() -> impl Summary {
    Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        retweet: false,
    }
}
```

### 默认方法

Trait 可以为方法提供默认实现，具体类型可以选择覆盖：

```rust,playable
pub trait Summary {
    fn summarize(&self) -> String {
        String::from("(阅读更多内容...)")
    }
}
```

### 遍历 trait 实现的限制（孤儿规则）

你只能为**本 crate 定义的类型**实现**本 crate 定义的 trait**，或者为**本 crate 定义的类型**实现**外部 crate 的 trait**。不能为外部类型实现外部 trait（这称为“孤儿规则”）。

例如，你不能为标准库的 `Vec<T>` 实现你自己定义的 `Summary` trait，除非 `Summary` 或 `Vec` 其中之一是你自己定义的。

## 9.3 生命周期与引用有效性

生命周期是 Rust 借用检查器的核心概念，它确保所有的引用都指向有效的数据，不会出现悬垂引用。

### 生命周期标注

生命周期用 `'` 开头，最常用的是 `'a`。当函数接收引用并返回引用时，需要告诉编译器返回值的引用与哪个输入引用的生命周期相关联：

```rust,playable
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
```

`<'a>` 声明了一个生命周期参数 `'a`。`x: &'a str` 和 `y: &'a str` 表示两个输入引用的生命周期至少要活到 `'a`。返回值 `&'a str` 表示返回的引用也与 `'a` 绑定，调用者知道它至少在 `'a` 内是有效的。

### 生命周期省略规则

Rust 编译器遵循三条生命周期省略规则，大多数情况下你不需要手动标注生命周期：

1. 每个引用参数都有自己的生命周期
2. 如果只有一个引用参数，它的生命周期会被赋给所有返回引用
3. 如果有多个引用参数，但其中一个是 `&self` 或 `&mut self`，那么 `self` 的生命周期会被赋给所有返回引用

如果编译器无法通过这些规则推断生命周期，就会要求你手动标注。

### 结构体中的生命周期

如果结构体包含引用，也需要标注生命周期：

```rust,playable
struct ImportantExcerpt<'a> {
    part: &'a str,
}
```

### 静态生命周期

`'static` 是最长的生命周期，表示数据在整个程序运行期间都有效。字符串字面量具有 `'static` 生命周期：

```rust
let s: &'static str = "I have a static lifetime.";
```

## 9.4 练习题

### 练习 1：泛型最大值

编写一个泛型函数 `largest<T>(list: &[T]) -> &T`，返回 slice 中最大的元素的引用。要求 `T` 实现 `PartialOrd` trait（不需要 `Copy`，因为返回的是引用）。

### 练习 2：自定义 trait

定义一个 trait `Printable`，包含一个方法 `print(&self)`，打印对象的描述信息。为 `Point` 结构体和 `Rectangle` 结构体实现这个 trait，并编写一个函数 `print_all(items: &[&dyn Printable])` 遍历打印。

### 练习 3：生命周期标注

编写一个函数 `longest_with_an_announcement<'a, T>(x: &'a str, y: &'a str, ann: T) -> &'a str`，其中 `T` 实现 `Display`。函数先打印公告 `ann`，然后返回 `x` 和 `y` 中较长的字符串引用。

**提示**：函数签名中需要为 `x`、`y` 和返回值标注相同的生命周期 `'a`。
