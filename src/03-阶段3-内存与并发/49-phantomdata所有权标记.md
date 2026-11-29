# 第 49 章：PhantomData 所有权标记

> **本章深度**：L2 核心机制
> **前置要求**：第 11 章 泛型、第 15 章 Rc/Arc/Weak、第 17 章 Pin/Unpin
> **require**：Rust 1.0+
> **后续关联**：第 22 章 Unsafe Rust、专题库/变体与类型系统高级

---

在智能指针和自引用结构体中，`PhantomData<T>` 常用于**标记所有权关系**，告诉编译器："这个结构体在逻辑上拥有 `T` 类型的数据"。

---

## 为什么需要标记所有权？

### 核心问题：Drop Check

当结构体包含裸指针（`*mut T`、`*const T`）或仅包含 `PhantomData` 时，编译器无法自动推断该结构体是否"拥有" `T` 类型的数据。这会影响：

1. **Drop Check**：析构函数运行时，是否需要先 drop 被引用的数据
2. **Send/Sync 推导**：是否自动实现 `Send`/`Sync`
3. **变体推导**：协变/逆变/不变性推导

---

## 标记所有权的标准模式

### 模式 1：裸指针 + PhantomData<T>

```rust
use std::marker::PhantomData;
use std::ptr::NonNull;

struct MyVec<T> {
    ptr: NonNull<T>,
    length: usize,
    capacity: usize,
    _marker: PhantomData<T>, // 关键：标记拥有 T 类型数据
}
```

没有 `_marker`，编译器会报错：
```
error[E0392]: parameter `T` is never used
```

### 为什么需要 PhantomData<T> 而不是 PhantomData<*mut T>？

| 形式 | 语义 | Drop Check | Send/Sync |
|------|------|------------|-----------|
| `PhantomData<T>` | 拥有 T | ✅ 严格 | 继承 T 的 Send/Sync |
| `PhantomData<*mut T>` | 指向 T | ❌ 宽松 | ❌ 不影响 |
| `PhantomData<*const T>` | 只读引用 | ✅ 宽松 | 继承 T 的 Sync |

**原则**：如果结构体在逻辑上**拥有** `T` 类型数据（负责分配/释放），用 `PhantomData<T>`。

---

## 实战案例：自定义 Vec

```rust
use std::marker::PhantomData;
use std::ptr::NonNull;
use std::alloc::{alloc, dealloc, Layout};

struct MyVec<T> {
    ptr: NonNull<T>,
    len: usize,
    cap: usize,
    _marker: PhantomData<T>, // 关键：标记拥有 T
}

impl<T> MyVec<T> {
    fn new() -> Self {
        MyVec {
            ptr: NonNull::dangling(),
            len: 0,
            cap: 0,
            _marker: PhantomData,
        }
    }

    fn push(&mut self, value: T) {
        // ... 分配内存、写入值、更新 len
    }
}

impl<T> Drop for MyVec<T> {
    fn drop(&mut self) {
        // 释放所有元素
        while self.len > 0 {
            self.pop();
        }
        // 释放内存块
        if self.cap > 0 {
            unsafe {
                dealloc(self.ptr.as_ptr(), Layout::array::<T>(self.cap).unwrap());
            }
        }
    }
}
```

---

## 与 Rc/Arc 的区别

| 场景 | 方案 | PhantomData 形式 |
|------|------|------------------|
| 共享所有权 | `Rc<T>` / `Arc<T>` | 无需 PhantomData（Rc/Arc 内部已处理） |
| 独占所有权 + 裸指针 | `Box::into_raw` / `NonNull` | `PhantomData<T>` |
| 共享所有权 + 裸指针 | `Arc<Mutex<T>>` | 通常无需额外 PhantomData |
| 自引用结构体 | `PhantomPinned` | `PhantomData<PhantomPinned>` 或直接用 `PhantomPinned` |

---

## 进阶：控制变体

| PhantomData 形式 | 变体 | 语义 |
|------------------|------|------|
| `PhantomData<T>` | 协变 | 只读拥有、共享引用 |
| `PhantomData<*mut T>` | 不变 | 可变拥有、独占访问 |
| `PhantomData<*const T>` | 协变 | 只读引用语义 |
| `PhantomData<fn(T)>` | 逆变 | 回调参数位置 |

### 决策指南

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

---

## 常见错误与修复

| 错误模式 | 症状 | 修复 |
|----------|------|------|
| 缺少 PhantomData | `parameter T is never used` | 添加 `_marker: PhantomData<T>` |
| 用错变体 | 协变导致安全漏洞 | 改用 `PhantomData<*mut T>` |
| 多余 PhantomData | 编译警告 | 移除不必要的 |

---

## 练习

### 练习 1：实现 MyBox<T>

实现一个简化的 `MyBox<T>`，包含：
- `ptr: NonNull<T>`
- `_marker: PhantomData<T>`
- `new()`、`deref()`、`deref_mut()`、`drop()`

### 练习 2：选择正确的 PhantomData

为以下结构体选择正确的 PhantomData 形式：

```rust
// 1. 只读共享缓存
struct ReadCache<T> { ptr: *const T, _marker: /* ? */ }

// 2. 独占可变缓冲区
struct WriteBuffer<T> { ptr: *mut T, _marker: /* ? */ }

// 3. 回调函数存储
struct Callback<F> { f: F, _marker: /* ? */ }
```

### 练习 3：Miri 验证

对实现的 `MyVec<T>` 运行 `cargo +nightly miri test`，确认无 UB。

---

## 小结

- `PhantomData<T>` = "我拥有 T 类型的数据"
- 零大小、零开销、编译期完全消失
- 影响：Drop Check、Send/Sync 推导、变体推导
- 选择原则：拥有数据用 `T`，可变指针用 `*mut T`，回调用 `fn(T)`

---

## 参考

- [Rust 标准库文档 - PhantomData](https://doc.rust-lang.org/std/marker/struct.PhantomData.html)
- [The Rust Nomicon - PhantomData](https://doc.rust-lang.org/nomicon/exotic-sizes.html#phantomdata)
- [Rust By Example - PhantomData](https://doc.rust-lang.org/rust-by-example/trait/phantom.html)
- [docs/unsafe-safety-contract-template.md](../docs/unsafe-safety-contract-template.md) - 安全契约模板