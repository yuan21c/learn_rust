# 第 032 章：Trait——共享行为与动态分发

## 学习目标

- 解释 Trait 如何描述一组类型共同提供的行为。
- 定义 Trait、为类型实现 Trait，并使用 Trait bound 约束泛型参数。
- 区分 Trait 方法、默认方法、关联类型和 supertrait。
- 说明泛型静态分发与 Trait 对象动态分发的区别。
- 理解 Trait 对象的 dyn compatibility（传统资料称对象安全）的基本边界。

## 1. 从相同操作到共享行为

程序可能需要输出文章、用户或订单的摘要。它们的数据结构不同，但都能提供摘要文本。我们真正需要表达的是：只要一个类型能提供摘要，就可以交给同一段代码处理。

Trait 描述这种共享行为。它规定可调用的方法及其类型签名，但不要求所有实现者采用相同的数据布局或算法。

## 2. 定义 Trait 并实现它

```rust
trait Summary {
    fn summarize(&self) -> String;
}

struct Article {
    title: String,
    author: String,
}

struct User {
    name: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{}，作者：{}", self.title, self.author)
    }
}

impl Summary for User {
    fn summarize(&self) -> String {
        format!("用户：{}", self.name)
    }
}

fn main() {
    let article = Article {
        title: String::from("Rust 类型系统"),
        author: String::from("Alice"),
    };
    let user = User { name: String::from("Bob") };

    println!("{}", article.summarize());
    println!("{}", user.summarize());
}
```

- `trait Summary` 声明行为接口。
- `impl Summary for Article` 表示 Article 实现 Summary。
- `summarize(&self)` 是实现者必须提供的方法。
- 调用者可以使用 Trait 声明的行为，不必知道类型内部如何组织。

## 3. 默认方法与 Trait 约束

### 3.1 默认方法

Trait 可以提供默认实现：

```rust
trait Summary {
    fn title(&self) -> &str;

    fn summarize(&self) -> String {
        format!("摘要：{}", self.title())
    }
}

struct Article {
    title: String,
}

impl Summary for Article {
    fn title(&self) -> &str {
        &self.title
    }
}
```

实现者只需提供 title，就可以使用默认的 summarize；也可以覆盖默认实现。默认方法可以调用同一 Trait 中声明的其他方法。

### 3.2 Trait bound

泛型参数可以通过 Trait bound 限定行为：

```rust
trait Summary {
    fn summarize(&self) -> String;
}

fn print_summary<T: Summary>(value: &T) {
    println!("{}", value.summarize());
}
```

`T: Summary` 表示 T 必须实现 Summary，编译器才能确认 summarize 调用有效。

多个约束可以用 + 连接，复杂约束可以使用 where：

```rust
use std::fmt::Display;

fn print_and_compare<T>(left: &T, right: &T)
where
    T: Summary + Display + PartialEq,
{
    println!("{} {}", left, right);
    println!("{}", left == right);
}
```

### 3.3 impl Trait 语法

参数位置的 `impl Trait` 可以表达 Trait bound：

```rust
fn print_summary(value: &impl Summary) {
    println!("{}", value.summarize());
}
```

它在这里与 `fn print_summary<T: Summary>(value: &T)` 表达相同的基本约束。

返回位置的 `impl Trait` 表示返回某个满足约束的具体类型，但调用者不需要知道它的具体名称：

```rust
fn make_message() -> impl Summary {
    Article {
        title: String::from("类型抽象"),
        author: String::from("unknown"),
    }
}
```

单个返回位置的 impl Trait 对应一个确定的具体返回类型，不表示不同分支可以随意返回不同实现类型。

## 4. 关联类型与泛型参数

Trait 可以通过关联类型描述由实现者选择的类型：

```rust
trait Container {
    type Item;

    fn get(&self) -> Option<&Self::Item>;
}

struct Names {
    values: Vec<String>,
}

impl Container for Names {
    type Item = String;

    fn get(&self) -> Option<&Self::Item> {
        self.values.first()
    }
}
```

对 Names 这个实现，Item 就是 String。关联类型适合“一个实现对应一个主要类型”的情况。

相比之下：

```rust
trait Convert<T> {
    fn convert(&self) -> T;
}
```

同一个类型可以针对不同 T 提供多个 Convert<T> 实现。通常，关联类型表达实现所选择的类型；Trait 泛型参数表达实现关系本身还需要由调用方指定的类型参数。

## 5. Supertrait：依赖另一个 Trait

```rust
use std::fmt::Display;

trait Printable: Display {
    fn print(&self) {
        println!("{}", self);
    }
}
```

`Printable: Display` 表示实现 Printable 的类型也必须实现 Display，因此默认方法可以使用 Display 的格式化能力。

## 6. 静态分发：泛型与 Trait bound

```rust
trait Summary {
    fn summarize(&self) -> String;
}

fn show<T: Summary>(value: &T) {
    println!("{}", value.summarize());
}
```

T 在编译期确定。编译器可以为实际使用的类型生成专门版本，这通常称为静态分发，并与上一章的泛型单态化相关。

特点：
- 编译期知道具体类型。
- 通常有更多内联和类型专属优化机会。
- 泛型参数位置在一次调用中对应确定的具体类型。
- 具体类型实例较多时，可能增加编译时间和代码体积。

## 7. 动态分发：Trait 对象

