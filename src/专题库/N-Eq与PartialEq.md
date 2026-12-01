# 第 N 章：Eq与PartialEq

> **本章目标**：理解 `Eq` 和 `PartialEq` trait 的区别与关系，掌握 `#[derive(PartialEq, Eq)]` 的使用，理解浮点数类型为什么不实现 `Eq`，能正确为自定义类型实现或推导相等性比较。

---

## 阅读时机

- **建议阅读时机**：阶段2 第032章 Trait 之后
- **前置知识**：第032章 Trait
- **阅读建议**：在完成上述章节后，返回本专题深入理解相关知识点。

## 质量等级

- **等级**：高
- **评估说明**：基于内容深度和代码示例完整性评估


---


`Eq` 和 `PartialEq` 是 Rust 中用于相等性比较的两个核心 trait。理解它们的区别对于正确地在自定义类型上实现相等比较非常重要。

## 132.1 PartialEq：部分相等

`PartialEq` trait 定义了 `eq` 和 `ne` 方法，用于判断两个值是否相等。它适用于**可能无法比较所有值的情况**，例如浮点数的 `NaN`（非数字）与任何值（包括它自己）都不相等。

```rust
pub trait PartialEq<Rhs: ?Sized = Self> {
    fn eq(&self, other: &Rhs) -> bool;
    fn ne(&self, other: &Rhs) -> bool { !self.eq(other) }
}
```

### 使用 `==` 和 `!=`

`==` 和 `!=` 运算符底层调用 `PartialEq::eq` 和 `PartialEq::ne`：

```rust,playable
fn main() {
    let a = 5;
    let b = 5;
    println!("{}", a == b);  // true，调用 PartialEq::eq
    println!("{}", a != b);  // false，调用 PartialEq::ne
}
```

### 浮点数与 PartialEq

`f32` 和 `f64` 实现了 `PartialEq` 但**不实现** `Eq`，因为 `NaN` 与自身不相等：

```rust,playable
fn main() {
    let x = f64::NAN;
    println!("{}", x == x);  // false，NaN 不等于自身
}
```

## 132.2 Eq：等价关系

`Eq` 是 `PartialEq` 的子 trait，表示**等价关系**：自反性、对称性、传递性。实现 `Eq` 的类型保证 `x == x` 始终为 `true`。

```rust
pub trait Eq: PartialEq<Self> {}
```

`Eq` 没有任何方法，它只是一个标记 trait，告诉编译器和其他程序员：这个类型的相等比较是一个等价关系。

### 哪些类型实现了 Eq？

- 所有整数类型（`i32`、`u64` 等）
- `bool`、`char`
- `String`、`&str`
- `Vec<T>`（当 `T: Eq` 时）
- `Option<T>`（当 `T: Eq` 时）
- `Result<T, E>`（当 `T: Eq` 且 `E: Eq` 时）
- 元组、数组（当元素类型 `Eq` 时）

### 哪些类型不实现 Eq？

- `f32`、`f64`（因为 `NaN`）
- 包含浮点数字段的结构体（除非手动实现并文档化）

## 132.3 使用 #[derive] 自动实现

Rust 可以通过 `#[derive]` 自动为结构体和枚举实现 `PartialEq` 和 `Eq`：

```rust,playable
#[derive(Debug, PartialEq, Eq)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug, PartialEq, Eq)]
enum Color {
    Red,
    Green,
    Blue,
}

fn main() {
    let p1 = Point { x: 1, y: 2 };
    let p2 = Point { x: 1, y: 2 };
    let p3 = Point { x: 3, y: 4 };
    
    println!("{}", p1 == p2); // true
    println!("{}", p1 == p3); // false
    
    let c1 = Color::Red;
    let c2 = Color::Red;
    println!("{}", c1 == c2); // true
}
```

### derive 的规则

