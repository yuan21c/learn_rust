# 第十四章：智能指针

智能指针是一种数据结构，其行为类似指针，但拥有额外的元数据和功能（如引用计数、内部可变性等）。Rust 标准库提供了多种智能指针，适用于不同场景。

本章主要讲解：`Box<T>`、`Deref` trait、`Drop` trait、`Rc<T>`/`Arc<T>` 引用计数、`Cell<T>`/`RefCell<T>` 内部可变性、`Weak<T>` 打破循环引用。

## 14.1 Box<T> 指向堆上数据

`Box<T>` 是最简单的智能指针，它将数据存储在堆上，栈上只保存一个指向堆数据的指针。`Box` 不带额外的性能开销，但允许你在以下场景使用：

1. 类型在编译时大小未知，但需要在需要确定大小的上下文中使用
2. 拥有大量数据并希望转移所有权但不复制数据
3. 想拥有一个值且只关心它的类型实现了特定 trait，而不是具体类型

```rust,playable
fn main() {
    let b = Box::new(5);
    println!("b = {}", b);
}
```

`Box` 实现了 `Deref` trait，所以可以像引用一样使用 `*` 解引用。`Box` 也实现了 `Drop` trait，当 `Box` 超出作用域时，堆上的数据会被自动清理。

## 14.2 通过 Deref trait 将智能指针当作常规引用处理

`Deref` trait 允许你重载解引用运算符 `*`。实现 `Deref` 的智能指针可以被当作普通引用使用，编译器会自动进行**Deref 强制多态（Deref coercion）**。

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

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn main() {
    let x = 5;
    let y = MyBox::new(x);

    assert_eq!(5, x);
    assert_eq!(5, *y); // 通过 Deref 自动解引用
}
```

### Deref 强制多态

当你将一个类型 `&MyBox<T>` 传递给需要 `&T` 的函数或方法时，Rust 会自动调用 `deref` 将其转换。这意味着你可以直接在智能指针上调用其内部类型的方法。

例如，`String` 实现了 `Deref<Target=str>`，所以你可以在 `&String` 上直接调用 `str` 的方法。

## 14.3 Drop trait 运行清理代码

`Drop` trait 允许你在值超出作用域时运行自定义代码。这对于释放资源（如文件句柄、网络连接）非常有用。

```rust,playable
struct CustomSmartPointer {
    data: String,
}

impl Drop for CustomSmartPointer {
    fn drop(&mut self) {
        println!("释放 CustomSmartPointer：{}", self.data);
    }
}

fn main() {
    let c = CustomSmartPointer {
        data: String::from("my stuff"),
    };
    let d = CustomSmartPointer {
        data: String::from("other stuff"),
    };
    println!("自定义智能指针已创建。");
    drop(c); // 主动释放
    println!("c 已被 drop。");
}
```

### 关键点

- `drop` 方法接收 `&mut self`
- 你不能直接调用 `drop(c)` 来提前释放，而应该使用 `std::mem::drop(c)` 函数（它本身就是一个普通函数，内部调用 `Drop::drop`）
- 变量按照声明的**相反顺序**被 drop（后声明的先 drop）

## 14.4 Rc<T> 与 Arc<T> 实现 1vN 所有权机制

大多数情况下，一个值只有一个所有者。但在某些场景中，一个值可能有多个所有者。`Rc<T>`（Reference Counted，引用计数）允许一个值有多个所有者。

`Rc<T>` 只能用于单线程场景。如果需要在多线程之间共享所有权，请使用 `Arc<T>`（Atomic Reference Counted）。

```rust,playable
use std::rc::Rc;

