# 第 K 章：高级函数与闭包

> **本章目标**：掌握函数指针、闭包的三种捕获方式（Fn、FnMut、FnOnce），理解闭包作为参数和返回值，能编写使用闭包的高阶函数。

---

## 阅读时机

- **建议阅读时机**：阶段1 第025-026章 闭包与迭代器 之后
- **前置知识**：第025章 闭包与迭代器、第026章 迭代器与惰性求值
- **阅读建议**：在完成上述章节后，返回本专题深入理解相关知识点。

## 质量等级

- **等级**：中等
- **评估说明**：基于内容深度和代码示例完整性评估


---


函数和闭包是 Rust 函数式编程的基础。本章深入讲解高级函数特性和闭包的进阶用法。

## 62.1 函数指针

函数指针是指向函数的指针，类型为 `fn`（小写）：

```rust,playable
fn add_one(x: i32) -> i32 {
    x + 1
}

fn do_twice(f: fn(i32) -> i32, arg: i32) -> i32 {
    f(arg) + f(arg)
}

fn main() {
    let answer = do_twice(add_one, 5);
    println!("{}", answer); // 输出：12
}
```

函数指针实现了 `Fn` trait，因此可以传递给期望 `Fn` 参数的函数。

## 62.2 闭包的三种捕获方式

闭包可以以三种方式捕获周围变量，对应三个 trait：

| 捕获方式 | 对应 trait | 说明 |
|---------|-----------|------|
| 不可变借用 `&T` | `Fn` | 只读访问，可多次调用 |
| 可变借用 `&mut T` | `FnMut` | 可修改，可多次调用 |
| 所有权移动 `T` | `FnOnce` | 获得所有权，只能调用一次 |

```rust,playable
fn main() {
    let x = 4;
    
    // Fn：不可变借用
    let equal_to_x = |z| z == x;
    println!("{}", equal_to_x(5)); // false
    
    // FnMut：可变借用
    let mut y = 0;
    let mut increment = || {
        y += 1;
        y
    };
    println!("{}", increment()); // 1
    println!("{}", increment()); // 2
    
    // FnOnce：所有权移动
    let s = String::from("hello");
    let takes_ownership = || {
        println!("{}", s);
    };
    takes_ownership(); // 只能调用一次
    // takes_ownership(); // 错误：s 已被移动
}
```

## 62.3 移动闭包（move 闭包）

使用 `move` 关键字强制闭包获取捕获变量的所有权：

```rust,playable
use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    
    let handle = thread::spawn(move || {
        println!("这里的向量是：{:?}", v);
    });
    
    handle.join().unwrap();
    // v 在这里不能再使用，所有权已移动
}
```

`move` 闭包常用于将数据移入新线程。

## 62.4 将闭包作为参数

函数可以接受闭包作为参数：

```rust,playable
fn apply<F>(f: F, x: i32) -> i32
where
    F: Fn(i32) -> i32,
{
    f(x)
}

fn main() {
    let result = apply(|x| x * 2, 5);
    println!("{}", result); // 10
}
```

## 62.5 返回闭包

函数可以返回闭包，但需要注意返回闭包的类型：

```rust,playable
fn factory() -> Box<dyn Fn(i32) -> i32> {
    let num = 5;
    
    Box::new(move |x| x + num)
}

fn main() {
    let f = factory();
    println!("{}", f(3)); // 8
}
```

返回闭包时，通常需要使用 `Box<dyn Fn...>` 因为闭包的具体类型在编译时未知。

## 62.4 练习

### 练习 1：函数指针

定义一个函数 `apply_twice(f: fn(i32) -> i32, x: i32) -> i32`，将函数 `f` 作用于 `x` 两次并返回结果。

### 练习 2：闭包捕获

编写一个闭包，捕获周围变量并累加，使用 `FnMut`。

### 练习 3：move 闭包

编写一个程序，使用 `move` 闭包将一个 `String` 移入新线程。

### 练习 4：返回闭包

编写一个函数，返回一个闭包，该闭包将输入值加上固定偏移量。

## 小结

- 函数指针类型为 `fn`，可以作为参数传递
- 闭包有三种捕获方式：`Fn`（不可变借用）、`FnMut`（可变借用）、`FnOnce`（所有权移动）
- `move` 关键字强制闭包获取捕获变量的所有权
- 闭包作为参数时需要指定 `Fn`、`FnMut` 或 `FnOnce` trait bound
- 返回闭包通常需要使用 `Box<dyn Fn...>`

## 参考

- [The Rust Programming Language - 闭包](https://doc.rust-lang.org/book/ch13-01-closures.html)
- [Rust By Example - 闭包](https://doc.rust-lang.org/rust-by-example/fn/closures.html)
