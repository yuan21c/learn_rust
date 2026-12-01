# 第 L 章：Move语义深度

> **本章目标**：理解 Rust 的 move 语义、Copy trait 和 Clone trait 的区别与关系，掌握何时发生所有权移动、何时发生位拷贝，掌握 `#[derive(Copy, Clone)]` 的使用条件，能正确选择和实现类型的复制语义。

---

## 阅读时机

- **建议阅读时机**：阶段0 第003章 所有权与移动语义 之后
- **前置知识**：第003章 所有权与移动语义
- **阅读建议**：在完成上述章节后，返回本专题深入理解相关知识点。

## 质量等级

- **等级**：高
- **评估说明**：基于内容深度和代码示例完整性评估


---


Rust 的所有权系统决定了值在变量间如何转移。`move`、`Copy` 和 `Clone` 是三个核心概念，理解它们的区别对于编写正确的 Rust 代码至关重要。

## 135.1 Move 语义：默认的所有权转移

Rust 中大多数类型默认使用**move 语义**：当你将一个变量赋值给另一个变量或传递给函数时，所有权会移动，原变量失效。

```rust,playable
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;  // 所有权移动，s1 失效
    
    // println!("{}", s1); // 错误：s1 的值已被移动
    println!("{}", s2); // 正确
}
```

### 为什么有 move 语义？

如果 `String` 默认进行深拷贝，每次赋值都会在堆上分配新内存并复制数据，性能开销大。Rust 选择 move 语义，避免不必要的拷贝，同时通过编译期检查防止使用已移动的值（避免双重释放等内存安全问题）。

### 函数参数的 move

```rust,playable
fn take_ownership(s: String) {
    println!("{}", s);
} // s 离开作用域，内存被释放

fn main() {
    let s = String::from("hello");
    take_ownership(s);  // 所有权移动到函数
    // println!("{}", s); // 错误：s 已失效
}
```

## 135.2 Copy trait：位拷贝

某些简单类型实现了 `Copy` trait，赋值时会进行**位拷贝**（bitwise copy），原变量继续有效：

```rust,playable
fn main() {
    let x = 5;
    let y = x;  // i32 实现 Copy，位拷贝，x 仍然有效
    println!("{} {}", x, y); // 5 5
}
```

### 哪些类型实现了 Copy？

所有标量类型及其组合（如果所有成员都 Copy）：

| 类型 | 是否 Copy |
|------|----------|
| `bool` | ✅ |
| 所有整数类型（`i32`、`u64` 等） | ✅ |
| 所有浮点类型（`f32`、`f64`） | ✅ |
| `char` | ✅ |
| 元组（若所有元素 Copy） | ✅ |
| 不可变引用 `&T` | ✅ |
| `String` | ❌ |
| `Vec<T>` | ❌ |
| `Box<T>` | ❌ |

### 手动实现 Copy

```rust,playable
#[derive(Debug, Copy, Clone)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p1 = Point { x: 1, y: 2 };
    let p2 = p1;  // 位拷贝，p1 仍然有效
    println!("{:?} {:?}", p1, p2);
}
```

**条件**：结构体或枚举的所有字段都必须实现 `Copy` 才能推导 `Copy`。如果某个字段是 `String` 或 `Vec<T>`（非 Copy），则不能推导 `Copy`。

### Copy 的隐式关系

实现 `Copy` 的类型必须先实现 `Clone`。`Copy` 是 `Clone` 的子 trait，但 `clone()` 方法对于 `Copy` 类型是位拷贝，不执行深拷贝逻辑。

## 135.3 Clone trait：显式深拷贝

`Clone` trait 提供显式的克隆方法，适用于需要深拷贝的类型：

```rust
pub trait Clone {
    fn clone(&self) -> Self;
    fn clone_from(&mut self, source: &Self) { ... }
}
```

```rust,playable
fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone();  // 深拷贝，s1 和 s2 都有效
    println!("{} {}", s1, s2); // hello hello
}
```

### 手动实现 Clone

