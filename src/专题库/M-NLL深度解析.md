# 第 M 章：NLL深度解析

> **本章目标**：理解变量作用域与生命周期的区别，掌握 NLL（非词法生命周期，Non-Lexical Lifetimes）的概念与行为，理解借用检查器如何跟踪引用的实际使用范围，能编写符合借用检查规则的代码，避免不必要的借用冲突。

---

## 阅读时机

- **建议阅读时机**：阶段0 第004章 借用与引用规则 之后
- **前置知识**：第004章 借用与引用规则
- **阅读建议**：在完成上述章节后，返回本专题深入理解相关知识点。

---


作用域、生命周期和 NLL 是 Rust 借用检查器的核心概念。理解它们能帮助你编写更自然、更少受借用检查器限制的代码。

## 134.1 作用域（Scope）vs 生命周期（Lifetime）

### 作用域

作用域是指代码中某个名称有效的区域，由花括号 `{}` 决定：

```rust,playable
fn main() {
    let x = 5;          // x 的作用域从这里开始
    {
        let y = 10;     // y 的作用域从这里开始
        println!("{}", y);
    }                   // y 的作用域结束
    // println!("{}", y); // 错误：y 不在作用域中
    println!("{}", x);  // x 仍然有效
}                       // x 的作用域结束
```

### 生命周期

生命周期是指引用有效的时间范围，由借用检查器根据引用的实际使用情况推断，不一定与作用域完全一致。

```rust,playable
fn main() {
    let s1 = String::from("hello");
    let s2 = String::from("world");
    
    let r1 = &s1;  // r1 的生命周期开始
    println!("{}", r1);  // r1 的最后一次使用
    // r1 的生命周期在这里结束（NLL），虽然 s1 仍在作用域中
    
    let r2 = &mut s2;  // 现在可以可变借用 s2，因为 r1 已经不再使用
    r2.push_str("!");
    println!("{}", r2);
}
```

在没有 NLL 之前，`r1` 的生命周期会延伸到作用域结束，导致 `&mut s2` 失败。NLL 让 `r1` 的生命周期在最后一次使用后就结束，从而允许后续的可变借用。

## 134.2 NLL（非词法生命周期）

NLL 是 Rust 1.36 引入的借用检查器改进。在此之前，Rust 使用**词法生命周期**：引用的生命周期严格限制在其所在的花括号作用域内。NLL 让引用的生命周期基于**实际使用情况**，在最后一次使用后即可结束。

### 词法生命周期（旧行为，前 Rust 1.36）

```rust
// 旧行为：r1 的生命周期延伸到作用域结束
let r1 = &s1;
println!("{}", r1);
// r1 仍被认为“存活”，不能可变借用 s1
let r2 = &mut s1;  // 旧行为下会报错
```

### 非词法生命周期（现行为）

```rust
// 新行为：r1 在最后一次使用后生命周期结束
let r1 = &s1;
println!("{}", r1);  // r1 最后一次使用
// r1 生命周期结束，s1 可以被可变借用
let r2 = &mut s1;    // 新行为下可以通过
r2.push_str("!");
```

### NLL 的工作原理

借用检查器通过数据流分析，确定每个引用的**最后使用点**，在该点后视为生命周期结束。这使得以下模式成为可能：

```rust,playable
fn main() {
    let mut data = vec![1, 2, 3];
    
    let r1 = &data[0];  // 不可变借用
    println!("{}", r1); // 最后一次使用 r1
    
    // 此时 r1 的生命周期已结束，data 可以被可变借用
    data.push(4);        // 可变借用，不再冲突
    
    let r2 = &data[0];   // 再次不可变借用
    println!("{}", r2);
}
```

## 134.3 借用规则与 NLL 的交互

NLL 不改变借用规则的核心原则（同一时间要么多个不可变引用，要么一个可变引用），但它让借用检查器更智能地判断引用是否仍在使用：

```rust,playable
fn main() {
    let mut s = String::from("hello");
    
    let r1 = &s;   // 不可变借用 #1
    let r2 = &s;   // 不可变借用 #2，可以，多个不可变借用允许
    println!("{} {}", r1, r2);  // r1 和 r2 的最后使用
    
    let r3 = &mut s;  // 可变借用，可以，因为 r1 和 r2 已不再使用
    r3.push_str(" world");
    println!("{}", r3);
}
```

## 134.4 生命周期省略规则

当函数接收引用并返回引用时，可能需要手动标注生命周期。Rust 有三条省略规则，大多数情况下无需手动标注：

1. 每个引用参数都有自己的生命周期
2. 如果只有一个引用参数，它的生命周期会被赋给所有返回引用
3. 如果有多个引用参数，但其中一个是 `&self` 或 `&mut self`，那么 `self` 的生命周期会被赋给所有返回引用

```rust,playable
// 规则 2 示例：只有一个引用参数，返回引用的生命周期与输入相同
fn first_word(s: &str) -> &str {
    &s[..5]
}

// 规则 3 示例：&self 的生命周期赋给返回值
impl str {
    fn first_word(&self) -> &str {  // 返回值与 self 生命周期绑定
        &self[..5]
    }
}
```

如果编译器无法通过这些规则推断，会要求手动标注：

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

## 134.5 常见场景与解决办法

### 场景 1：条件分支返回不同引用

```rust
fn conditional(x: &str, y: &str, flag: bool) -> &str {
    if flag {
        x
    } else {
        y
    }
}
```

这需要生命周期标注，因为返回值可能来自 `x` 或 `y`：

```rust
fn conditional<'a>(x: &'a str, y: &'a str, flag: bool) -> &'a str {
    if flag { x } else { y }
}
```

### 场景 2：循环中的引用

```rust
fn main() {
    let mut data = vec![1, 2, 3];
    
    for i in 0..data.len() {
        let r = &data[i];  // 每次循环创建新引用
        println!("{}", r);
        // r 的生命周期在每次迭代结束时结束
    }
    
    data.push(4);  // 循环结束后，所有引用都已结束，可以可变借用
}
```

## 134.6 练习

### 练习 1：NLL 行为验证

编写一个程序，先不可变借用一个可变变量并打印，然后在同一个作用域内可变修改它。观察编译器是否允许（NLL 下应该允许）。

### 练习 2：生命周期标注

编写一个函数 `longer<'a>(x: &'a str, y: &'a str) -> &'a str`，返回两个字符串中较长的一个。手动标注生命周期。

### 练习 3：结构体生命周期

定义一个结构体 `Excerpt<'a>`，包含字段 `part: &'a str`。创建一个 `String`，取其中一部分作为 `part`，确保 `String` 的生命周期比结构体实例长。

### 练习 4：借用检查器边界

编写一个程序，在循环中对向量进行不可变借用并打印，循环结束后对向量进行可变修改（`push`）。验证 NLL 允许这种模式。

## 小结

- 作用域由花括号决定，生命周期由借用检查器根据实际使用推断
- NLL 让引用的生命周期在最后一次使用后结束，而不是作用域结束
- NLL 使得“先不可变借用再可变借用”的模式在同一作用域内成为可能
- 生命周期省略规则涵盖大多数简单情况，复杂情况需手动标注
- 理解 NLL 有助于编写更自然、更少受借用检查器限制的代码

## 参考

- [The Rust Programming Language - 生命周期与引用有效性](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- [Rust By Example - 生命周期](https://doc.rust-lang.org/rust-by-example/lifetime.html)
- [NLL RFC (RFC 2094)](https://github.com/rust-lang/rfcs/blob/master/text/2094-nll.md)
