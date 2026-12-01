# 第 H 章：借用错误诊断

> **本章目标**：理解 Rust 借用规则，掌握“不可变借用存在时不可变借用”、“可变借用与不可变借用冲突”、“可变借用后可变借用”等重复借用错误的修复方法，理解 `RefCell<T>` 内部可变性作为替代方案，能独立解决借用检查器报错。

---

## 阅读时机

- **建议阅读时机**：阶段0 第004章 借用与引用规则 之后
- **前置知识**：第004章 借用与引用规则
- **阅读建议**：在完成上述章节后，返回本专题深入理解相关知识点。

## 质量等级

- **等级**：高
- **评估说明**：基于内容深度和代码示例完整性评估


---


Rust 的借用规则是编译器最核心的检查之一：同一时间，要么有多个不可变引用，要么有且只有一个可变引用。违反这一规则会导致重复借用错误。本章详细讲解常见的重复借用错误及其修复方法。

## 127.1 借用规则回顾

Rust 的借用检查器在编译期强制执行以下规则：

1. **同一时间，任意一个引用都必须满足以下两者之一：**
   - 对同一数据的任意数量的不可变引用（`&T`）
   - 对同一数据的**恰好一个**可变引用（`&mut T`）

2. **引用必须始终有效**（生命周期检查，见第 126 章）

违反规则 1 会导致**重复借用错误**（通常是 E0499、E0502、E0503 等）。

## 127.2 常见重复借用错误

### 错误 1：不可变借用存在时进行可变修改（E0502）

```rust,playable
fn main() {
    let mut s = String::from("hello");
    let r1 = &s;       // 不可变借用
    s.push_str(" world"); // 错误：在不可变借用存在时可变借用
    println!("{}", r1);
}
```

编译器错误：

```
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
  --> src/main.rs:4:5
   |
3  |     let r1 = &s;       // 不可变借用发生在这里
   |              --------- first borrow occurs here
4  |     s.push_str(" world"); // 错误：在不可变借用存在时可变借用
   |     ^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
5  |     println!("{}", r1);
   |                    ---- immutable borrow later used here
```

**修复**：确保不可变借用不再使用后再进行可变操作：

```rust,playable
fn main() {
    let mut s = String::from("hello");
    s.push_str(" world");  // 先进行可变修改
    let r1 = &s;           // 再进行不可变借用
    println!("{}", r1);
}
```

或者限制不可变借用的作用域：

```rust,playable
fn main() {
    let mut s = String::from("hello");
    let r1 = &s;
    println!("{}", r1);  // r1 的使用结束
    
    s.push_str(" world");  // 现在可以可变修改了
    let r2 = &s;
    println!("{}", r2);
}
```

### 错误 2：可变借用后再可变借用（E0499）

```rust,playable
fn main() {
    let mut s = String::from("hello");
    let r1 = &mut s;  // 第一个可变借用
    let r2 = &mut s;  // 错误：第二个可变借用
    println!("{} {}", r1, r2);
}
```

**原因**：同一时间只能有一个可变引用。

**修复**：确保第一个可变引用不再使用后再创建第二个：

```rust,playable
fn main() {
    let mut s = String::from("hello");
    {
        let r1 = &mut s;  // 第一个可变借用
        r1.push_str(" world");
    }  // r1 的作用域结束，借用释放
    
    let r2 = &mut s;  // 第二个可变借用，可以了
    r2.push_str("!");
    println!("{}", r2);
}
```

### 错误 3：不可变借用后可变借用，但不可变引用仍被使用（E0502）

```rust,playable
fn main() {
    let mut s = String::from("hello");
    let r1 = &s;      // 不可变借用
    let r2 = &mut s;  // 错误：r1 仍在作用域中
    println!("{} {}", r1, r2);
}
```

**修复**：确保 `r1` 的最后使用在 `r2` 创建之前：

```rust,playable
fn main() {
    let mut s = String::from("hello");
    let r1 = &s;
    println!("{}", r1);  // r1 最后一次使用
    
    let r2 = &mut s;  // 现在可以可变借用了
    r2.push_str(" world");
    println!("{}", r2);
}
```

