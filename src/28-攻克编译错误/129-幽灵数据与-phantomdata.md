# 第 129 章 章：幽灵数据与 PhantomData

&gt; **本章目标**：理解“幽灵数据”（phantom data）的概念，掌握 `std::marker::PhantomData<T>` 的用法，理解 PhantomData 在类型系统中的作用（标记类型所有权、Send/Sync、Drop 等自动 trait），能正确在自定义类型中使用 PhantomData。

`PhantomData<T>` 是一个占位符类型，不占用任何内存，但能在类型系统中“携带”类型 `T` 的信息。它主要用于那些在类型签名中需要引用某个类型，但实际值中不存储该类型数据的场景。

## 129.1 什么是 PhantomData

`std::marker::PhantomData<T>` 是一个零大小类型（ZST），不占用任何内存。它的唯一作用是在类型系统中表达“对类型 `T` 的引用关系”，而不实际持有 `T` 的值。

```rust
use std::marker::PhantomData;

struct MyStruct<T> {
    data: String,
    _marker: PhantomData<T>, // 表示 MyStruct 与类型 T 相关，但不持有 T 的值
}
```

## 129.2 常见使用场景

### 场景 1：类型参数未在字段中使用

当结构体的泛型参数 `T` 没有出现在任何字段的类型中时，Rust 无法推断 `T` 的相关性（variance），也无法正确推断 `Send`/`Sync`/`Drop` 等自动 trait。此时需要 `PhantomData<T>` 来“携带” `T`。

```rust,playable
use std::marker::PhantomData;

// 这里 T 没有出现在任何字段中，需要 PhantomData
struct Holder<T> {
    value: String,
    _marker: PhantomData<T>,
}

fn main() {
    let h: Holder<i32> = Holder {
        value: String::from("hello"),
        _marker: PhantomData,
    };
}
```

### 场景 2：标记所有权（Ownership）

如果一个结构体从逻辑上“拥有”某个类型 `T` 的数据（但实际存储的是指针或句柄），可以使用 `PhantomData<T>` 来告诉编译器：这个结构体拥有 `T`，因此在它被释放时，`T` 也应该被视为被释放。

这会影响 `Drop` 检查（drop check）和 `Send`/`Sync` 自动 trait 的推断。

```rust,playable
use std::marker::PhantomData;
use std::ptr::NonNull;

struct MyVec<T> {
    ptr: NonNull<T>,
    length: usize,
    capacity: usize,
    _marker: PhantomData<T>, // 表示 MyVec 拥有 T 类型的数据
}
```

没有 `_marker`，编译器无法知道 `MyVec<T>` 是否拥有 `T`，可能导致 drop check 错误。

### 场景 3：影响 Send/Sync 自动 trait

`PhantomData<T>` 会使包含它的结构体继承 `T` 的 `Send` 和 `Sync` 特性：

- 如果 `T: Send`，则 `Wrapper<T>: Send`
- 如果 `T: Sync`，则 `Wrapper<T>: Sync`

```rust,playable
use std::marker::PhantomData;
use std::rc::Rc;

struct Wrapper<T> {
    value: String,
    _marker: PhantomData<T>,
}

// Rc<T> 不是 Send，所以 Wrapper<Rc<i32>> 也不是 Send
fn require_send<T: Send>(t: T) {}

fn main() {
    let w: Wrapper<Rc<i32>> = Wrapper {
        value: String::from("test"),
        _marker: PhantomData,
    };
    // require_send(w); // 错误：Wrapper<Rc<i32>> 不是 Send
}
```

如果不使用 `PhantomData<Rc<i32>>`，编译器会认为 `Wrapper` 与 `Rc` 无关，可能错误地推断它是 `Send` 的。

## 129.3 PhantomData 的变体

除了 `PhantomData<T>`，还有两个相关的类型：

| 类型 | 作用 |
|------|------|
| `PhantomData<T>` | 表示拥有 `T`，影响 `Send`/`Sync`/`Drop` |
| `PhantomData<*mut T>` | 表示修改 `T`，不影响 `Send`（因为裸指针不是 `Send`） |
| `PhantomData<*const T>` | 表示只读引用 `T`，使类型变为 `Sync` |

通常 `PhantomData<T>` 最常用，除非有特殊的变体需求。

## 129.4 PhantomData 的代价

`PhantomData<T>` 是零大小类型（ZST），不占用任何内存，也不会影响结构体的内存布局。因此可以放心使用，无需担心性能或内存开销。

## 129.5 练习

### 练习 1：基本 PhantomData

定义一个结构体 `Wrapper<T>`，包含一个 `String` 字段和一个 `PhantomData<T>` 字段。创建 `Wrapper<i32>` 和 `Wrapper<String>` 实例，确认可以正常编译。

### 练习 2：Send 特性传播

定义一个包含 `PhantomData<Rc<i32>>` 的结构体，确认它不是 `Send` 的；将 `PhantomData<Rc<i32>>` 改为 `PhantomData<Arc<i32>>`，确认它变成了 `Send`。

### 练习 3：无 PhantomData 的编译错误

定义一个结构体，包含泛型参数 `T` 但没有任何字段使用 `T`，也不使用 `PhantomData<T>`。尝试创建该结构体的实例，观察编译错误；添加 `PhantomData<T>` 修复。

### 练习 4：自定义智能指针

编写一个简化的智能指针 `MyBox<T>`，包含一个裸指针 `*mut T` 和 `PhantomData<T>`，理解 `PhantomData<T>` 如何表示所有权。

## 小结

- `PhantomData<T>` 是零大小类型，不占用内存
- 用于在类型系统中“携带”类型 `T` 的信息，而不实际持有 `T` 的值
- 常用场景：泛型参数未在字段中使用、标记所有权、影响 `Send`/`Sync` 自动 trait
- `PhantomData<T>` 会使包含它的结构体继承 `T` 的 `Send`/`Sync` 特性
- 无性能开销，可放心使用

## 参考

- [Rust 标准库文档 - PhantomData](https://doc.rust-lang.org/std/marker/struct.PhantomData.html)
- [The Rust Nomicon - PhantomData](https://doc.rust-lang.org/nomicon/exotic-sizes.html#phantomdata)
- [Rust By Example - PhantomData](https://doc.rust-lang.org/rust-by-example/trait/phantom.html)
