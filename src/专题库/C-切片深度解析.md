# 第 C 章：切片深度解析

> **本章目标**：理解切片（slice）的概念与作用，掌握字符串切片 `&str` 和数组切片 `&[T]` 的创建与用法，理解切片的借用规则与生命周期，掌握切片模式匹配，能正确使用切片避免不必要的数据拷贝。

---

## 阅读时机

- **建议阅读时机**：阶段0 第005章 Slice 与字符串视图 之后
- **前置知识**：第005章 Slice 与字符串视图
- **阅读建议**：在完成上述章节后，返回本专题深入理解相关知识点。

## 质量等级

- **等级**：高
- **评估说明**：基于内容深度和代码示例完整性评估


---


切片是 Rust 中引用集合中连续元素序列的一种方式，不拥有数据的所有权，只借用。切片让你能够引用数组或字符串的一部分，而无需复制数据。

## 131.1 切片的基本概念

切片是对另一种数据结构中连续元素序列的引用。切片的类型是 `&[T]`（数组切片）或 `&str`（字符串切片），其中 `T` 是元素类型。

切片存储两个信息：
1. 指向序列起始位置的引用
2. 序列的长度

## 131.2 字符串切片（&amp;str）

字符串切片是对 `String` 或字符串字面量的一部分的引用：

```rust,playable
fn main() {
    let s = String::from("hello world");
    let hello = &s[0..5];  // "hello"
    let world = &s[6..11]; // "world"
    println!("{} {}", hello, world);
}
```

### 字符串字面量就是切片

字符串字面量 `"hello"` 的类型就是 `&'static str`，它是一个指向二进制文件中存储的字符串的切片，具有 `'static` 生命周期。

```rust
let s: &str = "hello"; // s 是 &str，指向静态内存
```

### 切片范围必须在字符边界上

Rust 字符串是 UTF-8 编码的，每个字符可能占 1–4 字节。切片范围必须落在字符边界上，否则运行时 panic：

```rust,playable
fn main() {
    let s = "你好世界"; // 每个中文字符 3 字节
    let part = &s[0..3]; // "你"，3 字节，在字符边界上
    println!("{}", part);
    
    // let part = &s[0..2]; // 运行时 panic：字节索引 2 不是字符边界
}
```

### 字符串切片作为函数参数

函数参数优先接受 `&str` 而不是 `String`，这样既可以接受字符串字面量，也可以接受 `String`（通过自动强制转换）：

```rust,playable
fn print_length(s: &str) {
    println!("{}", s.len());
}

fn main() {
    print_length("hello");      // &str 字面量
    let s = String::from("world");
    print_length(&s);           // &String 自动强制转换为 &str
    print_length(s.as_str());   // 显式转换
}
```

## 131.3 数组切片（&amp;[T]）

数组切片是对数组或向量中连续元素序列的引用：

```rust,playable
fn main() {
    let a = [1, 2, 3, 4, 5];
    let slice = &a[1..3]; // [2, 3]
    println!("{:?}", slice);
}
```

### 可变切片

```rust,playable
fn main() {
    let mut a = [1, 2, 3, 4, 5];
    let slice = &mut a[1..3];
    slice[0] = 100;
    println!("{:?}", a); // [1, 100, 3, 4, 5]
}
```

### 切片的通用方法

| 方法 | 说明 |
|------|------|
| `len()` | 返回切片长度 |
| `is_empty()` | 判断是否为空 |
| `first()` | 返回第一个元素的 `Option<&T>` |
| `last()` | 返回最后一个元素的 `Option<&T>` |
| `split_at(mid)` | 在指定位置分割为两个切片 |
| `iter()` | 返回不可变迭代器 |
| `iter_mut()` | 返回可变迭代器 |

```rust,playable
fn main() {
    let a = [1, 2, 3, 4, 5];
    let (left, right) = a.split_at(2);
    println!("{:?} {:?}", left, right); // [1, 2] [3, 4, 5]
}
```

