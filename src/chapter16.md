# 第十七章：高级特性

本章介绍 Rust 的几个高级特性：**不安全 Rust**、**高级 Trait**、**高级类型**、**高级函数与闭包**和**声明式宏**。这些特性让你能够编写更灵活、更强大的代码，但也需要更谨慎地使用。

## 17.1 不安全 Rust：五种兵器与 unsafe 块

Rust 大部分时候都在编译期保证内存安全，但某些操作编译器无法验证，需要显式使用 `unsafe` 告诉编译器“我知道我在做什么”。

`unsafe` 有五种“兵器”（操作）：

1. **解引用裸指针**（`*const T`、`*mut T`）
2. **调用不安全函数或方法**
3. **访问或修改可变静态变量**
4. **实现不安全 trait**
5. **访问 union 的字段**

```rust,playable
fn main() {
    let mut num = 5;

    let r1 = &num as *const i32;
    let r2 = &mut num as *mut i32;

    unsafe {
        println!("r1 是：{}", *r1);
        println!("r2 是：{}", *r2);
    }
}
```

### 什么时候使用 unsafe

- 操作裸指针
- 调用 C 语言函数（FFI）
- 实现某些不安全 trait（如 `Send`、`Sync`）
- 访问修改静态变量

`unsafe` 不会关闭借用检查器，它只是允许执行上述五种操作。你仍然需要确保代码的正确性。

## 17.2 内联汇编

Rust 支持使用 `asm!` 宏嵌入汇编代码（需要 nightly 工具链或特定功能门禁）。内联汇编用于需要直接控制 CPU 的场景，如操作系统开发、性能关键代码等。

```rust,playable
// 需要 #![feature(asm)] 和 nightly 工具链
unsafe {
    asm!("nop");
}
```

由于内联汇编语法随 Rust 版本变化较快，且需要 nightly 工具链，这里仅做简要介绍。

## 17.3 高级 Trait

### 关联类型（Associated Types）

关联类型允许 trait 定义占位符类型，由实现者指定具体类型：

```rust,playable
trait Container {
    type Item;
    fn get(&self) -> Self::Item;
}

struct BoxContainer(i32);

impl Container for BoxContainer {
    type Item = i32;
    fn get(&self) -> i32 {
        self.0
    }
}

fn main() {
    let box_container = BoxContainer(42);
    println!("箱子里的值：{}", box_container.get());
}
```

### 超 Trait（Supertraits）

超 trait 要求实现某个 trait 的类型必须先实现另一个 trait：

```rust,playable
trait Animal {
    fn make_sound(&self);
}

trait Person: Animal {
    fn name(&self) -> &str;
}

struct ChinesePerson;

impl Animal for ChinesePerson {
    fn make_sound(&self) {
        println!("说话");
    }
}

impl Person for ChinesePerson {
    fn name(&self) -> &str {
        "张三"
    }
}
```

`Person: Animal` 表示实现 `Person` 的类型必须先实现 `Animal`。

### 默认泛型参数

trait 可以为泛型参数提供默认类型：

```rust,playable
trait Add<Rhs = Self> {
    fn add(&self, rhs: Rhs) -> Self;
}
```

## 17.4 高级类型

### 不可为空的类型（Never Type `!`）

`!` 表示永远不会返回的类型，例如 `panic!` 返回 `!`。它可以强制类型推断：

```rust
let x: ! = panic!("这个永远不会执行");
```

### 动态大小类型（DST, Dynamically Sized Types）

如 `str` 和 `[T]` 是 DST，它们的大小在编译时未知，只能通过指针（如 `&str`、`&[T]`、`Box<str>`）使用。

### Newtype 模式

用元组结构体包装一个类型，以在编译期区分不同含义的值：

```rust,playable
struct Millimeters(u32);
struct Meters(u32);
```

这样 `Millimeters` 和 `Meters` 是不同的类型，不会被误混用。

### 类型别名

使用 `type` 创建类型别名：

```rust
type Kilometers = i32;
```

类型别名不创建新类型，只是给现有类型起了一个新名字。

## 17.5 高级函数与闭包

### 函数指针

函数指针类型是 `fn`（小写），与闭包不同：

```rust,playable
fn add_one(x: i32) -> i32 {
    x + 1
}

fn do_twice(f: fn(i32) -> i32, arg: i32) -> i32 {
    f(arg) + f(arg)
}

fn main() {
    let answer = do_twice(add_one, 5);
    println!("do_twice 结果：{}", answer); // 输出 12
}
```

### 返回闭包

闭包的类型是编译器生成的匿名类型，不能直接作为返回类型。需要使用 `Box<dyn Fn(...)>`：

```rust,playable
fn factory() -> Box<dyn Fn(i32) -> i32> {
    let num = 5;
    Box::new(move |x| x + num)
}

fn main() {
    let f = factory();
    println!("工厂闭包结果：{}", f(10)); // 输出 15
}
```

## 17.6 声明式宏 macro_rules!

宏是元编程的一种形式，可以在编译时生成代码。`macro_rules!` 是声明式宏，通过模式匹配来定义宏。

```rust,playable
macro_rules! say_hello {
    () => {
        println!("Hello!");
    };
    ($name:expr) => {
        println!("Hello, {}!", $name);
    };
}

fn main() {
    say_hello!();
    say_hello!("Rust");
}
```

### 宏的优势

- 可以接受可变数量的参数
- 在调用点展开，可以访问调用者的作用域
- 可以生成重复的代码结构

### 常见的宏

Rust 标准库中常见的声明式宏包括 `println!`、`vec!`、`assert!` 等。

## 17.7 练习题

### 练习 1：实现自定义 trait

定义一个 trait `Speakable`，包含方法 `speak(&self) -> String`。为 `Dog` 和 `Cat` 结构体实现这个 trait，并编写一个函数 `let_it_speak(item: &impl Speakable)` 来调用 `speak` 方法。

### 练习 2：关联类型

定义一个 trait `IteratorLike`，包含关联类型 `Item` 和方法 `next(&mut self) -> Option<Self::Item>`。为一个简单的计数器结构体实现这个 trait。

### 练习 3：超 Trait

定义 trait `Shape`（包含方法 `area(&self) -> f64`）和 trait `NamedShape: Shape`（额外包含方法 `name(&self) -> &str`）。为 `Circle` 和 `Rectangle` 实现 `NamedShape`。

### 练习 4：声明式宏

编写一个宏 `vector_create!`，接受任意数量的表达式并生成一个 `vec!` 调用：

```rust
let v = vector_create![1, 2, 3]; // 等价于 vec![1, 2, 3]
```
