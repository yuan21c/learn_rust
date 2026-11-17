# 第三十章：手把手实现链表

链表是学习 Rust 所有权、借用和智能指针的经典项目。通过实现不同类型的链表，你可以深入理解 Rust 的内存管理模型。

本章主要讲解：我们到底需不需要链表、单向链表栈、改进的单向链表、持久化单向链表、双端队列、unsafe 队列、Miri 与栈借用、生产级双向 unsafe 队列。

> 注：本章只介绍基础链表实现。更复杂的 unsafe 队列、Miri 栈借用等内容涉及大量不安全代码，建议在掌握前面章节后再深入研究。

## 30.1 我们到底需不需要链表

在大多数编程语言中，链表是基础数据结构之一。但在 Rust 中，链表并不是首选：

- **Vec<T>**：在大多数场景中更优，内存连续、缓存友好、随机访问快
- **链表**：适合频繁在中间插入/删除元素，不需要随机访问的场景

在 Rust 中实现链表比在其他语言中更困难，因为：
1. 所有权规则限制了节点之间的相互引用
2. 递归定义的枚举需要固定大小，必须通过 `Box` 间接
3. 循环引用需要 `Rc`/`Weak` 或 `unsafe` 代码

尽管如此，实现链表是学习 Rust 所有权系统的绝佳练习。

## 30.2 不太优秀的单向链表：栈

我们先实现一个最简单的单向链表，只支持栈操作（push/pop）：

```rust,playable
struct List {
    head: Link,
}

enum Link {
    Empty,
    More(Box<Node>),
}

struct Node {
    elem: i32,
    next: Link,
}

impl List {
    fn new() -> Self {
        List { head: Link::Empty }
    }

    fn push(&mut self, elem: i32) {
        let new_node = Box::new(Node {
            elem,
            next: std::mem::replace(&mut self.head, Link::Empty),
        });
        self.head = Link::More(new_node);
    }

    fn pop(&mut self) -> Option<i32> {
        let result = std::mem::replace(&mut self.head, Link::Empty);
        match result {
            Link::Empty => None,
            Link::More(node) => {
                self.head = node.next;
                Some(node.elem)
            }
        }
    }
}

impl Drop for List {
    fn drop(&mut self) {
        let mut cur_link = std::mem::replace(&mut self.head, Link::Empty);
        while let Link::More(mut boxed_node) = cur_link {
            cur_link = std::mem::replace(&mut boxed_node.next, Link::Empty);
        }
    }
}
```

### 关键点

- `Link` 枚举是递归定义的，必须使用 `Box<Node>` 间接存储，否则编译器无法确定 `Link` 的大小
- `std::mem::replace` 用于将 `head` 替换为 `Empty`，同时获取旧值的所有权
- 手动实现 `Drop` 是为了避免递归 drop 导致栈溢出（长链表的递归 drop 会耗尽栈空间）

## 30.3 还可以的单向链表

将字段设为 `pub`，实现更完整的公共 API：

```rust,playable
pub struct BetterList {
    head: Link2,
}

enum Link2 {
    Empty,
    More(Box<BetterNode>),
}

pub struct BetterNode {
    pub elem: i32,
    pub next: Link2,
}

impl BetterList {
    pub fn new() -> Self {
        BetterList { head: Link2::Empty }
    }

    pub fn push(&mut self, elem: i32) {
        let new_node = Box::new(BetterNode {
            elem,
            next: std::mem::replace(&mut self.head, Link2::Empty),
        });
        self.head = Link2::More(new_node);
    }

    pub fn pop(&mut self) -> Option<i32> {
        let result = std::mem::replace(&mut self.head, Link2::Empty);
        match result {
            Link2::Empty => None,
            Link2::More(node) => {
                self.head = node.next;
                Some(node.elem)
            }
        }
    }
}
```

### 改进点

- 结构体和字段都是公开的，外部可以直接访问
- 但是 `Link2` 枚举是私有的，外部无法直接构造节点

## 30.4 持久化单向链表

持久化数据结构意味着每次修改都会产生一个新版本，旧版本保持不变。使用 `Rc<T>`（引用计数）可以实现结构共享：

```rust,playable
use std::rc::Rc;

pub struct PersistentList {
    head: Link3,
}

#[derive(Clone)]
enum Link3 {
    Empty,
    More(Rc<PersistentNode>),
}

pub struct PersistentNode {
    pub elem: i32,
    pub next: Link3,
}

impl PersistentList {
    pub fn new() -> Self {
        PersistentList { head: Link3::Empty }
    }

    pub fn prepend(&self, elem: i32) -> PersistentList {
        PersistentList {
            head: Link3::More(Rc::new(PersistentNode {
                elem,
                next: self.head.clone(),
            })),
        }
    }

    pub fn head(&self) -> Option<&PersistentNode> {
        match &self.head {
            Link3::Empty => None,
            Link3::More(node) => Some(node),
        }
    }

    pub fn tail(&self) -> PersistentList {
        PersistentList {
            head: match &self.head {
                Link3::Empty => Link3::Empty,
                Link3::More(node) => node.next.clone(),
            },
        }
    }
}
```

### 关键点

- `Rc<PersistentNode>` 允许多个列表版本共享同一个节点
- `prepend` 创建新版本时，只需要新建一个节点，其余节点与旧版本共享
- `#[derive(Clone)]` 为 `Link3` 自动实现克隆，增加 `Rc` 的引用计数

## 30.5 练习题

### 练习 1：实现链表长度

为 `BetterList` 添加一个 `len(&self) -> usize` 方法，返回链表中节点的数量。

**提示**：遍历链表，计数节点数量。

### 练习 2：实现链表查找

为 `BetterList` 添加一个 `find(&self, value: i32) -> Option<&i32>` 方法，查找链表中是否包含指定值，返回第一个匹配元素的引用。

**提示**：遍历链表，比较每个节点的 `elem` 字段。

### 练习 3：持久化链表的共享验证

编写一个测试，验证持久化链表的结构共享：
1. 创建列表 A，包含元素 [1, 2, 3]
2. 基于 A 创建列表 B，prepend 元素 0，得到 [0, 1, 2, 3]
3. 验证 A 仍然是 [1, 2, 3]，B 是 [0, 1, 2, 3]
4. 验证 A 和 B 共享尾部节点（可以通过比较内存地址或使用 Rc::strong_count）

### 练习 4：实现双端队列

基于 `BetterList` 实现一个简单的双端队列（Deque），支持在两端 push/pop。

**提示**：单向链表只能高效地在头部操作。要在尾部也高效操作，需要维护一个 `tail` 指针，或者使用 `VecDeque`。

### 练习 5：理解 Drop 的递归问题

尝试删除 `impl Drop for List` 块，创建一个包含 10000 个节点的链表，然后让它超出作用域。观察是否会发生栈溢出。然后重新添加 `Drop` 实现，再次测试。

**提示**：没有手动 `Drop` 时，Rust 会递归 drop 每个节点，深层链表会导致栈溢出。