## 131.4 字符串切片 vs String

| 特性 | `String` | `&str` |
|------|---------|--------|
| 所有权 | 拥有 | 借用 |
| 可变性 | 可变 | 不可变 |
| 存储 | 堆 | 栈（引用） |
| 增长 | 可动态增长 | 固定长度 |
| 常见用途 | 需要修改或拥有字符串 | 函数参数、不需要修改的文本 |

**惯用法**：函数参数优先接受 `&str`，需要拥有或修改字符串时使用 `String`。

## 131.5 切片模式匹配

Rust 支持在 `match` 中使用切片模式：

```rust,playable
fn main() {
    let a = [1, 2, 3, 4, 5];
    
    match a {
        [first, second, ..] => {
            println!("前两个：{}, {}", first, second);
        }
        [] => {
            println!("空数组");
        }
    }
}
```

### 切片模式的形式

| 模式 | 说明 |
|------|------|
| `[a, b, ..]` | 匹配至少两个元素，`a` 和 `b` 是前两个，`..` 忽略其余 |
| `[.., a, b]` | 匹配至少两个元素，`a` 和 `b` 是最后两个 |
| `[a]` | 匹配恰好一个元素 |
| `[]` | 匹配空数组/切片 |
| `[first, .., last]` | 匹配至少两个元素，`first` 是首元素，`last` 是尾元素 |

```rust,playable
fn analyze_slice(slice: &[i32]) {
    match slice {
        [] => println!("空"),
        [first] => println!("只有一个元素：{}", first),
        [first, .., last] => println!("首：{}，尾：{}，中间省略", first, last),
        _ => println!("多个元素"),
    }
}

fn main() {
    analyze_slice(&[]);
    analyze_slice(&[42]);
    analyze_slice(&[1, 2, 3, 4, 5]);
}
```

## 131.6 字节切片（&amp;[u8]）

字节切片用于处理原始字节数据：

```rust,playable
fn main() {
    let a = [0, 1, 2, 3, 4];
    let slice = &a[1..3]; // &[u8]
    println!("{:?}", slice);
}
```

字符串字面量也可以视为字节切片：

```rust
let s: &[u8] = b"hello"; // 字节字面量
```

## 131.7 练习

### 练习 1：字符串切片

编写一个函数 `first_word(s: &str) -> &str`，返回字符串中第一个单词（以空格分隔）的切片。如果字符串没有空格，返回整个字符串。

### 练习 2：数组切片修改

编写一个函数，接受一个可变数组切片 `&mut [i32]`，将其中所有元素乘以 2。

### 练习 3：切片模式匹配

编写一个函数，接受 `&[i32]`，使用切片模式匹配打印前两个元素（如果存在），否则打印“元素不足”。

### 练习 4：UTF-8 切片边界

编写一个程序，定义一个包含中文字符的字符串，尝试在非字符边界处进行切片（如 `&s[0..1]`），观察运行时 panic；然后改为在字符边界处切片，确认正常工作。

## 小结

- 切片是对集合中连续元素序列的引用，不拥有所有权
- `&str` 是字符串切片，`&[T]` 是数组切片
- 字符串切片范围必须在 UTF-8 字符边界上，否则运行时 panic
- 函数参数优先接受 `&str`，比 `String` 更通用
- 切片支持模式匹配，如 `[first, .., last]`
- 切片避免了不必要的数据拷贝，提高性能

## 参考

- [The Rust Programming Language - 切片](https://doc.rust-lang.org/book/ch04-03-slices.html)
- [Rust By Example - 切片](https://doc.rust-lang.org/rust-by-example/primitives/slice.html)
- [Rust 标准库文档 - str](https://doc.rust-lang.org/std/primitive.str.html)
- [Rust 标准库文档 - 切片](https://doc.rust-lang.org/std/primitive.slice.html)
