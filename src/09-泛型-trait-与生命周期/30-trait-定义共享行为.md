# 第 30 章 章：Trait：定义共享行为

&gt; **本章目标**：理解 Trait 的概念与作用，掌握 trait 的定义、为类型实现 trait、将 trait 作为参数、trait bound 与 where 子句、返回实现了 trait 的类型、默认方法、孤儿规则，能设计和使用 trait 来定义共享行为。

Trait 告诉 Rust 某个类型拥有哪些功能，可以与其他语言的“接口”类比。你可以为自定义类型实现标准库的 trait，也可以定义自己的 trait。

## 26.1 定义 trait

```rust,playable
pub trait Summary {
    fn summarize(&self) -> String;
}
```

trait 定义了一组方法签名，具体的类型可以选择实现这些方法。

## 26.2 为类型实现 trait

```rust,playable
pub trait Summary {
    fn summarize(&self) -> String;
}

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

fn main() {
    let article = NewsArticle {
        headline: String::from("企鹅队夺冠"),
        location: String::from("北京"),
        author: String::from("体育记者"),
        content: String::from("企鹅队在最后一刻反超，夺得冠军。"),
    };
    println!("{}", article.summarize());

    let tweet = Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        retweet: false,
    };
    println!("{}", tweet.summarize());
}
```

输出：

```
企鹅队夺冠, by 体育记者 (北京)
horse_ebooks: of course, as you probably already know, people
```

## 26.3 将 trait 作为参数

可以使用 `impl Trait` 语法接受任何实现了该 trait 的类型：

```rust,playable
pub trait Summary {
    fn summarize(&self) -> String;
}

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

## 26.4 多个 trait bound 和 where 子句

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

## 26.5 返回实现了 trait 的类型

可以使用 `impl Trait` 作为返回类型，表示“返回某种实现了该 trait 的具体类型，但不指定是哪一种”：

```rust,playable
pub trait Summary {
    fn summarize(&self) -> String;
}

struct Tweet {
    username: String,
    content: String,
}

fn returns_summarizable() -> impl Summary {
    Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
    }
}
```

这在你不想暴露具体返回类型时很有用，例如在闭包、迭代器适配器等场景中。

## 26.6 默认方法

Trait 可以为方法提供默认实现，具体类型可以选择覆盖：

```rust,playable
pub trait Summary {
    fn summarize(&self) -> String {
        String::from("(阅读更多内容...)")
    }
}
```

如果某个类型实现了 `Summary` 但不实现 `summarize` 方法，就会使用默认实现。具体类型也可以选择覆盖默认实现。

在默认方法中调用同一 trait 的其他方法：

```rust,playable
pub trait Summary {
    fn summarize_author(&self) -> String;

    fn summarize(&self) -> String {
        format!("(阅读更多内容来自 {}...)", self.summarize_author())
    }
}
```

## 26.7 遍历 trait 实现的限制（孤儿规则）

你只能为**本 crate 定义的类型**实现**本 crate 定义的 trait**，或者为**本 crate 定义的类型**实现**外部 crate 的 trait**。不能为外部类型实现外部 trait（这称为“孤儿规则”）。

例如，你不能为标准库的 `Vec<T>` 实现你自己定义的 `Summary` trait，除非 `Summary` 或 `Vec` 其中之一是你自己定义的。

### 孤儿规则的合理性

孤儿规则确保了程序的安全性：如果允许为外部类型实现外部 trait，两个不同的 crate 可能为同一类型实现同一 trait，导致编译器无法确定应该使用哪个实现，破坏连贯性（coherence）。

## 26.8 练习

### 练习 1：自定义 trait

定义一个 trait `Printable`，包含一个方法 `print(&self)`，打印对象的描述信息。为 `Point` 结构体和 `Rectangle` 结构体实现这个 trait，并编写一个函数 `print_all(items: &[&dyn Printable])` 遍历打印。

### 练习 2：trait 作为参数

编写一个函数 `notify<T: Summary>(item: &T)`，接受任何实现了 `Summary` trait 的类型并打印其摘要。分别传入 `NewsArticle` 和 `Tweet` 实例测试。

### 练习 3：默认方法与覆盖

定义一个 trait，提供一个默认方法。为一个类型实现该 trait 但不覆盖默认方法，验证使用默认实现；再为另一个类型实现并覆盖默认方法，验证覆盖后的行为。

## 小结

- Trait 定义了一组方法签名，类型可以实现这些方法
- `impl Trait for 类型` 为具体类型实现 trait
- `impl Trait` 参数语法和 trait bound 语法 `T: Trait` 功能等价
- 多个约束可用 `+` 连接，或使用 `where` 子句
- `impl Trait` 作为返回类型可隐藏具体返回类型
- Trait 可提供默认方法，具体类型可选择覆盖
- 孤儿规则限制了 trait 实现的组合，保证连贯性

## 参考

- [The Rust Programming Language - Trait：定义共享行为](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [Rust By Example - Trait](https://doc.rust-lang.org/rust-by-example/trait.html)
- [The Rust Programming Language - 将 Trait 作为参数](https://doc.rust-lang.org/book/ch10-02-traits.html#traits-as-parameters)
