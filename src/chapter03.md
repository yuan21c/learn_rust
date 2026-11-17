# 第三章：所有权

所有权是 Rust 最独特、也最核心的特性。它让 Rust 在**不需要垃圾回收器**的情况下，在编译期就保证内存安全。如果你来自其他编程语言，理解所有权可能是学习 Rust 最大的挑战，但一旦掌握，后面的内容就会迎刃而解。

## 3.1 什么是所有权

每个值在 Rust 中都有一个**所有者**（owner）。所有权遵循三条规则：

1. Rust 中的每个值都有一个被称为**所有者**的变量。
2. 值在任意时刻只有**一个**所有者。
3. 当所有者超出作用域，值会被丢弃（内存被释放）。

### 变量与数据交互：移动

对于存储在栈上的数据（如整数），赋值会复制数据：

```rust,playable
fn main() {
    let x = 5;
    let y = x; // x 被复制给 y，x 仍可使用
    println!("x = {}, y = {}", x, y);
}
```

但对于存储在堆上的数据（如 `String`），赋值会发生**移动**（move）：

```rust,playable
fn main() {
    let s1 = String::from("hello");
    let s2 = s1; // s1 的所有权移动给 s2
    // println!("{}", s1); // 编译错误：s1 已被移动，不能再使用
    println!("s2 的值是：{}", s2);
}
```

为什么 Rust 不允许 `s1` 再使用？因为 `s1` 和 `s2` 都指向同一块堆内存，如果两个变量都试图释放这块内存，就会导致“双重释放”错误。Rust 通过移动所有权，在编译期就阻止了这个问题。

### Clone 深拷贝

如果你确实想深拷贝堆数据，可以使用 `clone()` 方法：

```rust,playable
fn main() {
    let s3 = String::from("hello");
    let s4 = s3.clone(); // 深拷贝，s3 和 s4 各自拥有独立的内存
    println!("s3 = {}, s4 = {}", s3, s4);
}
```

### Copy trait

像整数、浮点数、布尔值、字符等简单标量类型，存储在栈上，实现了 `Copy` trait，赋值时会自动复制，原变量仍可使用：

```rust,playable
fn main() {
    let x = 5;
    let y = x; // x 被复制，x 仍可使用
    println!("x = {}, y = {}", x, y);
}
```

## 3.2 引用与借用

如果你想使用一个值但不获取其所有权，可以使用**引用**（reference）。引用就像指针，但 Rust 保证引用始终指向有效的数据。

### 不可变引用

```rust,playable
fn main() {
    let s1 = String::from("hello");
    let len = calculate_length(&s1); // 借用 s1，不获取所有权
    println!("'{}' 的长度是 {}", s1, len); // s1 仍可使用
}

fn calculate_length(s: &String) -> usize {
    s.len()
}
```

`&s1` 创建一个对 `s1` 的**不可变引用**。你可以有任意多个不可变引用同时存在，但不可变引用不能修改数据。

### 可变引用

如果你想修改被借用的数据，需要**可变引用** `&mut`：

```rust,playable
fn main() {
    let mut s = String::from("hello");
    change(&mut s);
    println!("修改后：{}", s);
}

fn change(s: &mut String) {
    s.push_str(", world");
}
```

### 引用规则

Rust 对引用有严格的限制，在任意给定时间，**只能有以下之一**：
1. 对同一数据的任意数量不可变引用，或
2. 对同一数据的**一个**可变引用

这两种引用不能同时存在。这在编译期防止了数据竞争。

```rust,playable
// 编译错误示例（被注释掉）：
// let mut s = String::from("hello");
// let r1 = &s; // 不可变引用
// let r2 = &s; // 不可变引用
// let r3 = &mut s; // 错误：不能在不可变引用存在时创建可变引用
```

## 3.3 Slice 类型

**切片（Slice）** 允许你引用集合中连续的元素序列，而不是整个集合。切片是一种引用，不拥有所有权。

### 字符串切片

```rust,playable
fn main() {
    let s = String::from("hello world");

    let hello = &s[0..5]; // 切片 "hello"
    let world = &s[6..11]; // 切片 "world"
    println!("slice: {} {}", hello, world);

    let word = first_word(&s);
    println!("第一个单词：{}", word);
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}
```

`&s[0..5]` 创建一个从索引 0 到 5（不包含 5）的字符串切片。如果省略起始或结束索引，会默认从头或到尾。

切片尝试访问不存在的索引会在运行时 panic，就像数组越界一样。

## 3.4 练习题

### 练习 1：移动后使用

故意编写下面这段代码，观察编译器报什么错，然后修复它（使用 `clone()` 或重新调整变量使用顺序）：

```rust
let s1 = String::from("hello");
let s2 = s1;
println!("{}", s1); // 编译错误
```

### 练习 2：可变引用冲突

编写一个程序，尝试同时创建一个不可变引用和一个可变引用指向同一个 `String`，观察编译错误。然后修改代码，让不可变引用在可变引用创建之前就超出作用域。

### 练习 3：最后一个单词

修改 `first_word` 函数，编写 `last_word` 函数，返回字符串中的最后一个单词。

**提示**：从后往前遍历字节，找到最后一个空格的位置，然后返回空格后面的切片。
