# 第 48 章 章：Weak&lt;T&gt; 与循环引用

&gt; **本章目标**：理解引用计数的循环引用问题，掌握 `Weak<T>` 弱引用的概念与用法，掌握 `Rc::downgrade()` 创建弱引用、`Weak::upgrade()` 尝试升级为强引用，理解 `Weak` 不增加强引用计数、如何打破循环引用，能使用 `Rc<RefCell<T>>` 与 `Weak<RefCell<T>>` 组合构建树形和图形结构。

`Rc<T>` 和 `Arc<T>` 的引用计数在存在循环引用时会导致内存泄漏：两个或多个值互相引用，引用计数永远不会归零，数据无法被释放。`Weak<T>` 弱引用通过不增加强引用计数来打破这个循环。

## 48.1 循环引用的问题

考虑一个树形结构，每个节点有一个指向父节点的指针和一组指向子节点的指针：

```rust,playable
use std::rc::Rc;
use std::cell::RefCell;

struct Node {
    value: i32,
    parent: RefCell<Option<Rc<Node>>>, // 父节点
    children: RefCell<Vec<Rc<Node>>>,   // 子节点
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
    
    *leaf.parent.borrow_mut() = Some(Rc::clone(&branch));
    // 现在 leaf 和 branch 互相引用：branch.children 包含 leaf，leaf.parent 指向 branch
    // 引用计数永远不会归零，内存泄漏！
}
```

在这个例子中，`branch` 的 `children` 包含 `leaf`（强引用），`leaf` 的 `parent` 指向 `branch`（也强引用）。两者的引用计数都至少为 1，即使 `main` 函数结束，它们也不会被释放，造成内存泄漏。

## 48.2 Weak&lt;T&gt; 弱引用

`Weak<T>` 是 `Rc<T>` 的弱引用版本。弱引用**不增加**强引用计数，只增加弱引用计数。当强引用计数归零时，数据会被释放，即使还有弱引用存在。

### 创建弱引用

使用 `Rc::downgrade(&rc)` 创建指向 `Rc` 数据的弱引用：

```rust,playable
use std::rc::{Rc, Weak};

fn main() {
    let a = Rc::new(String::from("hello"));
    let weak_a = Rc::downgrade(&a); // 创建弱引用
    
    println!("a 的强引用计数：{}", Rc::strong_count(&a)); // 1
    println!("a 的弱引用计数：{}", Rc::weak_count(&a)); // 1
}
```

### 升级弱引用

弱引用不能直接访问数据，需要先使用 `upgrade()` 尝试将其升级为强引用。如果数据仍然存在，返回 `Some<Rc<T>>`；如果数据已被释放，返回 `None`：

```rust,playable
use std::rc::{Rc, Weak};

fn main() {
    let a = Rc::new(String::from("hello"));
    let weak_a = Rc::downgrade(&a);
    
    if let Some(strong_a) = weak_a.upgrade() {
        println!("{}", strong_a); // 可以访问数据
    }
    
    drop(a); // 释放 a
    
    match weak_a.upgrade() {
        Some(_) => println!("数据仍然存在"),
        None => println!("数据已被释放"), // 这里会打印
    }
}
```

## 48.3 使用 Weak 打破循环引用

在循环引用场景中，将其中一个方向的引用改为弱引用，即可打破循环。通常将“子指向父”的引用设为弱引用，因为从逻辑上讲，子节点不拥有父节点，父节点拥有子节点。

```rust,playable
use std::rc::{Rc, Weak};
use std::cell::RefCell;

struct Node {
    value: i32,
    parent: RefCell<Option<Weak<Node>>>, // 弱引用父节点
    children: RefCell<Vec<Rc<Node>>>,     // 强引用子节点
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
    
    *leaf.parent.borrow_mut() = Some(Rc::downgrade(&branch)); // 弱引用父节点
    
    // branch 可以通过 leaf 访问子节点
    println!("branch 的子节点数：{}", branch.children.borrow().len());
    
    // leaf 可以通过 upgrade 访问父节点
    if let Some(parent) = leaf.parent.borrow().upgrade() {
        println!("leaf 的父节点值：{}", parent.value);
    }
    
    drop(branch); // branch 被释放
    
    match leaf.parent.borrow().upgrade() {
        Some(_) => println!("父节点仍然存在"),
        None => println!("父节点已被释放"), // branch 已释放，这里会打印
    }
}
```

### 为什么把 parent 设为 Weak？

从所有权角度看：
- 父节点拥有子节点（`children` 是 `Vec<Rc<Node>>`，强引用）
- 子节点不拥有父节点（`parent` 是 `Weak<Node>`，弱引用）

如果把两者都设为强引用，就会形成循环，导致内存泄漏。将子→父方向设为弱引用，打破了循环。

## 48.4 强引用计数 vs 弱引用计数

| 计数类型 | 含义 | 何时增加 | 何时减少 | 归零时的行为 |
|---------|------|---------|---------|-------------|
| 强引用计数（strong count） | 拥有数据的所有者数量 | `Rc::clone`、`Rc::new` | `Rc` 离开作用域 | 归零时数据被释放 |
| 弱引用计数（weak count） | 弱引用的数量 | `Rc::downgrade` | `Weak` 离开作用域 | 不影响数据释放 |

弱引用计数为 0 时不会触发任何操作；只有强引用计数归零才会释放数据。

## 48.5 常见使用场景

| 场景 | Weak 的作用 |
|------|-----------|
| 树形结构（父子节点） | 子节点指向父节点用 Weak |
| 图形结构（节点间环引用） | 某些边用 Weak 打破环 |
| 缓存系统 | 缓存条目用 Weak，避免阻止数据释放 |
| 观察者模式 | 观察者持有 Weak，避免阻止被观察者释放 |

## 48.6 练习

### 练习 1：Weak 基础

编写一个程序，创建 `Rc::new(5)`，使用 `Rc::downgrade` 创建弱引用，打印强引用计数和弱引用计数，然后调用 `upgrade()` 访问数据。

### 练习 2：循环引用导致内存泄漏

创建两个互相引用的结构体（使用 `Rc<RefCell<>>`），不使用 `Weak`，观察程序结束时数据是否被释放（可以在 `Drop` 中打印信息确认）。

### 练习 3：使用 Weak 打破循环

将练习 2 中的一方改为 `Weak` 引用，确认数据现在可以正常释放。

### 练习 4：树形结构

创建一个包含父子关系的树形结构，子节点通过 `Weak` 引用父节点，父节点通过 `Rc` 引用子节点。遍历树并打印所有节点值，验证子节点可以通过 `upgrade()` 访问父节点。

## 小结

- `Rc<T>` 和 `Arc<T>` 的循环引用会导致内存泄漏，因为引用计数永远不会归零
- `Weak<T>` 是弱引用，不增加强引用计数
- 使用 `Rc::downgrade(&rc)` 创建弱引用，`Weak::upgrade()` 尝试升级为强引用
- 在循环引用场景中，将子→父方向设为 Weak，打破循环
- 强引用计数归零时数据被释放，弱引用计数不影响数据释放

## 参考

- [The Rust Programming Language - Weak&lt;T&gt; 与循环引用](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html)
- [Rust By Example - Rc Weak](https://doc.rust-lang.org/rust-by-example/std/rc/weak.html)
- [Rust 标准库文档 - Weak](https://doc.rust-lang.org/std/rc/struct.Weak.html)