## 127.3 借用规则与数据结构

### 结构体字段的借用

```rust,playable
struct Person {
    name: String,
    age: u32,
}

impl Person {
    fn get_name(&self) -> &str {
        &self.name
    }
    
    fn set_age(&mut self, age: u32) {
        self.age = age;
    }
}

fn main() {
    let mut p = Person { name: String::from("Alice"), age: 30 };
    let name_ref = p.get_name();  // 不可变借用 p
    p.set_age(31);  // 错误：在不可变借用存在时可变借用 p
    println!("{}", name_ref);
}
```

**修复**：在可变修改前使用完不可变引用：

```rust,playable
fn main() {
    let mut p = Person { name: String::from("Alice"), age: 30 };
    let name_ref = p.get_name();
    println!("{}", name_ref);  // 先使用完不可变引用
    
    p.set_age(31);  // 再进行可变修改
}
```

## 127.4 内部可变性：RefCell&lt;T> 的替代方案

有时候，需要在不可变引用下修改数据（例如修改一个缓存计数器），这时可以使用 `Cell<T>` 或 `RefCell<T>`（内部可变性，见第 47 章）。

`RefCell<T>` 将借用检查从编译期推迟到运行期：

```rust,playable
use std::cell::RefCell;

fn main() {
    let s = RefCell::new(String::from("hello"));
    let r1 = s.borrow();  // 不可变借用（运行时）
    let r2 = s.borrow_mut(); // 错误：运行时 panic！已有不可变借用
}
```

与编译期检查不同，`RefCell` 的违规会在**运行时 panic**，而不是编译错误。使用时需谨慎。

## 127.5 避免重复借用错误的建议

| 场景 | 建议 |
|------|------|
| 需要修改数据 | 先完成所有不可变引用的使用，再进行可变修改 |
| 需要多个可变引用 | 使用作用域限制每个可变引用的生命周期，或重新设计数据结构 |
| 结构体方法混用可变和不可变借用 | 调用方法的顺序调整，先调用所有 `&self` 方法，再调用 `&mut self` 方法 |
| 确实需要在不可变引用下修改 | 使用 `RefCell<T>`（运行时检查）或重新设计避免此需求 |

## 127.6 练习

### 练习 1：不可变借用后可变修改

编写一个程序，声明一个 `String`，取其不可变引用并打印，然后尝试修改该字符串，观察编译错误；调整顺序修复。

### 练习 2：两个可变引用

编写一个程序，对同一个 `Vec<i32>` 创建两个可变引用并分别修改，观察编译错误；使用作用域限制修复。

### 练习 3：结构体方法借用冲突

定义一个结构体，包含 `&self` 和 `&mut self` 两个方法。在 `main` 中先调用 `&self` 方法并保存返回值，再调用 `&mut self` 方法，观察编译错误；调整顺序修复。

### 练习 4：RefCell 运行时行为

编写一个程序，使用 `RefCell<String>`，在持有 `borrow()` 的同时调用 `borrow_mut()`，观察运行时 panic。

## 小结

- Rust 借用规则：同一时间要么多个不可变引用，要么一个可变引用
- 常见重复借用错误：不可变借用存在时可变修改、多个可变引用、不可变引用仍在使用时可变借用
- 修复思路：调整操作顺序、使用作用域限制借用生命周期
- `RefCell<T>` 将借用检查推迟到运行期，违规会运行时 panic
- 借用检查器在编译期消除数据竞争，是 Rust 内存安全的核心

## 参考

- [The Rust Programming Language - 引用与借用](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
- [Rust 编译器错误索引 - E0499](https://doc.rust-lang.org/error_codes/E0499.html)
- [Rust 编译器错误索引 - E0502](https://doc.rust-lang.org/error_codes/E0502.html)
- [Rust By Example - 借用](https://doc.rust-lang.org/rust-by-example/scope/borrow.html)
