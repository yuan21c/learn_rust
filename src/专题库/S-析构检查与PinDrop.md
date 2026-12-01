# 第 S 章：析构检查与PinDrop

> **专题深度**：L3 类型系统高级

---

# 析构检查与 Pin Drop

## 什么是 Drop Check？

Rust 必须确保：带析构函数的类型在 Drop 时，所有被引用的数据仍然有效。

### 核心规则（简化）

对于 `struct S<'a, T> { field: &'a T }` 实现 `Drop`：

- **无 `#[may_dangle]`**：`'a` 必须严格长于 `S` 的生命周期
- **有 `#[may_dangle]`**：承诺 `Drop` 不访问 `'a` 数据，允许 `'a` 短于 `S`

### 泛型析构函数的约束

```rust
struct Wrapper<'a, T: 'a> {
    ref: &'a T,
}

impl<'a, T> Drop for Wrapper<'a, T> {
    fn drop(&mut(self)) {
        // 访问 self.ref → 'a 必须严格长于 Wrapper
    }
}
```

---

---

## 阅读时机

- **建议阅读时机**：阶段3-4 之后
- **前置知识**：第038章 Drop trait、第046章 Pin 与 Unpin
- **阅读建议**：在完成上述章节后，返回本专题深入理解相关知识点。

## 质量等级

- **等级**：低
- **评估说明**：基于内容深度和代码示例完整性评估


---


## #[may_dangle] 实战

```rust
use std::marker::PhantomData;

struct MyBox<T> {
    ptr: *mut T,
    _marker: PhantomData<T>,
}

// 承诺 Drop 不访问 T 的引用字段（此处无引用字段）
unsafe impl<#[may_dangle] T> Drop for MyBox<T> {
    fn drop(&mut self) {
        // 只释放 ptr 指向的内存，不访问 T 的任何引用
        unsafe { drop(Box::from_raw(self.ptr)) }
    }
}
```

### 何时使用 #[may_dangle]

- 类型只有裸指针/`Box`/所有权字段，无引用字段
- Drop 只释放内存，不解引用指针访问数据
- 需要允许被引用数据比自己先 Drop

---

## Pin Drop 约束

```rust
use std::pin::Pin;

struct SelfRef {
    data: String,
    ptr: *const String,
    _marker: PhantomPinned,
}

impl Drop for SelfRef {
    fn drop(&mut self) {
        // 禁止：Pin<&mut Self> 数据不可移动
        // self.ptr = ...; // 错误！
        // 允许：只读访问、释放内存
        println!("Dropping: {}", self.data);
    }
}
```

### 核心约束

1. `Drop::drop(&mut self)` 接收 `&mut Self`，但 `Self: !Unpin` 时实际是 `Pin<&mut Self>`
2. **Drop 实现不得移动 `self` 的任何字段**
3. 只能：读取字段、释放所有权内存、调用其他 `!Unpin` 类型的 Drop

---

## Miri 验证 Drop 安全性

```bash
# 检测 Drop 顺序错误
cargo miri test

# 常见报告
# "access to freed memory" → Drop 顺序错误，被引用数据先 Drop
# "double free" → 双重释放，所有权转移错误
```