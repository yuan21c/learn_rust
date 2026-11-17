# 第 47 章 章：Cell&lt;T&gt; 与 RefCell&lt;T&gt; 内部可变性

&gt; **本章目标**：理解内部可变性（Interior Mutability）的概念，掌握 `Cell<T>` 和 `RefCell<T>` 的用法与区别，理解 `Cell` 适用于 `Copy` 类型、`RefCell` 适用于非 `Copy` 类型，掌握 `RefCell` 的运行时借用检查与 `borrow()`/`borrow_mut()` 方法，能在需要通过不可变引用修改数据时使用内部可变性。

Rust 的借用规则规定：在任意给定时间，要么有多个不可变引用，要么有且只有一个可变引用。但在某些场景下，需要通过不可变引用修改数据（例如修改一个缓存、修改一个计数器），这就需要**内部可变性**。

`Cell<T>` 和 `RefCell<T>` 是 Rust 标准库提供的内部可变性类型，它们允许在不可变引用下修改数据，但将借用检查从编译期推迟到运行期。

## 41.1 内部可变性概述

内部可变性是指：即使持有不可变引用，也可以修改数据。这在编译期无法通过借用检查的情况下，通过运行时检查来保证安全。

| 类型 | 适用场景 | 检查时机 | 适用数据 |
|------|---------|---------|---------|
| `Cell<T>` | 简单值的替换 | 编译期（无运行时开销） | `Copy` 类型（如整数、布尔值） |
| `RefCell<T>` | 复杂数据的可变借用 | 运行时 | 任意类型 |

## 41.2 Cell&lt;T&gt;

`Cell<T>` 允许在不可变引用下替换内部值。它适用于实现了 `Copy` trait 的类型（如整数、浮点数、布尔值、字符）。

```rust,playable
use std::cell::Cell;

fn main() {
    let c = Cell::new(5);
    let c_ref = &c; // 不可变引用
    
    c_ref.set(10); // 通过不可变引用修改值
    println!("{}", c_ref.get()); // 10
}
```

### Cell 的常用方法

| 方法 | 说明 |
|------|------|
| `new(value: T)` | 创建 Cell |
| `set(&self, value: T)` | 替换内部值 |
| `get(&self) -> T` | 返回内部值的副本（要求 T: Copy） |
| `replace(&self, value: T) -> T` | 替换并返回旧值 |
| `into_inner(self) -> T` | 取出内部值，消耗 Cell |

### 示例：修改计数器

```rust,playable
use std::cell::Cell;

fn main() {
    let counter = Cell::new(0);
    
    let increment = || {
        let current = counter.get();
        counter.set(current + 1);
    };
    
    increment();
    increment();
    println!("{}", counter.get()); // 2
}
```

`counter` 是不可变的（没有 `mut`），但通过 `Cell` 的 `set` 和 `get` 方法，仍然可以修改其值。

## 41.3 RefCell&lt;T&gt;

`RefCell<T>` 适用于非 `Copy` 类型，通过运行时借用检查来保证安全。它提供 `borrow()` 和 `borrow_mut()` 方法，分别返回不可变引用和可变引用的智能指针（`Ref<T>` 和 `RefMut<T>`）。

```rust,playable
use std::cell::RefCell;

fn main() {
    let c = RefCell::new(5);
    
    let borrowed = c.borrow(); // 不可变借用
    println!("{}", *borrowed);
    
    let borrowed_mut = c.borrow_mut(); // 可变借用
    *borrowed_mut += 10;
    println!("{}", *borrowed_mut);
}
```

### RefCell 的常用方法

| 方法 | 说明 |
|------|------|
| `new(value: T)` | 创建 RefCell |
| `borrow(&self) -> Ref<T>` | 不可变借用，运行时检查 |
| `borrow_mut(&self) -> RefMut<T>` | 可变借用，运行时检查 |
| `try_borrow(&self) -> Result<Ref<T>, BorrowError>` | 尝试不可变借用，不 panic |
| `try_borrow_mut(&self) -> Result<RefMut<T>, BorrowMutError>` | 尝试可变借用，不 panic |
| `into_inner(self) -> T` | 取出内部值 |

### 运行时借用检查

