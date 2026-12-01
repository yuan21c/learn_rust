# 第 F 章：编译错误诊断指南

> **本章目标**：理解 Rust 编译器的错误信息，掌握常见编译错误的含义与修复方法，理解所有权、借用、生命周期在编译期的检查机制，能独立阅读并解决编译器报错。

---

## 阅读时机

- **建议阅读时机**：阶段0 第006章 阅读编译器错误 之后
- **前置知识**：第001-006章 基础章节
- **阅读建议**：在完成上述章节后，返回本专题深入理解相关知识点。

## 质量等级

- **等级**：中等
- **评估说明**：基于内容深度和代码示例完整性评估


---


Rust 的编译器以严格和友好的错误信息著称。学会“与编译器对抗”——即仔细阅读错误信息、理解其含义、有针对性地修复代码——是掌握 Rust 的关键。本章介绍常见编译错误及其解决思路。

## 125.1 编译器错误信息的结构

Rust 编译器的错误信息通常包含以下几个部分：

```
error[E0xxx]: 错误简短说明
  --> 文件名:行号:列号
   |
行号 | 代码片段
   |   ^^^ 错误位置
   |
   = help: 帮助信息
   = note: 详细说明
```

### 示例

```rust
fn main() {
    let x = 5;
    x = 6; // 错误：不能给不可变变量赋值
}
```

编译器输出：

```
error[E0384]: cannot assign twice to immutable variable `x`
  --> src/main.rs:3:5
   |
3  |     x = 6;
   |     ^^^^^ cannot assign to this variable
   |
help: consider making this binding mutable: `mut x`
```

编译器不仅告诉了错误是什么，还给出了修复建议。

## 125.2 常见编译错误

### 1. 不可变变量重新赋值（E0384）

```rust
let x = 5;
x = 6; // 错误
```

**修复**：添加 `mut` 关键字。

```rust
let mut x = 5;
x = 6; // 正确
```

### 2. 借用后可变使用（E0502）

```rust
let mut s = String::from("hello");
let r1 = &s; // 不可变借用
s.push_str(" world"); // 错误：在不可变借用存在时可变使用
println!("{}", r1);
```

**修复**：确保不可变借用不再使用后再进行可变操作，或调整借用顺序。

```rust
let mut s = String::from("hello");
s.push_str(" world"); // 先可变修改
let r1 = &s; // 再不可变借用
println!("{}", r1);
```

### 3. 移动后使用（E0382）

```rust
let s1 = String::from("hello");
let s2 = s1; // 所有权移动
println!("{}", s1); // 错误：s1 的值已被移动
```

**修复**：使用克隆或引用。

```rust
let s1 = String::from("hello");
let s2 = s1.clone(); // 深拷贝
println!("{}", s1); // 正确
```

或

```rust
let s1 = String::from("hello");
let s2 = &s1; // 引用，不转移所有权
println!("{}", s1); // 正确
```

### 4. 生命周期不匹配（E0106、E0499 等）

```rust
fn dangling() -> &str {
    let s = String::from("hello");
    &s // 错误：s 将被释放，返回悬垂引用
}
```

**修改**：返回拥有的值，或使用 `'static` 生命周期。

```rust
fn not_dangling() -> String {
    let s = String::from("hello");
    s // 返回所有权
}
```

或

```rust
fn static_str() -> &'static str {
    "hello" // 字符串字面量具有 'static 生命周期
}
```

### 5. 类型不匹配（E0308）

```rust
let x: i32 = 5;
let y: f64 = x; // 错误：类型不匹配
```

**修复**：显式转换。

```rust
let x: i32 = 5;
let y: f64 = x as f64; // 正确
```

## 125.3 与编译器“对抗”的技巧

### 1. 仔细阅读错误信息

Rust 编译器的错误信息非常详细，通常包含：
- 错误代码（如 E0384）
- 错误位置（文件名、行号、列号）
- 错误原因说明
- 修复建议（help）
- 详细背景（note）

**不要跳过错误信息直接去网上搜索**，先读懂编译器告诉你的内容。

### 2. 使用 `--explain` 查看错误详解

```bash
rustc --explain E0384
```

这会显示错误代码的详细解释和示例。

### 3. 使用 `cargo check` 快速迭代

`cargo check` 只检查代码是否能编译，不生成二进制，速度比 `cargo build` 快，适合快速验证修复是否有效。

### 4. 临时使用 `unwrap()` 推进开发

在原型阶段，可以使用 `unwrap()` 或 `panic!` 暂时跳过错误处理，先让代码编译通过，再逐步完善错误处理。

## 125.4 编译错误 vs 运行时错误

Rust 的设计哲学是：**在编译期尽可能多地发现错误**，避免运行时崩溃。

| 错误类型 | 发现时机 | 示例 |
|---------|---------|------|
| 编译错误 | 编译时 | 类型不匹配、所有权违规、借用冲突 |
| 运行时错误 | 运行时 | 数组越界、空指针（Rust 中很少）、逻辑错误 |

Rust 通过所有权、借用检查、类型系统等机制，将大量潜在的运行时错误前移到编译期。

## 125.5 练习

### 练习 1：不可变变量

编写一个程序，声明一个不可变变量并尝试修改它，观察编译错误；然后添加 `mut` 修复。

### 练习 2：所有权移动

编写一个程序，将一个 `String` 移动给另一个变量，然后尝试使用原变量，观察编译错误；使用 `clone()` 或引用修复。

### 练习 3：借用冲突

编写一个程序，在持有不可变引用的同时尝试修改原变量，观察编译错误；调整借用顺序修复。

### 练习 4：生命周期错误

编写一个函数返回局部变量的引用，观察编译错误；修改为返回拥有的值或 `'static` 引用修复。

## 小结

- Rust 编译器的错误信息详细且友好，包含错误代码、位置、原因和修复建议
- 常见编译错误：不可变变量重新赋值、借用后可变使用、移动后使用、生命周期不匹配、类型不匹配
- 使用 `rustc --explain <错误代码>` 查看错误详解
- 使用 `cargo check` 快速验证代码是否能编译
- Rust 的设计目标是将尽可能多的错误前移到编译期

## 参考

- [Rust 编译器错误索引](https://doc.rust-lang.org/error-index.html)
- [The Rust Programming Language - 常见编程概念](https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html)
- [Rust By Example - 错误处理](https://doc.rust-lang.org/rust-by-example/error.html)