fn main() {
    let a = Rc::new(5);
    let b = Rc::clone(&a);
    let c = Rc::clone(&a);

    println!("a 的引用计数：{}", Rc::strong_count(&a)); // 3
    println!("b 的引用计数：{}", Rc::strong_count(&b)); // 3
    println!("c 的引用计数：{}", Rc::strong_count(&c)); // 3
}
```

### 关键点

- `Rc::clone(&a)` 不会深拷贝数据，只是增加引用计数
- `Rc::strong_count` 返回当前的强引用数量
- 当引用计数归零时，数据会被自动清理
- `Rc<T>` 的内容是不可变的。如果需要修改内部数据，需要结合 `RefCell<T>`（见 14.5）

## 14.5 Cell<T> 与 RefCell<T> 内部可变性

**内部可变性（Interior Mutability）** 是 Rust 中的一个设计模式，它允许你在即使持有不可变引用的情况下也能修改数据。这通过在运行时（而非编译时）检查借用规则来实现。

### Cell<T>

`Cell<T>` 适用于 `Copy` 类型，通过替换整个值来实现内部可变性。

### RefCell<T>

`RefCell<T>` 适用于非 `Copy` 类型，通过运行时借用检查实现内部可变性：

- `borrow()`：返回不可变引用 `Ref<T>`
- `borrow_mut()`：返回可变引用 `RefMut<T>`

如果在同一时间既有不可变借用又有可变借用，或者有多个可变借用，程序会在运行时 panic。

```rust,playable
use std::rc::Rc;
use std::cell::RefCell;

#[derive(Debug)]
enum List {
    Cons(Rc<RefCell<i32>>, Rc<List>),
    Nil,
}

use List::{Cons, Nil};

fn main() {
    let value = Rc::new(RefCell::new(5));

    let a = Rc::new(Cons(Rc::clone(&value), Rc::new(Nil)));
    let b = Cons(Rc::new(RefCell::new(6)), Rc::clone(&a));
    let c = Cons(Rc::new(RefCell::new(10)), Rc::clone(&a));

    *value.borrow_mut() += 10;

    println!("a 之后：{:?}", a);
    println!("b 之后：{:?}", b);
    println!("c 之后：{:?}", c);
}
```

### Box vs RefCell

| | Box<T> | RefCell<T> |
|---|--------|------------|
| 借用规则检查 | 编译期 | 运行时 |
| 可变性 | 不可变引用不可修改 | 不可变引用可修改（内部可变性） |
| 违规后果 | 编译错误 | 运行时 panic |

## 14.6 Weak<T> 与循环引用

`Rc<T>` 会引发**循环引用**问题：如果两个 `Rc` 指针互相引用，引用计数永远不会归零，导致内存泄漏。

`Weak<T>` 是 `Rc<T>` 的弱引用版本，它不增加强引用计数。当强引用计数归零时，即使还有 `Weak` 引用，数据也会被清理。`Weak<T>` 必须通过 `upgrade()` 方法转换回 `Rc<T>` 才能访问数据，如果数据已被释放，`upgrade()` 返回 `None`。

```rust,playable
use std::rc::{Rc, Weak};

struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}
```

在树形结构中，子节点使用 `Rc` 指向父节点，父节点使用 `Weak` 指向子节点，可以避免循环引用。

## 14.4 练习题

### 练习 1：自定义 Box

实现一个简化版的 `MyBox<T>` 结构体，支持：
- `new(x: T)` 创建实例
- 实现 `Deref` trait 使其可以像普通引用一样解引用

在 `main` 函数中验证 `*my_box` 能够正确访问内部值。

### 练习 2：自动清理资源

编写一个结构体 `FileHandle`，模拟打开一个文件。为其实现 `Drop` trait，在 `drop` 方法中打印“文件已关闭”。在 `main` 中创建两个实例，观察 drop 的顺序。

### 练习 3：引用计数共享数据

使用 `Rc<RefCell<i32>>` 创建一个共享的可变计数器。创建三个 `Rc` 指针指向同一个 `RefCell`，通过其中一个指针修改值，然后通过其他指针读取修改后的值，验证数据是共享的。

### 练习 4：使用 Weak 打破循环引用

编写一个简单的树形结构：`Node` 结构体包含 `value: i32`、`children: Vec<Rc<Node>>` 和 `parent: RefCell<Weak<Node>>`。创建一个父节点和两个子节点，子节点的 `parent` 字段指向父节点的 `Weak` 引用。验证父节点被 drop 后，子节点仍可通过 `upgrade()` 访问（或在适当设计下避免内存泄漏）。
