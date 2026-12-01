# 第 P 章：Pin投影与异步状态机

> **专题深度**：L3 高级机制与异步内幕

---

# Pin 投影与异步状态机

## 为什么需要字段级 Pin？

异步状态机跨 `.await` 保存局部变量，编译器生成的状态机包含**自引用字段**：

```rust
async fn example() {
    let data = String::from("hello");
    let ptr = &data; // 跨 await 保存
    do_something(ptr).await;
}
```

编译器生成的状态机大致等价于：

```rust
struct StateMachine {
    data: String,
    ptr: *const String, // 自引用！
    state: State,
}
```

**问题**：`Pin<&mut StateMachine>` 固定整个结构体，但我们需要：
- 移动 `state` 字段（状态转换）
- 固定 `data` 和 `ptr` 字段（自引用）

→ 必须**字段级投影**：`Pin<&mut StateMachine>` → `&mut State` + `Pin<&mut String>` + `Pin<&mut *const String>`

---

---

## 阅读时机

- **建议阅读时机**：阶段4 第046-047章 Pin/自引用、第051-052章 Future/Waker 之后
- **前置知识**：第046章 Pin 与 Unpin、第051章 Future/Waker 执行器
- **阅读建议**：在完成上述章节后，返回本专题深入理解相关知识点。

## 质量等级

- **等级**：中等
- **评估说明**：基于内容深度和代码示例完整性评估


---


## pin_project 宏

```rust
use pin_project::pin_project;

#[pin_project]
struct StateMachine {
    #[pin]  // 此字段投影为 Pin<&mut T>
    data: String,
    ptr: *const String,
    state: State,
}

// 生成的投影方法（简化）
impl StateMachine {
    fn project(self: Pin<&mut Self>) -> StateMachineProjection {
        StateMachineProjection {
            data: self.project().data,  // Pin<&mut String>
            ptr: self.project().ptr,    // &mut *const String
            state: self.project().state, // &mut State
        }
    }
}
```

### 安全性证明

`pin_project` 确保：
1. `#[pin]` 字段投影为 `Pin<&mut T>`，保证不移动
2. 非 `#[pin]` 字段投影为 `&mut T`，允许移动
3. 结构体实现 `Unpin` 当且仅当所有 `#[pin]` 字段 `Unpin`

---

## 手动实现投影与 `Pin::map_unchecked_mut`

```rust
use std::pin::Pin;

struct MyStruct {
    pinned_field: String,
    normal_field: i32,
}

impl MyStruct {
    fn project(self: Pin<&mut Self>) -> Projection {
        let this = self.get_unchecked_mut();
        Projection {
            pinned_field: unsafe { Pin::new_unchecked(&mut this.pinned_field) },
            normal_field: &mut this.normal_field,
        }
    }
}

struct Projection<'a> {
    pinned_field: Pin<&'a mut String>,
    normal_field: &'a mut i32,
}
```

### 安全契约

```rust
/// # Safety
/// - `self` 已被 Pin 固定
/// - `pinned_field` 地址不变
/// - `normal_field` 允许移动
```

---

## 异步状态机实际应用

### 手写 Future 状态机

```rust
#[pin_project]
struct MyFuture {
    #[pin]
    inner: String,  // 跨 await 保存
    state: State,
}

impl Future for MyFuture {
    type Output = ();
    
    fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
        let this = self.project();
        match this.state {
            State::Start => {
                *this.inner = String::from("data");
                *this.state = State::Waiting;
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            State::Waiting => Poll::Ready(()),
        }
    }
}
```

### 字段投影决策指南

| 字段类型 | 是否 `#[pin]` | 理由 |
|----------|---------------|------|
| 跨 `.await` 保存的局部变量 | 是 | 自引用，地址不变 |
| 状态枚举/计数器 | 否 | 需移动更新 |
| 缓冲区/Vec | 视情况 | 若内部指针自引用则是 |
| Waker | 否 | 仅存储，不自引用 |