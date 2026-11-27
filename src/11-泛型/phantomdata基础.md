# 附录：PhantomData 基础

> **本章深度**：L2 核心机制
> **前置要求**：第 11 章 泛型、第 12 章 Trait、第 13 章 生命周期
> **require**：Rust 1.0+
> **后续关联**：第 15 章 Rc/Arc/Weak、第 17 章 Pin/Unpin、第 22 章 Unsafe Rust、专题库/变体与类型系统高级

---

PhantomData 是 Rust 中一个特殊的零大小类型（ZST），用于在类型系统中"标记"某个类型参数的存在，而不实际存储该类型的数据。它常用于：
- 标记所有权关系
- 控制协变/逆变/不变性
- 满足 Drop Check 要求
- 影响 Send/Sync 自动实现

---

## 为什么需要 PhantomData？

### 核心问题：类型参数未使用

当结构体拥有泛型参数 `T`，但字段中**没有直接使用 `T`** 时，编译器会报错：

```rust,compile_fail
struct Holder<T> {
    value: String,
    // T 未在任何字段中使用！
}
```

编译器无法推断 `T` 的相关性，也无法正确推导 `Send`/`Sync`/`Drop` 等自动 trait。

### 解决方案：PhantomData

```rust
use std::marker::PhantomData;

struct Holder<T> {
    value: String,
    _marker: PhantomData<T>, // 标记 T 的存在
}

fn main() {
    let h: Holder<i32> = Holder {
        value: String::from("hello"),
        _marker: PhantomData,
    };
}
```

---

## 三大核心用法

### 1. 标记所有权

当结构体**逻辑上拥有** `T` 类型的数据，但实际存储的是指针/句柄：

```rust
use std::marker::PhantomData;
use std::ptr::NonNull;

struct MyVec<T> {
    ptr: NonNull<T>,
    length: usize,
    capacity: usize,
    _marker: PhantomData<T>, // 表示 MyVec 拥有 T 类型的数据
}
```

没有 `_marker`，编译器无法知道 `MyVec<T>` 拥有 `T`，导致 Drop Check 错误。

---

### 2. 影响 Send/Sync 自动 trait

`PhantomData<T>` 会使包含它的结构体继承 `T` 的 `Send` 和 `Sync` 特性：

```rust
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::Arc;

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
    // require_send(w); // 编译错误：Wrapper<Rc<i32>> 不是 Send
}

// 改用 Arc
let w2: Wrapper<Arc<i32>> = Wrapper {
    value: String::from("test"),
    _marker: PhantomData,
};
require_send(w2); // OK：Arc<i32> 是 Send
```

---

### 3. 控制变体

| PhantomData 形式 | 变体性 | 适用场景 |
|------------------|--------|----------|
| `PhantomData<T>` | 协变 | 只读拥有、共享引用语义 |
| `PhantomData<*mut T>` | 不变 | 可变拥有、独占访问语义 |
| `PhantomData<*const T>` | 协变 | 只读引用语义 |
| `PhantomData<fn(T)>` | 逆变 | 回调函数参数位置 |

#### 实战决策指南

```rust
// 场景 1：只读共享所有权 → 协变
struct ReadOnlyWrapper<T> {
    data: *const T,
    _marker: PhantomData<T>, // 协变：允许 &long 传给 &short
}

// 场景 2：独占可变所有权 → 不变
struct UniqueWrapper<T> {
    data: *mut T,
    _marker: PhantomData<*mut T>, // 不变：防止协变导致的安全漏洞
}

// 场景 3：回调函数参数 → 逆变
struct Callback<F> {
    f: F,
    _marker: PhantomData<fn(F)>, // 逆变：fn(&'static) <: fn(&'short)
}
```

### 常见错误

```rust
// 错误：本应不变却用协变
struct BadUnique<T> {
    ptr: *mut T,
    _marker: PhantomData<T>, // 协变！允许 BadUnique<&'static> 传给 BadUnique<&'short>
}

// 正确：使用不变标记
struct GoodUnique<T> {
    ptr: *mut T,
    _marker: PhantomData<*mut T>, // 不变
}
```

---

## PhantomData 变体性对 Send/Sync 的影响

| PhantomData 形式 | `T: Send` → 结构体 Send? | `T: Sync` → 结构体 Sync? |
|------------------|--------------------------|--------------------------|
| `PhantomData<T>` | ✅ 是 | ✅ 是 |
| `PhantomData<*mut T>` | ❌ 否 | ❌ 否 |
| `PhantomData<*const T>` | ✅ 是 | ✅ 是 |
| `PhantomData<fn(T)>` | ❌ 否 | ❌ 否 |

---

## 代价与边界

| 维度 | 说明 |
|------|------|
| 内存 | 零开销（ZST，零大小类型） |
| 运行时 | 无任何开销，编译期完全消失 |
| 编译期 | 极小开销 |

---

## 练习

### 练习 1：基本 PhantomData

定义一个结构体 `Wrapper<T>`，包含一个 `String` 字段和一个 `PhantomData<T>` 字段。创建 `Wrapper<i32>` 和 `Wrapper<String>` 实例，确认可以正常编译。

### 练习 2：Send 特性传播

定义一个包含 `PhantomData<Rc<i32>>` 的结构体，确认它不是 `Send` 的；将 `PhantomData<Rc<i32>>` 改为 `PhantomData<Arc<i32>>`，确认它变成了 `Send`。

### 练习 3：无 PhantomData 的编译错误

定义一个结构体，包含泛型参数 `T` 但没有任何字段使用 `T`，也不使用 `PhantomData<T>`。尝试创建该结构体的实例，观察编译错误；添加 `PhantomData<T>` 修复。

### 练习 4：自定义智能指针

编写一个简化的智能指针 `MyBox<T>`，包含一个裸指针 `*mut T` 和 `PhantomData<T>`，理解 `PhantomData<T>` 如何表示所有权。

---

## 小结

- `PhantomData<T>` 是零大小类型，不占用内存
- 用于在类型系统中"携带"类型 `T` 的信息，而不实际持有 `T` 的值
- 常用场景：泛型参数未在字段中使用、标记所有权、影响 Send/Sync、控制变体
- 无性能开销，可放心使用

---

## 参考

- [Rust 标准库文档 - PhantomData](https://doc.rust-lang.org/std/marker/struct.PhantomData.html)
- [The Rust Nomicon - PhantomData](https://doc.rust-lang.org/nomicon/exotic-sizes.html#phantomdata)
- [Rust By Example - PhantomData](https://doc.rust-lang.org/rust-by-example/trait/phantom.html)