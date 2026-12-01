# 第 R 章：变体与类型系统高级

> **专题深度**：L3 类型系统高级

---

## 为什么需要变体？

Rust 的类型系统需要回答：`&'a T` 能否用于 `&'b T` 的位置？`Box<T>` 能否用于 `Box<U>` 的位置？

变体描述**类型构造器**如何传递子类型关系。

### 核心定义

| 变体类型 | 记号 | 含义 | 典型例子 |
|----------|------|------|----------|
| **协变** | `+` | `T <: U` ⇒ `F<T> <: F<U>` | `&'a T`、`Box<T>`、`Vec<T>`、`Option<T>` |
| **逆变** | `-` | `T <: U` ⇒ `F<U> <: F<T>` | `fn(T) -> U` 的参数 `T`、`*mut T` |
| **不变** | `o` | 无子类型关系 | `&mut T`、`Cell<T>`、`RefCell<T>`、`*const T` (mut 语境) |

### 判定规则

1. **结构体/枚举**：取所有字段变型的"交"（最严格）
2. **函数指针**：参数逆变、返回值协变
3. **Trait 对象**：`dyn Trait` 协变于生命周期

---

---

## 阅读时机

- **建议阅读时机**：阶段2 完成后
- **前置知识**：阶段2 泛型/Trait/生命周期
- **阅读建议**：在完成上述章节后，返回本专题深入理解相关知识点。

## 质量等级

- **等级**：低
- **评估说明**：基于内容深度和代码示例完整性评估


---


## PhantomData 变体控制实战

| PhantomData 形式 | 变体 | 适用场景 |
|------------------|------|----------|
| `PhantomData<T>` | 协变 | 只读拥有、共享引用语义 |
| `PhantomData<*mut T>` | 不变 | 可变拥有、独占访问语义 |
| `PhantomData<*const T>` | 协变 | 只读引用语义 |
| `PhantomData<fn(T)>` | 逆变 | 回调函数参数位置 |

### 决策指南：何时用哪种？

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

## 函数类型变体

```rust
// 参数逆变、返回值协变
fn<'a, 'b>(x: &'a i32) -> &'b i32
// &'a 逆变：更长生命周期可传给更短
// &'b 协变：更短生命周期可返回给更长
```

## Trait 对象变体

```rust
// dyn Trait 协变于生命周期
let long: &'static dyn Debug;
let short: &'a dyn Debug = long; // 允许：协变
```

---

## 练习：为自定义智能指针选择正确变体

**任务**：实现 `MyArc<T>`，决定 `_marker` 类型

**要求**：
1. 实现 `MyArc<T>` 支持共享所有权
2. 选择正确的 `PhantomData` 形式
3. 编写测试验证变体行为
4. 运行 Miri 验证

**验收**：
- [ ] 编译通过
- [ ] Miri 零报告
- [ ] 能解释为什么选择该 PhantomData 形式