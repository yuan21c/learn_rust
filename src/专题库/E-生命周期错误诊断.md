# 第 E 章：生命周期错误诊断

> **本章目标**：理解生命周期错误的常见形式，掌握“返回引用但缺乏生命周期标注”、“悬垂引用”、“结构体包含引用缺少生命周期”等错误的修复方法，能正确为函数和结构体标注生命周期，消除编译器生命周期错误。

---

## 阅读时机

- **建议阅读时机**：阶段2 第033章 生命周期 之后
- **前置知识**：第004章 借用与引用规则、第033章 生命周期
- **阅读建议**：在完成上述章节后，返回本专题深入理解相关知识点。

## 质量等级

- **等级**：中等
- **评估说明**：基于内容深度和代码示例完整性评估


---


生命周期错误是 Rust 初学者最常遇到的编译错误之一。本章详细讲解常见的生命周期错误及其修复方法。

## 126.1 常见生命周期错误

### 错误 1：返回引用但缺乏生命周期标注（E0106）

```rust
fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
```

编译器错误：

```
error[E0106]: missing lifetime specifier
  --> src/main.rs:1:55
   |
1  | fn longest(x: &str, y: &str) -> &str {
   |               ---- ----     ---- help: insert lifetime parameter: <'a>
   |
   = help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from
```

**原因**：编译器无法推断返回值的引用与哪个输入参数的生命周期相关联。

**修复**：添加生命周期标注 `'a`，表明返回值与两个输入参数的生命周期绑定：

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
```

### 错误 2：悬垂引用（返回局部数据的引用）

```rust
fn dangling() -> &str {
    let s = String::from("hello");
    &s  // 错误：s 将在函数结束时被释放
}
```

编译器错误：

```
error[E0515]: cannot return reference to local variable `s`
  --> src/main.rs:3:5
   |
3  |     &s
   |     ^^ returns a reference to data owned by the current function
```

**原因**：`s` 是局部变量，函数返回后会被释放，返回其引用会导致悬垂引用。

**修复**：返回拥有的值，或返回 `'static` 生命周期的数据：

```rust
fn not_dangling() -> String {
    let s = String::from("hello");
    s  // 返回所有权
}
```

或

```rust
fn static_str() -> &'static str {
    "hello" // 字符串字面量具有 'static 生命周期
}
```

### 错误 3：结构体包含引用但缺少生命周期

```rust
struct ImportantExcerpt {
    part: &str,  // 错误：缺少生命周期标注
}
```

编译器错误：

```
error[E0106]: missing lifetime specifier
  --> src/main.rs:2:13
   |
2  |     part: &str,
   |             ^^ expected lifetime parameter
```

**修复**：为结构体添加生命周期参数：

```rust
struct ImportantExcerpt<'a> {
    part: &'a str,
}
```

### 错误 4：借用检查失败（E0499）

```rust
let mut s = String::from("hello");
let r1 = &s;  // 不可变借用
s.push_str(" world");  // 错误：在不可变借用存在时可变使用
println!("{}", r1);
```

**原因**：Rust 的借用规则规定，同一时间只能有多个不可变借用或一个可变借用。

**修复**：确保不可变借用不再使用后再进行可变操作：

```rust
let mut s = String::from("hello");
s.push_str(" world");  // 先修改
let r1 = &s;  // 再借用
println!("{}", r1);
```

## 126.2 生命周期省略规则回顾

Rust 编译器遵循三条生命周期省略规则，大多数情况下不需要手动标注：

1. 每个引用参数都有自己的生命周期
2. 如果只有一个引用参数，它的生命周期会被赋给所有返回引用
3. 如果有多个引用参数，但其中一个是 `&self` 或 `&mut self`，那么 `self` 的生命周期会被赋给所有返回引用

如果编译器无法通过这些规则推断生命周期，就会要求手动标注。

## 126.3 需要手动标注生命周期的场景

| 场景 | 示例 |
|------|------|
| 多个引用参数，返回引用 | `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str` |
| 结构体包含引用 | `struct Excerpt<'a> { part: &'a str }` |
| impl 块中的泛型结构体方法 | `impl<'a> Excerpt<'a> { ... }` |

## 126.4 练习

### 练习 1：缺少生命周期标注

编写一个函数 `first_word(s: &str) -> &str`，返回字符串中第一个单词的切片。观察是否需要生命周期标注（只有一个引用参数，规则 2 适用，通常不需要）。

### 练习 2：两个引用参数返回引用

编写一个函数 `max_by_length<'a>(x: &'a str, y: &'a str) -> &'a str`，返回较长的字符串。手动标注生命周期。

### 练习 3：结构体生命周期

定义一个结构体 `BookExcerpt<'a>`，包含字段 `text: &'a str`。创建一个 `String`，取其中一部分作为 `text`，确保 `String` 的生命周期比结构体实例长。

### 练习 4：悬垂引用错误

尝试编写一个函数返回局部变量的引用，观察编译错误；修改为返回 `String` 或 `'static` 字符串切片修复。

## 小结

- 常见生命周期错误：缺少标注、悬垂引用、结构体缺少生命周期、借用检查失败
- 返回引用的函数通常需要手动标注生命周期，表明返回值与哪个输入参数绑定
- 包含引用的结构体必须标注生命周期
- 生命周期省略规则涵盖大多数简单情况，复杂情况需手动标注
- 返回局部变量的引用会导致编译错误，应返回拥有的值或 `'static` 数据

## 参考

- [The Rust Programming Language - 生命周期语法](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- [Rust 编译器错误索引 - E0106](https://doc.rust-lang.org/error_codes/E0106.html)
- [Rust 编译器错误索引 - E0515](https://doc.rust-lang.org/error_codes/E0515.html)
