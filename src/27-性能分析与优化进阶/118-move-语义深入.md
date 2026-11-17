# 第 118 章：move 语义深入

&gt; **本章目标**：深入理解 Rust 的 move 语义，掌握移动与拷贝的区别，理解什么时候发生移动，能编写避免不必要克隆的代码。

Rust 的所有权系统基于 move 语义：当变量的所有权转移给另一个变量时，原变量失效。理解 move 语义对于编写高效 Rust 代码至关重要。

## 118.1 Move 语义基础

```rust,playable
fn main() {
    let s1 = String::from("hello");
    let s2 = s1; // 所有权移动到 s2
    
    // println!("{}", s1); // 错误：s1 已被移动
    println!("{}", s2); // 正确
}
```

## 118.2 什么会发生移动

1. 变量赋值：`let y = x;`
2. 函数参数传递：`func(x);`
3. 函数返回值：返回值的所有权移动给调用者

## 118.3 Copy trait

实现 `Copy` trait 的类型会发生按位拷贝而不是移动：

```rust,playable
fn main() {
    let x = 5;
    let y = x; // i32 实现 Copy，x 仍然有效
    println!("{} {}", x, y);
}
```

实现 `Copy` 的类型：所有标量类型（整数、浮点数、布尔值、字符）、元组（所有元素都实现 `Copy`）。

## 118.4 避免不必要的克隆

```rust,playable
// 不推荐
fn process(data: Vec<i32>) -> Vec<i32> {
    let data_copy = data.clone();
    data_copy
}

// 推荐：使用引用
fn process(data: &[i32]) -> Vec<i32> {
    data.to_vec()
}
```

## 118.5 练习

### 练习 1：移动语义验证

编写一个程序，展示 `String` 变量移动后原变量不可用。

### 练习 2：Copy 类型

编写一个程序，展示 `i32` 变量赋值后原变量仍然可用。

## 小结

- Move 语义：赋值或传递后原变量失效
- Copy 类型：按位拷贝，原变量仍然有效
- 避免不必要的 clone，优先使用引用

## 参考

- [The Rust Programming Language - 所有权与移动](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
