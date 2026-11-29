# 第 104 章：不错的 unsafe 队列

> **本章目标**：理解 unsafe Rust 在链表实现中的作用，掌握 `*mut Node` 裸指针、手动内存管理，使用 `unsafe` 实现一个可编译运行的单向链表队列，理解为什么需要 unsafe 以及其风险。

在前面的章节中，我们使用 `Box`、`Rc<RefCell<T>>` 等安全 Rust 构造实现了链表。但安全 Rust 在实现复杂链表（尤其是双向链表、需要多处可变引用的结构）时非常受限。本章使用 `unsafe` Rust 实现一个基于裸指针的单向链表队列，理解 unsafe 的必要性和风险。

## 142.1 为什么需要 unsafe

安全 Rust 的借用检查器要求同一时间要么多个不可变引用，要么一个可变引用。对于链表这样的递归数据结构，节点间的相互引用很难在安全 Rust 中表达，特别是：

1. 双向链表的前后节点互相引用（循环引用）
2. 迭代器需要借用节点，但节点所有权在链表中
3. 需要在多个位置可变访问同一节点

`unsafe` Rust 允许：
- 解引用裸指针（`*const T`、`*mut T`）
- 调用 unsafe 函数
- 访问或修改可变静态变量
- 实现 unsafe trait

但 unsafe **不会关闭借用检查器**，程序员需要自己保证内存安全。

## 142.2 基于裸指针的单向链表队列

```rust,playable
use std::ptr::null_mut;

struct Node {
    elem: i32,
    next: *mut Node,
}

struct Queue {
    head: *mut Node,
    tail: *mut Node,
}

impl Queue {
    fn new() -> Self {
        Queue {
            head: null_mut(),
            tail: null_mut(),
        }
    }

    fn push(&mut self, elem: i32) {
        let new_tail = Box::into_raw(Box::new(Node {
            elem,
            next: null_mut(),
        }));

        if !self.tail.is_null() {
            unsafe {
                (*self.tail).next = new_tail;
            }
        } else {
            self.head = new_tail;
        }
        self.tail = new_tail;
    }

    fn pop(&mut self) -> Option<i32> {
        if self.head.is_null() {
            return None;
        }

        unsafe {
            let head = Box::from_raw(self.head);
            self.head = head.next;
            if self.head.is_null() {
                self.tail = null_mut();
            }
            Some(head.elem)
        }
    }

    fn peek(&self) -> Option<i32> {
        if self.head.is_null() {
            return None;
        }
        unsafe { Some((*self.head).elem) }
    }
}

impl Drop for Queue {
    fn drop(&mut self) {
        while self.pop().is_some() {}
    }
}

fn main() {
    let mut q = Queue::new();
    q.push(1);
    q.push(2);
    q.push(3);
    
    println!("{:?}", q.pop()); // Some(1)
    println!("{:?}", q.pop()); // Some(2)
    println!("{:?}", q.pop()); // Some(3)
    println!("{:?}", q.pop()); // None
}
```

### 关键点

1. **`Box::into_raw`**：将 `Box<Node>` 转换为裸指针 `*mut Node`，所有权转移给裸指针，不再自动释放
2. **`Box::from_raw`**：将裸指针转换回 `Box<Node>`，重新获得所有权，离开作用域时自动释放
3. **`unsafe` 块**：解引用裸指针 `(*self.tail).next` 和 `(*self.head).elem` 必须在 unsafe 块中
4. **`null_mut()`**：空指针，表示链表为空

## 142.3 unsafe 的风险

使用 unsafe 时，程序员需要自己保证：

| 风险 | 说明 |
|------|------|
| 悬垂指针 | 指针指向已释放的内存 |
| 双重释放 | 同一块内存被释放两次 |
| 内存泄漏 | 指针丢失，内存无法回收 |
| 数据竞争 | 多线程同时修改同一内存 |
| 无效内存访问 | 访问未分配或无权访问的内存 |

在上面的队列实现中：
- `push` 中 `Box::into_raw` 将所有权转移给裸指针，必须确保最终通过 `Box::from_raw` 释放
- `pop` 中 `Box::from_raw` 重新获得所有权，节点离开作用域时自动释放
- `Drop` 实现中通过 `pop` 逐个释放所有节点，避免内存泄漏

## 142.4 安全封装

虽然内部使用 unsafe，但对外提供安全的 API：

```rust
impl Queue {
    fn push(&mut self, elem: i32) { ... } // 安全，无需调用者 unsafe
    fn pop(&mut self) -> Option<i32> { ... } // 安全
    fn peek(&self) -> Option<i32> { ... } // 安全
}
```

调用者完全不需要知道内部使用了 unsafe，这就是 unsafe 的封装原则：**将 unsafe 限制在最小范围，对外提供安全接口**。

## 142.4 安全契约（unsafe 不变量）

本章的 unsafe 队列使用裸指针管理堆内存，依赖以下安全契约，程序员必须保证：

1. **头尾指针一致性**：`head` 和 `tail` 必须始终指向同一队列的首尾节点。若队列为空，`head` 和 `tail` 均为 `null_mut()`；若非空，`head` 指向首节点，`tail` 指向尾节点，且两者通过 `next` 链可达。
2. **所有权转移**：`Box::into_raw` 将 `Box<Node>` 的所有权转移给裸指针，不再自动释放；`Box::from_raw` 重新获得所有权，离开作用域时自动释放。每一次 `into_raw` 必须对应一次 `from_raw`，避免内存泄漏或双重释放。
3. **解引用前非空**：解引用裸指针（`(*self.tail).next`、`(*self.head).elem`）前，必须先确认指针非空（已通过 `is_null()` 检查）。
4. **Drop 一次性释放**：`Drop` 实现通过 `pop` 逐个释放所有节点，确保每个节点仅被 `Box::from_raw` 释放一次，避免双重释放。
5. **无悬垂指针**：节点被 `Box::from_raw` 释放后，任何指向该节点的裸指针都不得再被解引用。

## 142.5 练习

### 练习 1：基本 push/pop

编写一个程序，创建一个 `Queue`，依次 `push` 10、20、30，然后 `pop` 三次，打印每次弹出的值，最后确认 `pop` 返回 `None`。

### 练习 2：peek 查看头部

使用 `peek` 查看队列头部元素但不删除，确认头部元素不变。

### 练习 3：空队列操作

在空队列上调用 `pop` 和 `peek`，确认都返回 `None`，不崩溃。

### 练习 4：内存泄漏检查

思考：如果忘记实现 `Drop`，或者 `Drop` 中没有释放所有节点，会发生什么？（提示：内存泄漏，因为裸指针指向的堆内存不会自动释放）

## 小结

- `unsafe` Rust 允许解引用裸指针、调用 unsafe 函数等操作
- `Box::into_raw` 将所有权转移给裸指针，`Box::from_raw` 重新获得所有权
- unsafe 代码应封装在安全的 API 中，对外隐藏实现细节
- 使用 unsafe 时需要手动保证内存安全（无悬垂指针、无双重释放、无内存泄漏）
- `Drop` 实现确保队列离开作用域时所有节点被释放

## 参考

- [Learning Rust With Entirely Too Many Linked Lists - 第四部分](https://rust-unofficial.github.io/too-many-lists/fourth.html)
- [The Rust Nomicon - 指针](https://doc.rust-lang.org/nomicon/pointers.html)
- [Rust 标准库文档 - ptr](https://doc.rust-lang.org/std/ptr/index.html)