当运行时才知道具体类型，或需要把不同实现放进同一个集合时，可以使用 Trait 对象：

```rust
trait Summary {
    fn summarize(&self) -> String;
}

struct Article(String);
struct Notice(String);

impl Summary for Article {
    fn summarize(&self) -> String { format!("文章：{}", self.0) }
}

impl Summary for Notice {
    fn summarize(&self) -> String { format!("通知：{}", self.0) }
}

fn main() {
    let items: Vec<Box<dyn Summary>> = vec![
        Box::new(Article(String::from("Rust 泛型"))),
        Box::new(Notice(String::from("今晚维护"))),
    ];

    for item in items {
        println!("{}", item.summarize());
    }
}
```

`dyn Summary` 表示 Trait 对象。每个元素背后可以是不同具体类型，但它们都实现 Summary。

Trait 对象通常通过指向具体值的数据指针和用于动态调用的元数据（常见实现为 vtable 指针）表示。具体指针布局属于实现细节，不应当作 Rust 对所有平台的固定 ABI 承诺。

特点：
- 调用时根据 Trait 对象的动态类型选择实现。
- 通常需要间接调用，内联机会可能受限，但优化器并非永远无法去虚拟化。
- 可以在同一容器中存放不同的 Trait 实现。
- dyn Trait 是动态大小类型，通常通过引用、Box 等指针类型使用。

## 8. 对象安全与 dyn compatibility

不是每个 Trait 都能直接用作 `dyn Trait`。现代 Rust 文档通常称为 **dyn compatibility**，传统资料也称对象安全。

例如：

```rust,compile_fail
trait Factory {
    fn create<T>(&self) -> T;
}

fn use_factory(value: &dyn Factory) {
    // ...
}
```

Factory 含有泛型方法 create<T>。泛型方法针对不同类型参数有不同的实例，不能作为普通 Trait 对象的动态调用入口。

常见限制包括：
- Trait 不能要求 Self: Sized，否则不能作为普通 Trait 对象使用。
- 不能有需要通过 Trait 对象动态调用的泛型方法。
- 不能有返回裸 Self 等无法通过 Trait 对象调用的签名。
- 关联常量和部分复杂关联类型形式也会影响动态兼容性。
- 某些方法可以通过 where Self: Sized 明确排除在 Trait 对象接口之外。

例如：

```rust
trait CloneLike {
    fn clone_like(&self) -> Self
    where
        Self: Sized;
}
```

该方法只能对具体的 Sized 类型调用，不属于 Trait 对象的动态调用接口。若 Trait 其他方法满足要求，该 Trait 仍可能用于 dyn Trait。

对象安全规则较细，遇到复杂 Trait 时应以当前 Rust Reference 的 dyn compatibility 规则为准，不能只凭“是否有泛型”一个条件判断。

## 9. 如何选择静态分发与动态分发

| 考量 | 泛型 / 静态分发 | Trait 对象 / 动态分发 |
|---|---|---|
| 具体类型 | 编译期确定 | 运行时决定 |
| 调用方式 | 通常直接调用 | 通常间接调用 |
| 异构集合 | 需要统一包装类型或枚举 | 可存放不同 Trait 实现 |
| 编译时间与代码体积 | 多实例可能增加成本 | 通常减少泛型实例数量 |
| 优化机会 | 通常更充分 | 受间接调用影响，但不必然明显更慢 |
| 适用例子 | 泛型集合、算法库 | 插件、异构组件、运行时选择实现 |

不要把“静态分发一定快”或“动态分发一定慢”当成无条件结论。实际性能取决于调用频率、数据布局、缓存行为、内联机会和优化结果，应通过基准测试判断。

## 10. 练习

### 练习 1：定义行为 Trait
定义 Area Trait，要求提供 area(&self) -> f64。为矩形和圆形实现它，并编写泛型函数打印面积。

### 练习 2：默认方法
为 Area 添加默认方法，用统一格式输出面积。尝试在某个类型中覆盖默认实现。

### 练习 3：关联类型
定义 IteratorLike Trait，包含关联类型 Item 和返回一个项目的方法。为保存整数的结构体实现它。

### 练习 4：静态与动态分发
分别编写使用 T: Area 的泛型函数和使用 &dyn Area 的函数，让它们处理同一个圆形和矩形，比较签名和调用方式。

### 练习 5：判断动态兼容性
分析下面的 Trait 为什么不能直接作为 dyn Trait，尝试用 where Self: Sized 将不适合动态调用的方法排除：

```rust
trait Build {
    fn build<T>(&self, value: T);
    fn name(&self) -> &str;
}
```

## 小结

- Trait 描述共享行为；具体类型通过 impl Trait for Type 提供实现。
- Trait bound 让泛型代码只接受具备所需行为的类型。
- 默认方法、关联类型和 supertrait 可以组织可复用接口。
- 泛型通常使用静态分发；dyn Trait 允许通过 Trait 对象动态分发。
- 不是所有 Trait 都能作为 Trait 对象；应检查 dyn compatibility。
- 静态和动态分发各有适用场景，性能判断应以实际测量为准。

## 参考

- [The Rust Programming Language：Traits](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [The Rust Programming Language：Trait Objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
- [The Rust Reference：Traits](https://doc.rust-lang.org/reference/items/traits.html)
- [The Rust Reference：Trait objects 与 dyn compatibility](https://doc.rust-lang.org/reference/types/trait-object.html)
