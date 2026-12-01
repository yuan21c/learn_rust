# 第 J 章：高级Trait模式

> **本章目标**：掌握 Trait 的高级特性，包括关联类型、超 Trait（supertrait）、默认泛型参数，理解它们在实际设计中的应用场景，能编写复杂的 Trait 定义与实现。

---

## 阅读时机

- **建议阅读时机**：阶段2 第032章 Trait 之后
- **前置知识**：第032章 Trait
- **阅读建议**：在完成上述章节后，返回本专题深入理解相关知识点。

## 质量等级

- **等级**：高
- **评估说明**：基于内容深度和代码示例完整性评估


---


Trait 是 Rust 抽象能力的核心。除了基本的方法定义，Trait 还支持更高级的特性，如关联类型、超 Trait 约束和默认泛型参数，使抽象更加灵活和强大。

## 60.1 关联类型（Associated Types）

关联类型允许 Trait 定义一个占位符类型，由实现者在具体实现时确定。这比泛型参数更灵活，因为实现者只需指定一次，调用者无需关心具体类型。

### 基本语法

```rust,playable
pub trait Iterator {
    type Item; // 关联类型
    
    fn next(&mut self) -> Option<Self::Item>;
}
```

### 使用示例

```rust,playable
struct Counter {
    count: u32,
}

impl Counter {
    fn new() -> Counter {
        Counter { count: 0 }
    }
}

impl Iterator for Counter {
    type Item = u32; // 确定关联类型为 u32
    
    fn next(&mut self) -> Option<Self::Item> {
        if self.count < 5 {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}

fn main() {
    let mut counter = Counter::new();
    
    println!("{}", counter.next()); // Some(1)
    println!("{}", counter.next()); // Some(2)
    println!("{}", counter.next()); // Some(3)
    println!("{}", counter.next()); // Some(4)
    println!("{}", counter.next()); // Some(5)
    println!("{}", counter.next()); // None
}
```

### 关联类型 vs 泛型参数

| 特性 | 关联类型 | 泛型参数 |
|------|---------|---------|
| 声明位置 | Trait 内部 | Trait 或方法 |
| 实现者指定 | 每个类型只能指定一次 | 每次使用时可不同 |
| 调用者 | 无需关心 | 必须显式指定或推断 |
| 适用场景 | 一类型对应一种关联类型 | 同一类型可对应多种泛型 |

## 60.2 超 Trait（Supertrait）

超 Trait 要求实现某个 Trait 的类型必须先实现另一个 Trait。这用于表达类型之间的层次关系。

```rust,playable
trait Print {
    fn print(&self);
}

trait PrintDebug: Print { // Print 超 Trait
    fn print_debug(&self);
}

struct Point {
    x: i32,
    y: i32,
}

impl Print for Point {
    fn print(&self) {
        println!("({}, {})", self.x, self.y);
    }
}

impl PrintDebug for Point {
    fn print_debug(&self) {
        println!("Point {{ x: {}, y: {} }}", self.x, self.y);
    }
}

fn print_all<T: PrintDebug>(items: &[T]) {
    for item in items {
        item.print_debug();
    }
}

fn main() {
    let points = [
        Point { x: 1, y: 2 },
        Point { x: 3, y: 4 },
    ];
    
    print_all(&points);
}
```

在上面的例子中，`PrintDebug: Print` 意味着任何实现 `PrintDebug` 的类型必须先实现 `Print`。泛型约束 `T: PrintDebug` 自动隐含 `T: Print`。

## 60.3 默认泛型参数

Trait 或结构体的泛型参数可以指定默认类型，当使用者不指定时使用默认值：

```rust,playable
trait Add<Rhs = Self> {
    type Output;
    
    fn add(self, rhs: Rhs) -> Self::Output;
}

impl Add for i32 {
    type Output = i32;
    
    fn add(self, rhs: i32) -> i32 {
        self + rhs
    }
}

fn main() {
    let a = 5;
    let b = 3;
    println!("{}", a.add(b)); // 8
}
```

这里 `Add` 的泛型参数 `Rhs` 默认为 `Self`，所以 `i32: Add` 时默认 `Rhs = i32`。

### 默认泛型参数示例

```rust,playable
struct Container<T = i32> {
    value: T,
}

impl<T> Container<T> {
    fn new(value: T) -> Self {
        Container { value }
    }
}

fn main() {
    let int_container = Container::new(42); // T = i32
    let str_container = Container::new("hello"); // T = &str
}
```

## 60.4 综合示例：自定义迭代器

```rust,playable
struct Fibonacci {
    current: u32,
    next: u32,
}

impl Iterator for Fibonacci {
    type Item = u32;
    
    fn next(&mut self) -> Option<Self::Item> {
        let current = self.current;
        self.current = self.next;
        self.next = current + self.next;
        
        Some(current)
    }
}

impl Fibonacci {
    fn new() -> Fibonacci {
        Fibonacci { current: 0, next: 1 }
    }
}

fn main() {
    let fib = Fibonacci::new();
    
    for val in fib.take(10) {
        println!("{}", val);
    }
}
```

## 60.5 练习

### 练习 1：自定义迭代器

定义一个 `Counter` 结构体，实现 `Iterator` trait，从 1 计数到 10。

### 练习 2：超 Trait 约束

定义一个 `Draw` trait 和一个 `DrawColored: Draw` 超 Trait，实现 `DrawColored` 的类型必须先实现 `Draw`。

### 练习 3：默认泛型参数

定义一个 `Pair<T = i32>` 结构体，包含两个同类型字段，提供 `new` 方法和 `sum` 方法（仅对数字类型有效）。

## 小结

- 关联类型允许 Trait 定义占位符类型，由实现者确定
- 超 Trait 要求实现者先实现另一个 Trait，表达层次关系
- 默认泛型参数减少了显式类型标注的需要
- 关联类型适合“一类型对应一种关联类型”的场景
- 泛型参数适合“同一类型可对应多种泛型”的场景

## 参考

- [The Rust Programming Language - 高级 Trait](https://doc.rust-lang.org/book/ch19-03-advanced-traits.html)
- [Rust By Example - 关联类型](https://doc.rust-lang.org/rust-by-example/trait/assoc_items.html)
