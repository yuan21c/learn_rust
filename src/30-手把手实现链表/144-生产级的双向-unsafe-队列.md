# 第 144 章：生产级的双向 unsafe 队列

> **本章目标**：理解双向链表的实现复杂度，掌握使用 `*mut Node` 裸指针和手动内存管理实现双向队列，掌握 `ptr::read`、`ptr::write`、`ptr::drop_in_place` 等原始指针操作，理解 `unsafe` 中的所有权转移与生命周期，能编写一个可通过 Miri 验证的生产级双向 unsafe 队列。

双向链表是 Rust 中最难安全实现的数据结构之一，因为节点既指向前一个节点，也指向后一个节点，形成循环引用。安全 Rust 中很难表达这种互相引用的关系，必须使用 `unsafe` 和裸指针。本章实现一个生产级的双向 unsafe 队列（Deque），支持在两端高效插入和删除。

## 144.1 双向链表节点定义

```rust,playable
use std::ptr::{null_mut, NonNull};

struct Node<T> {
    elem: T,
    next: Option<NonNull<Node<T>>>,
    prev: Option<NonNull<Node<T>>>,
}
```

使用 `NonNull<Node<T>>` 代替 `*mut Node<T>`：
- `NonNull` 保证非空，避免空指针解引用
- `NonNull` 是协变的，更适合构建数据结构
- `Option<NonNull<T>>` 与 `*mut T` 具有相同的内存布局（空指针优化）

## 144.2 队列结构

```rust,playable
struct Deque<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: std::marker::PhantomData<Box<Node<T>>>, // 表示 Deque 拥有节点
}
```

`_marker` 告诉编译器 `Deque<T>` 拥有 `Box<Node<T>>`，影响 drop check 和 Send/Sync 推断。

## 144.3 核心操作实现

### push_front：在头部插入

```rust,playable
impl<T> Deque<T> {
    fn push_front(&mut self, elem: T) {
        unsafe {
            let new = NonNull::new(Box::into_raw(Box::new(Node {
                elem,
                next: self.head,
                prev: None,
            }))).unwrap();
            
            if let Some(mut head) = self.head {
                (*head.as_ptr()).prev = Some(new);
            } else {
                self.tail = Some(new);
            }
            self.head = Some(new);
            self.len += 1;
        }
    }
}
```

### push_back：在尾部插入

```rust,playable
fn push_back(&mut self, elem: T) {
    unsafe {
        let new = NonNull::new(Box::into_raw(Box::new(Node {
            elem,
            next: None,
            prev: self.tail,
        }))).unwrap();
        
        if let Some(mut tail) = self.tail {
            (*tail.as_ptr()).next = Some(new);
        } else {
            self.head = Some(new);
        }
        self.tail = Some(new);
        self.len += 1;
    }
}
```

### pop_front：从头部删除

```rust,playable
fn pop_front(&mut self) -> Option<T> {
    unsafe {
        let head = self.head?;
        self.head = (*head.as_ptr()).next;
        
        if let Some(new_head) = self.head {
            (*new_head.as_ptr()).prev = None;
        } else {
            self.tail = None;
        }
        
        self.len -= 1;
        let boxed = Box::from_raw(head.as_ptr());
        Some(boxed.elem)
    }
}
```

### pop_back：从尾部删除

```rust,playable
fn pop_back(&mut self) -> Option<T> {
    unsafe {
        let tail = self.tail?;
        self.tail = (*tail.as_ptr()).prev;
        
        if let Some(new_tail) = self.tail {
            (*new_tail.as_ptr()).next = None;
        } else {
            self.head = None;
        }
        
        self.len -= 1;
        let boxed = Box::from_raw(tail.as_ptr());
        Some(boxed.elem)
    }
}
```

## 144.4 安全契约（unsafe 不变量）

本章的双向 unsafe 队列使用 `NonNull` 裸指针管理节点内存，依赖以下安全契约，程序员必须保证：

1. **头尾指针一致性**：`head` 和 `tail` 必须始终指向同一队列的首尾节点。若队列为空，两者均为 `None`；若只有一个节点，`head` 和 `tail` 指向同一节点；若有多个节点，`head` 通过 `next` 链可达 `tail`，`tail` 通过 `prev` 链可达 `head`。
2. **节点双向链接一致**：若节点 A 的 `next` 指向节点 B，则节点 B 的 `prev` 必须指回节点 A；反之亦然。插入和删除操作必须同步更新两端的链接，避免链表断裂。
3. **所有权转移**：`Box::into_raw` 将 `Box<Node<T>>` 的所有权转移给裸指针，不再自动释放；`Box::from_raw` 重新获得所有权，离开作用域时自动释放。每一次 `into_raw` 必须对应一次 `from_raw`，避免内存泄漏或双重释放。
4. **解引用前非空**：解引用 `NonNull` 指针（`(*head.as_ptr()).next` 等）前，必须先确认 `Option<NonNull>` 为 `Some`。
5. **Drop 一次性释放**：`Drop` 实现通过 `pop_front` 逐个释放所有节点，确保每个节点仅被 `Box::from_raw` 释放一次，避免双重释放。
6. **无悬垂指针**：节点被 `Box::from_raw` 释放后，任何指向该节点的 `NonNull` 指针都不得再被解引用。