- 结构体：所有字段都必须实现 `PartialEq`（或 `Eq`）才能推导
- 枚举：所有变体都必须实现 `PartialEq`（或 `Eq`）才能推导
- 如果某个字段不实现 `Eq`（如 `f64`），则不能推导 `Eq`，只能推导 `PartialEq`

## 132.4 手动实现 PartialEq 和 Eq

当 `#[derive]` 无法满足需求时（例如要自定义相等比较逻辑，或字段包含浮点数），可以手动实现：

```rust,playable
use std::cmp::Ordering;

#[derive(Debug)]
struct Point {
    x: f64,
    y: f64,
}

impl PartialEq for Point {
    fn eq(&self, other: &Self) -> bool {
        // 对浮点数使用近似相等，避免 NaN 问题
        (self.x - other.x).abs() < f64::EPSILON
            && (self.y - other.y).abs() < f64::EPSILON
    }
}

// Point 包含 f64 字段，不实现 Eq（因为浮点数不满足自反性）
// 如果确定满足等价关系，可以手动实现 Eq：
// impl Eq for Point {}
```

## 132.5 PartialEq 与 Eq 的对比

| 特性 | PartialEq | Eq |
|------|-----------|----|
| 是否有方法 | 有（`eq`、`ne`） | 无（标记 trait） |
| 是否自反 | 不一定（`NaN != NaN`） | 是（`x == x` 始终为 true） |
| 是否对称 | 是 | 是 |
| 是否传递 | 是 | 是 |
| 可被 derive | 是 | 是（需所有字段 Eq） |
| 浮点数 | `f32`/`f64` 实现 | `f32`/`f64` 不实现 |

## 132.6 何时实现 Eq

只有当类型满足以下条件时才实现 `Eq`：

1. **自反性**：`x == x` 始终为 `true`
2. **对称性**：`x == y` 当且仅当 `y == x`
3. **传递性**：如果 `x == y` 且 `y == z`，则 `x == z`

如果类型包含浮点数或其他无法保证自反性的字段，**不应**实现 `Eq`，只应实现 `PartialEq`。

## 132.7 练习

### 练习 1：derive PartialEq 和 Eq

定义一个 `Person` 结构体，包含 `name: String` 和 `age: u32` 字段，使用 `#[derive(PartialEq, Eq)]` 自动实现相等比较。创建两个相同的人和两个不同的人，验证 `==` 的结果。

### 练习 2：浮点数不等于自身

编写一个程序，定义 `let x = f64::NAN;`，打印 `x == x` 的结果，理解为什么浮点数不实现 `Eq`。

### 练习 3：手动实现 PartialEq

定义一个包含 `f64` 字段的 `Point` 结构体，手动实现 `PartialEq`，使用近似相等（`abs_diff < EPSILON`）来比较两个点是否相等。不实现 `Eq`。

### 练习 4：Enum 相等比较

定义一个枚举 `Shape { Circle(f64), Rectangle(f64, f64) }`，使用 `#[derive(PartialEq, Eq)]`，验证不同变体不相等，同变体且字段相同的情况相等。

## 小结

- `PartialEq` 定义 `eq`/`ne` 方法，适用于部分相等（如浮点数包含 `NaN`）
- `Eq` 是 `PartialEq` 的子 trait，表示满足等价关系（自反、对称、传递），没有方法
- `f32`/`f64` 实现 `PartialEq` 但不实现 `Eq`（因为 `NaN != NaN`）
- `#[derive(PartialEq, Eq)]` 可自动为结构体和枚举实现相等比较
- 所有字段都必须实现 `Eq` 才能推导 `Eq`
- 函数参数和泛型约束中常用 `T: PartialEq` 或 `T: Eq` 来要求类型可比较

## 参考

- [Rust 标准库文档 - PartialEq](https://doc.rust-lang.org/std/cmp/trait.PartialEq.html)
- [Rust 标准库文档 - Eq](https://doc.rust-lang.org/std/cmp/trait.Eq.html)
- [The Rust Programming Language - 可推导的 Trait](https://doc.rust-lang.org/book/appendix-03-derivable-traits.html)
