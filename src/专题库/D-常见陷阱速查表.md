# 第 D 章：常见陷阱速查表

> **本章目标**：理解 Rust 初学者和中级开发者最常遇到的陷阱，掌握每个陷阱的成因、表现和解决办法，能独立避免和诊断这些问题，编写更地道、更安全的 Rust 代码。

---

## 阅读时机

- **建议阅读时机**：阶段1 完成后
- **前置知识**：阶段0-阶段1 全部章节
- **阅读建议**：在完成上述章节后，返回本专题深入理解相关知识点。

## 质量等级

- **等级**：中等
- **评估说明**：基于内容深度和代码示例完整性评估


---


Rust 的所有权、借用检查和类型系统虽然强大，但也带来了一些特有的陷阱。本章总结最常见的陷阱及其解决办法。

## 130.1 陷阱 1：移动后使用（Use After Move）

```rust
let s1 = String::from("hello");
let s2 = s1;  // 所有权移动
println!("{}", s1);  // 错误：s1 的值已被移动
```

**解决**：使用克隆（`.clone()`）或引用（`&s1`）。

## 130.2 陷阱 2：不可变借用存在时可变修改

```rust
let mut s = String::from("hello");
let r1 = &s;
s.push_str(" world");  // 错误
println!("{}", r1);
```

**解决**：先完成不可变引用的使用，再进行可变修改；或限制不可变引用的作用域。

## 130.3 陷阱 3：忘记生命周期标注

```rust
fn longest(x: &str, y: &str) -> &str {  // 错误：缺少生命周期
    if x.len() > y.len() { x } else { y }
}
```

**解决**：添加生命周期参数 `<'a>`。

## 130.4 陷阱 4：循环引用导致内存泄漏

```rust
use std::rc::Rc;
use std::cell::RefCell;

struct Node {
    parent: RefCell<Option<Rc<Node>>>,
    children: RefCell<Vec<Rc<Node>>>,
}
```

两个节点互相持有 `Rc` 强引用，引用计数永不归零，内存泄漏。

**解决**：将子→父方向改为 `Weak` 弱引用（`Rc::downgrade()`）。

## 130.5 陷阱 5：在异步代码中阻塞执行器

```rust
async fn bad() {
    std::thread::sleep(std::time::Duration::from_secs(1));  // 阻塞线程！
}
```

**解决**：使用 `tokio::time::sleep().await` 或 `tokio::task::spawn_blocking()`。

## 130.6 陷阱 6：在异步代码中持有同步锁跨 `.await`

```rust
use std::sync::Mutex;

async fn bad() {
    let m = Mutex::new(0);
    let guard = m.lock().unwrap();
    tokio::time::sleep(...).await;  // 错误：MutexGuard 不是 Send，不能跨 await
}
```

**解决**：使用 `tokio::sync::Mutex`，其 `lock()` 是异步的，`MutexGuard` 是 `Send` 的。

## 130.7 陷阱 7：Rc 不是 Send/Sync

```rust
tokio::spawn(move || {
    let r = Rc::new(5);  // 错误：Rc 不是 Send，不能移入新线程
});
```

**解决**：使用 `Arc<T>` 替代 `Rc<T>`。

## 130.8 陷阱 8：类型未限制

```rust
let x = "42".parse().unwrap();  // 错误：无法推断类型
```

**解决**：显式标注类型 `let x: i32 = ...` 或使用 turbofish `::<i32>()`。

## 130.9 陷阱 9：Box 与递归类型

```rust
enum List {
    Cons(i32, List),  // 错误：List 的大小在编译时未知
    Nil,
}
```

**解决**：使用 `Box<List>` 打破递归，使大小固定。

```rust
enum List {
    Cons(i32, Box<List>),
    Nil,
}
```

## 130.10 陷阱 10：String 与 &amp;str 混淆

```rust
fn print(s: &str) {}

fn main() {
    let s = String::from("hello");
    print(s);  // 正确：String 会自动强制转换为 &str
    print(&s); // 也正确
}
```

**建议**：函数参数优先接受 `&str`（更通用），需要拥有数据时再用 `String`。

## 130.11 陷阱 11：向量越界 panic

```rust
let v = vec![1, 2, 3];
let x = v[10];  // 运行时 panic
```

**解决**：使用 `v.get(10)` 返回 `Option<&i32>`，避免 panic。

## 130.12 陷阱 12：unwrap() 导致运行时 panic

```rust
let x: Option<i32> = None;
let y = x.unwrap();  // 运行时 panic
```

**解决**：使用 `match`、`if let`、`unwrap_or()` 或 `unwrap_or_else()` 处理 `None` 情况。

## 130.13 陷阱速查表

| 陷阱 | 表现 | 解决办法 |
|------|------|---------|
| 移动后使用 | 编译错误：value borrowed here after move | 使用 `.clone()` 或引用 |
| 借用冲突 | 编译错误：cannot borrow as mutable | 调整顺序、限制作用域 |
| 生命周期缺失 | 编译错误：missing lifetime specifier | 添加 `<'a>` 标注 |
| 循环引用 | 内存泄漏，程序不退出 | 使用 `Weak` 弱引用 |
| 阻塞异步线程 | 程序卡死、吞吐量低 | 改用异步 API 或 `spawn_blocking` |
| 跨 await 持有同步锁 | 编译错误：`MutexGuard` 不是 `Send` | 使用 `tokio::sync::Mutex` |
| Rc 跨线程 | 编译错误：`Rc` 不是 `Send` | 使用 `Arc<T>` |
| 类型未限制 | 编译错误：type annotations needed | 显式标注或 turbofish |
| 递归类型大小未知 | 编译错误：recursive type has infinite size | 使用 `Box` |
| 向量越界 | 运行时 panic | 使用 `.get()` |
| unwrap panic | 运行时 panic | 使用 `match`/`unwrap_or()` |

## 130.14 练习

### 练习 1：移动后使用

编写一个程序，将一个 `String` 移动给另一个变量，然后尝试使用原变量，观察编译错误；使用 `clone()` 修复。

### 练习 2：循环引用内存泄漏

创建两个互相持有 `Rc` 引用的结构体，在 `Drop` 中打印信息，确认数据未被释放；将一方改为 `Weak`，确认正常释放。

### 练习 3：异步阻塞诊断

编写一个在 `async fn` 中使用 `std::thread::sleep` 的程序，观察其他异步任务是否被阻塞；改用 `tokio::time::sleep`，确认不再阻塞。

### 练习 4：类型未限制

编写一个使用 `"42".parse()` 的程序，在不加类型标注时观察编译错误；添加类型标注和 turbofish 两种方式修复。

### 练习 5：综合陷阱排查

给定一段包含多个陷阱的 Rust 代码，逐一识别并修复所有问题。

## 小结

- 移动后使用、借用冲突、生命周期缺失是编译期最常见的错误
- 循环引用会导致内存泄漏，使用 `Weak` 打破循环
- 异步代码中避免阻塞调用和同步锁跨 `.await`
- `Rc` 不是 `Send`，多线程共享使用 `Arc`
- 类型未限制可通过显式标注或 turbofish 修复
- 向量越界和 `unwrap()` 会导致运行时 panic，优先使用安全替代方案

## 参考

- [Rust 常见陷阱](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html) (注：相关内容)
- [Rust 编译器错误索引](https://doc.rust-lang.org/error-index.html)
- [Rust By Example - 常见陷阱](https://doc.rust-lang.org/rust-by-example/flow_control/loop.html)