`RefCell` 在运行时跟踪当前的借用状态：
- 如果调用 `borrow()` 时已有可变借用，会 panic
- 如果调用 `borrow_mut()` 时已有任何借用，会 panic

```rust,playable
use std::cell::RefCell;

fn main() {
    let c = RefCell::new(5);
    
    let b1 = c.borrow();
    let b2 = c.borrow(); // 多个不可变借用，可以
    
    // let b3 = c.borrow_mut(); // 错误：已有不可变借用，会 panic
    
    drop(b1);
    drop(b2);
    
    let b3 = c.borrow_mut(); // 之前的借用都结束后，可以可变借用
    *b3 += 10;
}
```

## 41.4 Cell vs RefCell：如何选择

| 特性 | Cell&lt;T&gt; | RefCell&lt;T&gt; |
|------|---------|-----------|
| 适用类型 | Copy 类型 | 任意类型 |
| 运行时开销 | 无 | 有（维护借用状态） |
| 借用检查 | 无（直接替换） | 运行时检查，违规会 panic |
| 返回方式 | 值拷贝 | 引用智能指针（Ref/RefMut） |

**选择建议**：
- 如果类型实现了 `Copy`，且只需要替换整个值，优先使用 `Cell<T>`
- 如果类型不实现 `Copy`，或需要获取内部数据的引用，使用 `RefCell<T>`

## 41.5 常见使用场景

### 场景 1：修改不可变引用中的数据

模拟对象中的可变计数器：

```rust,playable
use std::cell::Cell;

struct SomeStruct {
    value: Cell<i32>,
}

fn main() {
    let s = SomeStruct { value: Cell::new(0) };
    s.value.set(10); // 通过不可变引用修改
    println!("{}", s.value.get());
}
```

### 场景 2：Rc&lt;RefCell&lt;T&gt;&gt; 共享可变数据

结合 `Rc` 和 `RefCell`，实现多所有者共享可变数据：

```rust,playable
use std::rc::Rc;
use std::cell::RefCell;

fn main() {
    let data = Rc::new(RefCell::new(5));
    
    let data2 = Rc::clone(&data);
    *data2.borrow_mut() += 10;
    
    println!("{}", data.borrow()); // 15
}
```

这个模式在需要多个部分共享并修改同一数据时非常有用。

## 41.5 练习

### 练习 1：Cell 基础

编写一个程序，创建 `Cell::new(0)`，通过不可变引用多次调用 `set()` 和 `get()`，修改并读取值，验证内部可变性。

### 练习 2：RefCell 运行时检查

编写一个程序，创建 `RefCell::new(vec![1, 2, 3])`，尝试在持有不可变借用的同时调用 `borrow_mut()`，观察运行时 panic。

### 练习 3：不可变结构体中的可变字段

定义一个结构体，包含一个 `Cell<i32>` 字段，通过不可变引用修改该字段，验证 `Cell` 允许在不可变结构体中修改数据。

### 练习 4：Rc&lt;RefCell&lt;T&gt;&gt; 共享可变数据

使用 `Rc<RefCell<Vec<i32>>>`，在多个变量间共享一个可变的向量，通过不同的 `Rc` 克隆修改向量内容，确认所有克隆都能看到修改。

## 小结

- 内部可变性允许在不可变引用下修改数据
- `Cell<T>` 适用于 `Copy` 类型，无运行时开销，直接替换值
- `RefCell<T>` 适用于任意类型，运行时借用检查，违规会 panic
- `borrow()` 返回不可变引用，`borrow_mut()` 返回可变引用
- `Cell` 无运行时开销，`RefCell` 有运行时开销
- 常与 `Rc` 结合使用，实现多所有者共享可变数据（`Rc<RefCell<T>>`）

## 参考

- [The Rust Programming Language - Cell&lt;T&gt; 与 RefCell&lt;T&gt; 内部可变性](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html)
- [Rust By Example - Cell](https://doc.rust-lang.org/rust-by-example/std/cell.html)
- [Rust 标准库文档 - Cell](https://doc.rust-lang.org/std/cell/struct.Cell.html)
- [Rust 标准库文档 - RefCell](https://doc.rust-lang.org/std/cell/struct.RefCell.html)
