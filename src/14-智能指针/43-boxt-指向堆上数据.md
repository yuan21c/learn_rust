# 第 43 章 章：Box&lt;T&gt; 指向堆上数据

&gt; **本章目标**：理解 Box&lt;T&gt; 智能指针的概念与作用，掌握 Box 的创建、解引用、在堆上存储数据的场景，理解 Box 与递归类型（如 Cons 列表）的配合，能在需要堆分配或所有权转移时使用 Box。

`Box<T>` 是 Rust 最简单的智能指针之一，它将数据存储在堆上，栈上只保存一个指向堆数据的指针。`Box<T>` 实现了 `Deref` trait，可以像引用一样使用，也实现了 `Drop` trait，在离开作用域时自动清理堆数据。

## 37.1 Box&lt;T&gt; 的基本用法

使用 `Box::new()` 将数据放在堆上：

```rust,playable
fn main() {
    let b = Box::new(5);
    println!("b = {}", b);
}
```

`b` 是一个 `Box<i32>`，存储在栈上，但指向堆上的 `5`。通过解引用运算符 `*` 可以访问堆上的值：

```rust,playable
fn main() {
    let b = Box::new(5);
    println!("b = {}", *b); // 解引用，访问堆上的 5
}
```

`Box<T>` 可以像普通引用一样解引用，因为它实现了 `Deref` trait。

## 37.2 为什么使用 Box？

Box 最常见的使用场景有三种：

1. **当有一个类型的大小在编译时未知，但想在需要确切大小的上下文中使用该类型值时**
2. **当有大量数据并希望转移所有权但不确保数据被移动时**
3. **当想拥有一个值且只关心它的类型是否实现了特定 trait，而不是具体类型时**（即 trait 对象，第 60 章会介绍）

### 场景 1：递归类型

Rust 需要在编译时知道每个类型占用多少空间。递归类型（如链表节点）的大小在编译时无法确定，因为节点可以无限嵌套。使用 `Box` 可以打破这个死循环，因为 `Box` 的大小是已知的（指针大小），而指向的数据在堆上。

```rust,playable
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

fn main() {
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
}
```

如果不使用 `Box`，`List` 枚举的大小将是无限的（`Cons` 包含另一个 `List`，而那个 `List` 又包含另一个 `List`……）。使用 `Box<List>` 后，`Cons` 变体包含一个 `i32` 和一个指向堆上 `List` 的指针，大小固定。

### 场景 2：转移大量数据的所有权

当有一个大型数据结构，希望转移所有权但又不想在栈上复制整个数据时，可以使用 `Box`：

```rust,playable
fn main() {
    let big_data = Box::new([0; 1000000]); // 在堆上分配 100 万个整数
    // 将 big_data 移动给函数，只移动栈上的指针，不复制堆数据
    process(big_data);
}

fn process(data: Box<[i32; 1000000]>) {
    // 使用 data
}
```

## 37.3 Box 的 Deref 与 Drop

`Box<T>` 实现了 `Deref` trait，目标类型是 `T`。这意味着可以使用 `*` 解引用访问内部值，也可以自动调用 `T` 的方法（自动解引用）：

```rust,playable
fn main() {
    let b = Box::new(String::from("hello"));
    println!("{}", b.len()); // 自动解引用调用 String::len()
    println!("{}", *b);       // 显式解引用
}
```

`Box<T>` 还实现了 `Drop` trait，当 `Box` 离开作用域时，会自动释放堆上的内存，无需手动管理。

## 37.4 Box 与栈-堆分配对比

| 存储位置 | 大小确定性 | 访问速度 | 所有权转移开销 |
|---------|-----------|---------|-------------|
| 栈（直接存储） | 编译时已知 | 快 | 复制整个数据 |
| 堆（Box&lt;T&gt;） | 运行时可增长 | 稍慢（需解引用） | 只复制指针 |

使用 `Box` 时，栈上只存储一个指针（通常是 8 字节，64 位系统），堆上存储实际数据。转移所有权时，只需复制栈上的指针，开销很小。

## 37.5 练习

### 练习 1：Box 基础

编写一个程序，使用 `Box::new(5)` 创建一个 `Box<i32>`，通过解引用打印其值，修改箱内值后再次打印。

### 练习 2：递归列表

使用 `List` 枚举（`Cons(i32, Box<List>)` 和 `Nil`）创建一个包含 1、2、3 的链表，编写一个函数遍历链表并打印所有元素。

### 练习 3：Box 与大型数组

编写一个程序，创建一个包含 100 万个整数的大型数组，将其放入 `Box` 中，然后转移给一个函数处理，观察所有权转移不复制堆数据的特性。

## 小结

- `Box<T>` 是将数据存储在堆上的智能指针，栈上只保存指针
- 使用 `Box::new()` 创建，使用 `*` 解引用访问堆数据
- `Box<T>` 实现了 `Deref`（自动解引用）和 `Drop`（自动释放堆内存）
- 常用于递归类型（打破递归大小限制）和转移大量数据所有权
- 递归类型必须使用 `Box` 包裹递归成员，否则编译器无法确定类型大小

## 参考

- [The Rust Programming Language - Box&lt;T&gt; 指向堆上数据](https://doc.rust-lang.org/book/ch15-01-box.html)
- [Rust By Example - Box](https://doc.rust-lang.org/rust-by-example/std/box.html)
- [Rust 标准库文档 - Box](https://doc.rust-lang.org/std/boxed/struct.Box.html)
