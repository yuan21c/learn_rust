# 第 44 章 章：通过 Deref trait 将智能指针当作常规引用处理

&gt; **本章目标**：理解 Deref trait 的概念与作用，掌握智能指针如何通过 Deref 实现自动解引用，理解 Deref 强制转换（deref coercion），能将 Box&lt;T&gt;、Rc&lt;T&gt;、String 等智能指针像普通引用一样使用。

`Deref` trait 允许智能指针被当作引用来处理，通过自动解引用访问内部数据的方法和属性。这是 Rust 智能指针的核心设计之一，让使用智能指针的体验与使用普通引用几乎一致。

## 38.1 Deref trait 的定义

`Deref` trait 定义在标准库中：

```rust
pub trait Deref {
    type Target: ?Sized;
    fn deref(&self) -> &Self::Target;
}
```

实现 `Deref` 的类型可以通过 `*` 解引用运算符访问 `Target` 类型的值。`Target` 是解引用后的目标类型。

### Box&lt;T&gt; 的 Deref 实现

`Box<T>` 实现了 `Deref<Target = T>`，因此可以解引用为 `T`：

```rust,playable
fn main() {
    let x = 5;
    let y = Box::new(x);

    assert_eq!(5, x);
    assert_eq!(5, *y); // 解引用 Box，访问内部的 i32
}
```

## 38.2 智能指针当作常规引用

由于 `Deref` 的存在，智能指针可以自动调用目标类型的方法。例如 `Box<String>` 可以直接调用 `String` 的方法：

```rust,playable
fn main() {
    let s = Box::new(String::from("hello"));
    println!("{}", s.len()); // 自动解引用调用 String::len()
    println!("{}", *s);      // 显式解引用
}
```

`Box<String>` 会先自动解引用为 `String`，然后调用 `len()` 方法。这种机制叫做**自动解引用（auto-deref）**。

## 38.3 Deref 强制转换（Deref Coercion）

Deref 强制转换是 Rust 在特定情况下自动将一种类型的引用转换为另一种类型引用的机制。当传递一个类型的引用给函数或方法，而函数或方法期望另一个类型的引用时，如果两个类型之间通过 `Deref` 链相连，Rust 会自动进行转换。

### 示例

```rust,playable
fn hello(name: &str) {
    println!("你好，{}", name);
}

fn main() {
    let m = Box::new(String::from("Rust"));
    hello(&m); // Box<String> 通过 Deref 强制转换为 &str
}
```

这里 `hello` 期望 `&str`，但传入的是 `&Box<String>`。Rust 自动应用 Deref 强制转换：`&Box<String>` → `&String` → `&str`。

### Deref 强制转换的适用场景

Deref 强制转换发生在以下情况：
1. 函数或方法的参数
2. 赋值语句
3. 使用 `let` 绑定时

常见的 Deref 强制转换路径：
- `&String` → `&str`
- `&Vec<T>` → `&[T]`
- `&Box<T>` → `&T`

## 38.4 与其他智能指针的关系

`Rc<T>`、`Arc<T>`、`String` 等也都实现了 `Deref`，可以像普通引用一样使用：

```rust,playable
use std::rc::Rc;

fn main() {
    let s = Rc::new(String::from("hello"));
    println!("{}", s.len()); // Rc<String> 自动解引用调用 String::len()
    hello(&s); // Rc<String> 通过 Deref 强制转换为 &str
}
```

`String` 也实现了 `Deref<Target = str>`，因此 `&String` 可以自动转换为 `&str`。

## 38.5 为自定义类型实现 Deref

如果定义了一个智能指针类型，可以实现 `Deref` 让它像引用一样使用：

```rust,playable
use std::ops::Deref;

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

fn main() {
    let x = 5;
    let y = MyBox::new(x);
    assert_eq!(5, *y); // 解引用 MyBox，访问内部的 i32
}
```

## 38.6 Deref 与 Drop 的交互

注意：`Deref` 不会自动调用 `Drop`。当 `Box<T>` 离开作用域时，`Drop` 会释放堆内存。`Deref` 只是提供访问内部数据的方式，不影响所有权和生命周期。

## 38.7 练习

### 练习 1：Box 自动解引用

编写一个程序，创建 `Box<String>`，调用 `String` 的 `len()`、`is_empty()`、`contains()` 方法，验证自动解引用正常工作。

### 练习 2：Deref 强制转换

编写一个接受 `&str` 参数的函数，传入 `Box<String>` 和 `Rc<String>`，验证 Deref 强制转换自动将其转换为 `&str`。

### 练习 3：自定义智能指针

定义一个 `MyBox<T>` 结构体，实现 `Deref` trait，使其可以像普通引用一样解引用访问内部数据。

### 练习 4：Vec 到 slice 的转换

编写一个程序，创建 `Vec<i32>`，传递给一个接受 `&[i32]` 的函数，验证 `&Vec<T>` 到 `&[T]` 的 Deref 强制转换。

## 小结

- `Deref` trait 允许智能指针通过 `*` 解引用访问内部数据
- 实现 `Deref` 后，智能指针可以自动调用目标类型的方法（自动解引用）
- Deref 强制转换会在函数参数、赋值等场景中自动转换引用类型（如 `&Box<String>` → `&str`）
- `String`、`Box<T>`、`Rc<T>`、`Arc<T>` 等都实现了 `Deref`
- 为自定义类型实现 `Deref` 需要指定 `Target` 关联类型并实现 `deref()` 方法

## 参考

- [The Rust Programming Language - 通过 Deref trait 将智能指针当作常规引用处理](https://doc.rust-lang.org/book/ch15-02-deref.html)
- [Rust By Example - Deref](https://doc.rust-lang.org/rust-by-example/std/box/deref.html)
- [Rust 标准库文档 - Deref](https://doc.rust-lang.org/std/ops/trait.Deref.html)
