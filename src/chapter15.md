# 第十五章：循环引用与自引用

本章介绍两个与内存管理和引用相关的进阶话题：如何使用 `Weak<T>` 打破 `Rc<T>` 的循环引用，以及如何使用 `Pin` 和 `Unpin` 处理自引用类型和固定内存。

## 15.1 Weak 打破循环引用

`Rc<T>` 提供了多所有权机制，但如果两个 `Rc` 指针互相引用，就会形成**循环引用（Reference Cycle）**：引用计数永远不会归零，导致内存泄漏。

### 循环引用的问题

```rust
use std::rc::Rc;
use std::cell::RefCell;

struct Node {
    value: i32,
    parent: RefCell<Option<Rc<Node>>>,  // 指向父节点
    children: RefCell<Vec<Rc<Node>>>,   // 指向子节点
}

fn main() {
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(None),
        children: RefCell::new(vec![]),
    });

    let branch = Rc::new(Node {
        value: 5,
        parent: RefCell::new(None),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });

    // 让 leaf 指回 branch，形成循环引用
    *leaf.parent.borrow_mut() = Some(Rc::clone(&branch));
}
```

在这个例子中，`branch` 的子节点列表包含 `leaf`，而 `leaf` 的 `parent` 包含 `branch`。两者互相持有 `Rc` 引用，即使 `main` 函数结束，引用计数也永远不会归零，内存泄漏。

### 使用 Weak<T> 解决

`Weak<T>` 是 `Rc<T>` 的弱引用版本，**不增加强引用计数**。当强引用计数归零时，数据会被清理，即使还有 `Weak` 引用存在。

```rust,playable
use std::rc::{Rc, Weak};
use std::cell::RefCell;

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,  // 弱引用，不增加强引用计数
    children: RefCell<Vec<Rc<Node>>>,
}

fn main() {
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });

    println!("leaf parent = {:?}", leaf.parent.borrow().upgrade()); // None，还没有父节点
    println!(
        "leaf strong = {}, weak = {}",
        Rc::strong_count(&leaf),
        Rc::weak_count(&leaf),
    );

    let branch = Rc::new(Node {
        value: 5,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });

    // 让 leaf 的 parent 指向 branch，使用 Weak 避免循环引用
    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);

    println!("leaf parent = {:?}", leaf.parent.borrow().upgrade()); // Some(branch)
    println!(
        "branch strong = {}, weak = {}",
        Rc::strong_count(&branch),
        Rc::weak_count(&branch),
    );

    println!(
        "leaf strong = {}, weak = {}",
        Rc::strong_count(&leaf),
        Rc::weak_count(&leaf),
    );
}
```

### 关键点

- `Rc::downgrade(&rc)` 创建一个指向 `Rc` 数据的 `Weak` 引用
- `weak.upgrade()` 尝试将 `Weak` 转换回 `Rc`，如果原数据已被释放则返回 `None`
- `Rc::strong_count` 返回强引用数量，`Rc::weak_count` 返回弱引用数量
- 当强引用计数为 0 时，数据被清理；此时 `Weak::upgrade()` 会返回 `None`

## 15.2 结构体中的自引用

**自引用结构体**是指结构体中包含一个引用，该引用指向结构体自身的另一部分数据。例如：

```rust
struct TextHolder {
    text: String,
    slice: &str, // 指向 self.text 的一部分
}
```

这种结构在 Rust 中很难直接创建，因为：
1. `text` 移动时，`slice` 会变成悬垂引用
2. 借用检查器无法证明引用始终有效

要实现自引用结构体，通常需要结合 `Pin` 和 `unsafe` 代码，这比较复杂，我们在第十七章（不安全 Rust）中会更详细地讨论。

## 15.3 Pin 与 Unpin：固定内存与自引用类型

### Pin 基本概念

`Pin<P>` 是一个封装器，它保证被包装的数据**不会在内存中移动**。一旦数据被 `Pin`，它的内存地址在整个生命周期内保持不变。

`Pin` 主要用于两个场景：
1. **自引用类型**：结构体内部包含指向自身的引用，数据不能移动，否则引用会失效
2. **异步编程**：`Future` 状态机可能包含自引用，需要在 `await` 之间保持内存地址稳定

### Unpin trait

大多数类型实现了 `Unpin` trait，表示它们可以安全地在内存中移动。未实现 `Unpin` 的类型（如包含自引用的结构体）需要通过 `Pin` 来固定。

```rust,playable
use std::pin::Pin;

fn main() {
    let mut x = 5;
    let pinned = Pin::new(&mut x);
    println!("pinned value = {}", *pinned); // 可以通过解引用访问值
}
```

### 在异步编程中的作用

在第十六章（异步编程）中，你会看到 `Pin` 与 `Unpin` 是异步运行时的核心概念。`Future` 在被 `await` 时可能暂停，此时它的状态可能包含自引用，必须固定在内存中，否则在继续执行时引用会失效。

## 15.4 练习题

### 练习 1：验证 Weak 不增加强引用计数

编写一个程序，创建一个 `Rc<Node>`，然后创建多个 `Weak<Node>` 指向它。打印 `Rc::strong_count` 和 `Rc::weak_count`，验证：
- 创建 `Weak` 后，`strong_count` 不变，`weak_count` 增加
- 调用 `Weak::upgrade()` 可以获取 `Option<Rc<Node>>`

### 练习 2：树形结构中的父子引用

编写一个树形结构，每个节点包含：
- `value: i32`
- `children: Vec<Rc<Node>>`（父节点拥有子节点）
- `parent: RefCell<Weak<Node>>`（子节点弱引用父节点）

创建一个根节点和两个子节点，建立父子关系。验证：
- 子节点可以通过 `parent.borrow().upgrade()` 访问父节点
- 父节点被 drop 时，不会因为子节点的 `Weak` 引用而内存泄漏

### 练习 3：Pin 的基本使用

编写一个程序，使用 `Pin::new(&mut x)` 固定一个可变变量，然后通过 `Pin` 解引用修改它的值。观察编译器是否允许你移动被 Pin 的变量。

### 练习 4：自引用结构体尝试

尝试编写一个包含字符串和指向该字符串切片的结构体：

```rust
struct TextHolder {
    text: String,
    slice: &str,
}
```

观察编译器报什么错，然后思考：为什么 Rust 不允许直接创建这种自引用结构体？什么条件下可以安全地创建？
