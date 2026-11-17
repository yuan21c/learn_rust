# 第 119 章：Clone 与 Copy

&gt; **本章目标**：理解 Clone 与 Copy trait 的区别与用法，掌握何时使用 Clone、何时使用 Copy，能正确为自定义类型实现这两个 trait，避免不必要的克隆开销。

Rust 中值的复制主要通过两种机制实现：`Clone` trait 和 `Copy` trait。理解它们的区别对于编写高性能代码至关重要。

## 119.1 Copy trait

`Copy` 标记类型的值在赋值或作为函数参数时会被按位拷贝，原变量仍然可用：

```rust,playable
fn main() {
    let x = 5;
    let y = x; // i32 实现 Copy，x 仍然有效
    println!("{} {}", x, y); // 5 5
}
```

实现 `Copy` 的类型：所有标量类型（整数、浮点数、布尔值、字符）、元组（所有元素都实现 `Copy`）、不可变引用 `&T`。

### 条件

实现 `Copy` 的类型必须先实现 `Clone`，且所有字段都必须实现 `Copy`：

```rust,playable
#[derive(Debug, Copy, Clone)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p1 = Point { x: 1, y: 2 };
    let p2 = p1; // 按位拷贝，p1 仍然有效
    println!("{:?} {:?}", p1, p2);
}
```

## 119.2 Clone trait

`Clone` 提供显式的 `clone()` 方法，用于深拷贝：

```rust,playable
fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone(); // 深拷贝，s1 和 s2 都有效
    println!("{} {}", s1, s2);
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
```

## 119.3 Clone 与 Copy 的区别

| 特性 | Clone | Copy |
|------|-------|------|
| 调用方式 | 显式调用 `.clone()` | 隐式，赋值时自动 |
| 性能 | 可能涉及堆分配 | 纯按位拷贝，无开销 |
| 适用类型 | 任何类型 | 仅简单标量类型 |

## 119.4 避免不必要的克隆

```rust,playable
// 不推荐：不必要的克隆
fn process(data: Vec<i32>) -> Vec<i32> {
    let data_copy = data.clone();
    data_copy
}

// 推荐：使用借用
fn process(data: &[i32]) -> Vec<i32> {
    data.to_vec()
}
```

## 119.5 练习

### 练习 1：Clone 与 Copy

编写一个程序，分别使用包含 `String` 字段和 `i32` 字段的结构体，比较克隆行为。

### 练习 2：实现 Clone

为自定义结构体手动实现 `Clone` trait。

### 练习 3：避免克隆

编写一个函数，接收 `Vec<i32>` 的引用并返回处理后的新向量，避免克隆原向量。

## 小结

- `Copy` 类型在赋值时按位拷贝，原变量仍然有效
- `Clone` 通过 `.clone()` 显式复制，可能涉及堆分配
- 所有标量类型都实现 `Copy`
- 避免不必要的克隆，优先使用引用

## 参考

- [The Rust Programming Language - 可推导的 Trait](https://doc.rust-lang.org/book/appendix-03-derivable-traits.html)
- [Rust 标准库文档 - Clone](https://doc.rust-lang.org/std/clone/trait.Clone.html)
- [Rust 标准库文档 - Copy](https://doc.rust-lang.org/std/marker/trait.Copy.html)
