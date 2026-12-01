# 第 C 章：可推导的Trait

本附录列出了 Rust 标准库中可以通过 `#[derive]` 自动推导的 Trait。

## 151.1 可推导的 Trait 列表

| Trait | 说明 |
|-------|------|
| `Debug` | 使用 `{:?}` 格式化输出 |
| `Clone` | 可以克隆 |
| `Copy` | 按位拷贝 |
| `Default` | 默认值 |
| `Eq` | 相等性（自反、对称、传递） |
| `PartialEq` | 相等性（可能不自反，如浮点数） |
| `Ord` | 排序 |
| `PartialOrd` | 部分排序 |
| `Hash` | 哈希 |
| `Send` | 可跨线程发送 |
| `Sync` | 可跨线程共享引用 |

## 151.2 使用示例

```rust,playable
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p1 = Point { x: 1, y: 2 };
    let p2 = p1.clone(); // Clone
    println!("{:?}", p1); // Debug
    println!("{}", p1 == p2); // PartialEq
    println!("{}", p1 < p2); // PartialOrd
    use std::collections::HashSet;
    let mut set = HashSet::new();
    set.insert(p1); // Hash + Eq
}
```

## 151.3 练习

### 练习 1：派生 Trait

定义一个结构体，为其派生 `Debug`、`Clone`、`PartialEq` 等 Trait。

## 参考

- [The Rust Programming Language - 可推导的 Trait](https://doc.rust-lang.org/book/appendix-03-derivable-traits.html)


---

## 参见正文章节

- 参见第 032-Trait共享行为与动态分发章