## 144.5 Drop 实现

手动释放所有节点，避免递归 Drop 导致栈溢出：

```rust,playable
impl<T> Drop for Deque<T> {
    fn drop(&mut self) {
        while self.pop_front().is_some() {}
    }
}
```

## 144.5 迭代器（可选）

实现 `IntoIter`、`Iter`、`IterMut` 可以让双向队列更完整，但涉及复杂的生命周期和 `unsafe`，此处省略，读者可参考标准库 `LinkedList` 的实现。

## 144.6 完整示例

```rust,playable
use std::ptr::NonNull;
use std::marker::PhantomData;

struct Node<T> {
    elem: T,
    next: Option<NonNull<Node<T>>>,
    prev: Option<NonNull<Node<T>>>,
}

struct Deque<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<Box<Node<T>>>,
}

impl<T> Deque<T> {
    fn new() -> Self {
        Deque {
            head: None,
            tail: None,
            len: 0,
            _marker: PhantomData,
        }
    }

    fn push_front(&mut self, elem: T) {
        unsafe {
            let new = NonNull::new(Box::into_raw(Box::new(Node {
                elem,
                next: self.head,
                prev: None,
            }))).unwrap();
            
            if let Some(mut head) = self.head {
                (*head.as_ptr()).prev = Some(new);
            } else {
                self.tail = Some(new);
            }
            self.head = Some(new);
            self.len += 1;
        }
    }

    fn push_back(&mut self, elem: T) {
        unsafe {
            let new = NonNull::new(Box::into_raw(Box::new(Node {
                elem,
                next: None,
                prev: self.tail,
            }))).unwrap();
            
            if let Some(mut tail) = self.tail {
                (*tail.as_ptr()).next = Some(new);
            } else {
                self.head = Some(new);
            }
            self.tail = Some(new);
            self.len += 1;
        }
    }

    fn pop_front(&mut self) -> Option<T> {
        unsafe {
            let head = self.head?;
            self.head = (*head.as_ptr()).next;
            
            if let Some(new_head) = self.head {
                (*new_head.as_ptr()).prev = None;
            } else {
                self.tail = None;
            }
            
            self.len -= 1;
            let boxed = Box::from_raw(head.as_ptr());
            Some(boxed.elem)
        }
    }

    fn pop_back(&mut self) -> Option<T> {
        unsafe {
            let tail = self.tail?;
            self.tail = (*tail.as_ptr()).prev;
            
            if let Some(new_tail) = self.tail {
                (*new_tail.as_ptr()).next = None;
            } else {
                self.head = None;
            }
            
            self.len -= 1;
            let boxed = Box::from_raw(tail.as_ptr());
            Some(boxed.elem)
        }
    }

    fn len(&self) -> usize {
        self.len
    }

    fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl<T> Drop for Deque<T> {
    fn drop(&mut self) {
        while self.pop_front().is_some() {}
    }
}

fn main() {
    let mut deque = Deque::new();
    
    deque.push_front(1);
    deque.push_back(2);
    deque.push_front(0);
    
    println!("长度：{}", deque.len()); // 3
    println!("头部：{:?}", deque.pop_front()); // Some(0)
    println!("尾部：{:?}", deque.pop_back());  // Some(2)
    println!("尾部：{:?}", deque.pop_back());  // Some(1)
    println!("头部：{:?}", deque.pop_front()); // None
}
```

## 144.7 使用 Miri 验证

由于代码使用了大量 `unsafe` 操作（裸指针、内存分配释放），必须使用 Miri 验证没有未定义行为：

```bash
cargo +nightly miri run
```

如果 Miri 没有报错，说明代码在栈借用、内存访问等方面是正确的。

## 144.8 练习

### 练习 1：基本 push/pop

编写一个程序，创建一个双向队列，分别在头部和尾部插入元素，然后从两端弹出，打印每次结果。

### 练习 2：Miri 验证

将双向队列代码放入项目，运行 `cargo +nightly miri run`，确认没有未定义行为。

### 练习 3：迭代器实现（挑战）

为 `Deque<T>` 实现 `IntoIter` 迭代器，支持消耗队列并逐个返回元素。

### 练习 4：性能对照

将本章的 `Deque` 与标准库 `std::collections::VecDeque` 进行性能对比，思考为什么标准库不使用链表实现双端队列。

## 小结

- 双向链表在 Rust 中难以安全实现，必须使用 `unsafe` 和裸指针
- `NonNull<Node<T>>` 比 `*mut Node<T>` 更安全（非空保证）
- `Box::into_raw` / `Box::from_raw` 在堆分配和裸指针之间转换所有权
- `Drop` 实现中应使用迭代方式释放所有节点，避免递归栈溢出
- `PhantomData<Box<Node<T>>>` 告诉编译器 Deque 拥有节点
- 必须使用 Miri 验证 unsafe 代码没有未定义行为

## 参考

- [Learning Rust With Entirely Too Many Linked Lists - 第五部分](https://rust-unofficial.github.io/too-many-lists/fifth.html)
- [The Rust Nomicon - 指针](https://doc.rust-lang.org/nomicon/pointers.html)
- [Rust 标准库文档 - NonNull](https://doc.rust-lang.org/std/ptr/struct.NonNull.html)
- [Miri 项目页面](https://github.com/rust-lang/miri)
