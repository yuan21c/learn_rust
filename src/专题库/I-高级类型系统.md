# 第 I 章：高级类型系统

> **本章目标**：理解动态大小类型（DST）、newtype 模式和 never 类型，掌握它们的定义与用法，能在实际程序中灵活运用这些高级类型。

---

## 阅读时机

- **建议阅读时机**：阶段2 完成后
- **前置知识**：阶段2 泛型/Trait/生命周期
- **阅读建议**：在完成上述章节后，返回本专题深入理解相关知识点。

## 质量等级

- **等级**：低
- **评估说明**：基于内容深度和代码示例完整性评估


---


Rust 的类型系统包含一些高级特性，如动态大小类型、newtype 模式和 never 类型，这些在构建复杂系统时非常有用。

## 61.1 动态大小类型（DST）

动态大小类型（Dynamically Sized Types, DST）是指在编译时大小未知的类型。最常见的例子是 `str` 和 `[T]`。

```rust,playable
fn main() {
    let s: &str = "hello"; // str 是 DST
    let arr: &[i32] = &[1, 2, 3]; // [T] 是 DST
}
```

DST 不能单独存在，必须通过指针（如 `&str`、`&[T]`、`Box<str>`、`Box<[T]>`）使用。

### Fat Pointer

DST 的指针是“胖指针”，包含两个字段：
- 指向数据的指针
- 长度（元素个数或字节长度）

```rust,playable
fn main() {
    let s: &str = "hello";
    // &str 是一个胖指针：指针 + 长度（5 个字节）
}
```

## 61.2 newtype 模式

newtype 模式是指用元组结构体包装一个现有类型，创建一个新的、独立的类型：

```rust,playable
struct Millimeters(u32);
struct Meters(u32);

fn main() {
    let mm = Millimeters(1000);
    let m = Meters(1);
    // mm 和 m 是不同类型，不能直接混用
}
```

### newtype 的优点

1. **类型安全**：防止混用不同单位的值
2. **零成本抽象**：编译后与原类型完全相同，无运行时开销
3. **实现外部 trait**：可以为外部类型实现 trait（只要 newtype 是本地定义的）

```rust,playable
use std::ops::Add;

struct Millimeters(u32);

impl Add<Millimeters> for Millimeters {
    type Output = Millimeters;

    fn add(self, other: Millimeters) -> Millimeters {
        Millimeters(self.0 + other.0)
    }
}

fn main() {
    let a = Millimeters(10);
    let b = Millimeters(20);
    let c = a + b; // Millimeters(30)
}
```

## 61.3 never 类型（!）

`!` 是 never 类型，表示永远不会产生值的类型。它用于表示函数永不返回（如总是 panic 或无限循环）。

```rust,playable
fn bar() -> ! {
    loop {
        println!("永远运行");
    }
}
```

### never 类型的特点

1. 可以强制转换为任何其他类型
2. 常用于 `panic!`、`loop {}`、`exit()` 等
3. 允许在不匹配的分支中省略

```rust,playable
fn main() {
    let x: Option<i32> = Some(5);
    
    let y = match x {
        Some(v) => v,
        None => !, // never 类型，可以强制转换为 i32
    };
    
    println!("{}", y);
}
```

## 61.4 练习

### 练习 1：newtype 模式

定义一个 `Celsius` 和 `Fahrenheit` 的 newtype，都包装 `f64`。实现它们之间的转换方法。

### 练习 2：DST 使用

编写一个函数，接受 `&str` 并返回其字节长度，理解 `str` 作为 DST 的特性。

### 练习 3：never 类型

编写一个函数，总是 panic，返回类型标注为 `!`。在 match 分支中使用它作为其他分支的替代。

## 小结

- `str` 和 `[T]` 是动态大小类型，必须通过指针使用
- newtype 模式用元组结构体包装现有类型，提供类型安全且零成本
- `!` 是 never 类型，表示永远不会产生值，可强制转换为任何类型

## 参考

- [The Rust Programming Language - 高级类型](https://doc.rust-lang.org/book/ch19-06-advanced-types.html)
- [Rust By Example - DST](https://doc.rust-lang.org/rust-by-example/generics/assoc_item_types.html)
