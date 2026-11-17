# 第 45 章 章：Drop trait 运行清理代码

&gt; **本章目标**：理解 Drop trait 的概念与作用，掌握实现 Drop trait 的方法，理解 Drop 的调用时机（变量离开作用域），掌握 `std::mem::drop` 主动释放资源，理解 Drop 顺序（字段逆序、结构体字段顺序），能在需要清理资源时正确实现 Drop。

`Drop` trait 允许在值离开作用域时运行自定义的清理代码。这是 Rust 资源管理（RAII）模式的核心，常用于关闭文件、释放网络连接、清理临时文件等场景。

## 39.1 Drop trait 的定义

```rust
pub trait Drop {
    fn drop(&mut self);
}
```

当实现了 `Drop` 的类型实例离开作用域时，Rust 会自动调用 `drop()` 方法，无需手动调用。

## 39.2 实现 Drop 的示例

```rust,playable
struct CustomSmartPointer {
    data: String,
}

impl Drop for CustomSmartPointer {
    fn drop(&mut self) {
        println!("正在释放 CustomSmartPointer 中的数据：{}", self.data);
    }
}

fn main() {
    let c = CustomSmartPointer {
        data: String::from("我的对象"),
    };
    let d = CustomSmartPointer {
        data: String::from("另一个对象"),
    };
    println!("自定义智能指针已创建。");
    // c 和 d 离开作用域时，Drop 会自动调用
}
```

输出（顺序与定义相反）：

```
自定义智能指针已创建。
正在释放 CustomSmartPointer 中的数据：另一个对象
正在释放 CustomSmartPointer 中的数据：我的对象
```

## 39.3 Drop 的调用时机

`drop()` 会在值离开作用域时自动调用，不需要也不应该手动调用 `drop()` 方法（手动调用会导致重复释放）。

### 主动释放：std::mem::drop

如果希望在值离开作用域**之前**就释放资源，可以使用标准库提供的 `std::mem::drop` 函数（注意：这不是 `Drop::drop` 方法，而是一个独立的函数）：

```rust,playable
use std::mem;

struct CustomSmartPointer {
    data: String,
}

impl Drop for CustomSmartPointer {
    fn drop(&mut self) {
        println!("正在释放 CustomSmartPointer 中的数据：{}", self.data);
    }
}

fn main() {
    let c = CustomSmartPointer {
        data: String::from("some data"),
    };
    println!("CustomSmartPointer 已创建。");
    mem::drop(c); // 主动释放 c
    println!("CustomSmartPointer 在作用域结束前已释放。");
    // c 此时已失效，不能再使用
}
```

输出：

```
CustomSmartPointer 已创建。
正在释放 CustomSmartPointer 中的数据：some data
CustomSmartPointer 在作用域结束前已释放。
```

## 39.4 Drop 顺序

当多个值离开作用域时，Drop 的调用顺序是**声明顺序的逆序**。对于结构体，字段的 Drop 调用顺序也是**字段定义顺序的逆序**。

### 多个值的 Drop 顺序

```rust,playable
struct A;
impl Drop for A {
    fn drop(&mut self) { println!("A 被释放"); }
}
struct B;
impl Drop for B {
    fn drop(&mut self) { println!("B 被释放"); }
}

fn main() {
    let a = A;
    let b = B;
    // 先声明的后释放：先释放 b，再释放 a
}
```

输出：

```
B 被释放
A 被释放
```

### 结构体字段的 Drop 顺序

结构体字段按照**定义顺序的逆序**释放：

```rust,playable
struct A;
impl Drop for A {
    fn drop(&mut self) { println!("A 释放"); }
}
struct B;
impl Drop for B {
    fn drop(&mut self) { println!("B 释放"); }
}

struct MyStruct {
    a: A,
    b: B,
}

fn main() {
    let s = MyStruct { a: A, b: B };
    // s 离开作用域时，先释放 b，再释放 a
}
```

输出：

```
B 释放
A 释放
```

## 39.5 常见使用场景

| 场景 | Drop 的用途 |
|------|-----------|
| 文件句柄 | 关闭文件 |
| 网络连接 | 关闭 socket |
| 临时文件 | 删除临时文件 |
| 互斥锁 | 释放锁 |
| 内存分配 | 释放堆内存（如 Box、Vec） |

Rust 标准库中的 `File`、`TcpStream`、`MutexGuard` 等都实现了 `Drop`，确保资源在离开作用域时被正确释放，无需手动调用 `close()`。

## 39.6 注意事项

1. **不要手动调用 `Drop::drop`**：手动调用会导致在值离开作用域时再次调用 `drop`，造成重复释放。如需主动释放，使用 `std::mem::drop`。
2. **Drop 中不要 panic**：如果在 `drop()` 中 panic，且程序正在展开（unwinding），会导致程序立即中止（abort）。
3. **Drop 顺序不可依赖于具体值**：不要编写依赖于特定 Drop 顺序的逻辑，因为顺序由编译器确定（声明逆序）。
4. **Drop 不会在移动后调用**：如果值的所有权被移动，新所有者离开作用域时才会调用 `drop`。

## 39.7 练习

### 练习 1：自定义 Drop

定义一个 `TempFile` 结构体，在 `Drop` 实现中打印“删除临时文件：{路径}”。创建两个实例，观察 Drop 调用顺序。

### 练习 2：主动释放资源

编写一个程序，使用 `std::mem::drop` 在作用域结束前主动释放一个资源，验证 `drop` 提前被调用。

### 练习 3：结构体字段 Drop 顺序

定义一个包含三个字段的结构体，每个字段都是实现了 `Drop` 的自定义类型，观察结构体离开作用域时字段的释放顺序。

### 练习 4：Drop 与所有权移动

编写一个程序，将实现了 `Drop` 的值移动给另一个变量，确认原变量不会触发 Drop，新变量离开作用域时才触发 Drop。

## 小结

- `Drop` trait 在值离开作用域时自动调用 `drop()` 方法，用于清理资源
- 不要手动调用 `Drop::drop`，如需主动释放使用 `std::mem::drop`
- 多个值按声明逆序释放，结构体字段按定义逆序释放
- 常用于关闭文件、网络连接、删除临时文件等资源清理
- Drop 中应避免 panic，避免程序中止

## 参考

- [The Rust Programming Language - Drop trait 运行清理代码](https://doc.rust-lang.org/book/ch15-03-drop.html)
- [Rust By Example - Drop](https://doc.rust-lang.org/rust-by-example/std/drop.html)
- [Rust 标准库文档 - Drop](https://doc.rust-lang.org/std/ops/trait.Drop.html)
- [Rust 标准库文档 - mem::drop](https://doc.rust-lang.org/std/mem/fn.drop.html)