```rust,playable
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

impl Clone for Point {
    fn clone(&self) -> Self {
        Point { x: self.x, y: self.y }
    }
}

impl Copy for Point {}  // 如果所有字段都 Copy，也可以实现 Copy
```

### derive Clone

```rust
#[derive(Debug, Clone)]
struct Point {
    x: i32,
    y: i32,
}
```

## 135.4 move、Copy、Clone 的对比

| 特性 | Move（默认） | Copy | Clone |
|------|-------------|------|-------|
| 原变量后是否可用 | ❌ 失效 | ✅ 可用 | ✅ 可用 |
| 是否自动发生 | ✅ 赋值/传参时自动 | ✅ 赋值/传参时自动 | ❌ 需显式调用 `.clone()` |
| 性能开销 | 无（只移动指针） | 无（位拷贝） | 取决于实现（可能堆分配） |
| 适用类型 | 大多数类型（`String`、`Vec` 等） | 简单标量（`i32`、`bool` 等） | 任何类型（可手动实现） |
| trait | 无（语言内置） | `std::marker::Copy` | `std::clone::Clone` |

## 135.5 常见陷阱

### 陷阱 1：以为赋值是深拷贝

```rust
let s1 = String::from("hello");
let s2 = s1;  // 不是深拷贝，是 move
// s1 已失效
```

### 陷阱 2：以为所有结构体都能 Copy

```rust
#[derive(Debug)]
struct Wrapper {
    data: String,  // String 不是 Copy
}

let w1 = Wrapper { data: String::from("hello") };
let w2 = w1;  // 错误：Wrapper 没有实现 Copy，发生 move
```

**解决**：手动调用 `.clone()`，或确保所有字段都 Copy 后推导 `Copy`。

### 陷阱 3：clone() 的开销

```rust
let v1 = vec![1, 2, 3, 4, 5];
let v2 = v1.clone();  // 深拷贝，堆分配新内存并复制所有元素
```

对于大型集合，`clone()` 可能有显著性能开销，应谨慎使用。

## 135.6 练习

### 练习 1：Move 语义验证

编写一个程序，创建一个 `String`，将其赋值给另一个变量，然后尝试使用原变量，观察编译错误；使用 `.clone()` 修复。

### 练习 2：Copy 类型测试

编写一个程序，定义一个 `i32` 变量，将其赋值给另一个变量，然后打印两个变量，确认原变量仍然有效。

### 练习 3：自定义结构体的 Copy

定义一个包含两个 `i32` 字段的 `Point` 结构体，使用 `#[derive(Copy, Clone)]`，验证赋值后原变量仍然有效。

### 练习 4：Clone 深拷贝

编写一个程序，创建一个 `Vec<i32>`，使用 `.clone()` 创建副本，修改原向量，确认副本不受影响。

### 练习 5：综合练习

定义一个包含 `String` 和 `i32` 字段的结构体，尝试 `#[derive(Copy, Clone)]`，观察编译错误；只保留 `#[derive(Clone)]`，手动调用 `.clone()` 进行复制。

## 小结

- **Move**：Rust 默认的所有权转移，原变量失效，无性能开销
- **Copy**：位拷贝，原变量继续有效，适用于简单标量类型，需所有字段都 Copy
- **Clone**：显式深拷贝，通过 `.clone()` 方法调用，适用于任何类型
- `Copy` 是 `Clone` 的子 trait，实现 `Copy` 的类型必须先实现 `Clone`
- 函数参数传递时，非 Copy 类型会发生 move，Copy 类型会发生位拷贝
- 避免不必要的 `clone()`，优先使用引用传递

## 参考

- [The Rust Programming Language - 所有权与移动](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
- [The Rust Programming Language - 可推导的 Trait](https://doc.rust-lang.org/book/appendix-03-derivable-traits.html)
- [Rust 标准库文档 - Copy](https://doc.rust-lang.org/std/marker/trait.Copy.html)
- [Rust 标准库文档 - Clone](https://doc.rust-lang.org/std/clone/trait.Clone.html)
