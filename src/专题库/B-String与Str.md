# 第 B 章：String与Str

> **本章目标**：理解 `String`、`&str` 和 `str` 三种类型的区别与关系，掌握它们之间的转换方法，掌握函数参数的选择建议，能正确处理字符串所有权和借用，避免不必要的克隆和分配。

---

## 阅读时机

- **建议阅读时机**：阶段0 第005章 Slice 与字符串视图 之后
- **前置知识**：第002章 变量类型函数控制流、第005章 Slice 与字符串视图
- **阅读建议**：在完成上述章节后，返回本专题深入理解相关知识点。

## 质量等级

- **等级**：高
- **评估说明**：基于内容深度和代码示例完整性评估


---


Rust 的字符串系统是初学者最容易混淆的部分之一。`String`、`&str` 和 `str` 三种类型看似相似，但有本质区别。本章详细讲解它们的关系、转换和使用场景。

## 133.1 三种类型概览

| 类型 | 所有权 | 可变性 | 存储位置 | 大小 | 常见用途 |
|------|--------|--------|----------|------|---------|
| `String` | 拥有 | 可变 | 堆 | 动态 | 需要修改或拥有字符串数据 |
| `&str` | 借用 | 不可变 | 栈（引用） | 固定（2 个 usize） | 函数参数、字符串字面量、不需要修改的文本 |
| `str` | 不可直接使用 | 不可变 | 不固定 | 动态（DST） | 字符串切片的基础类型，总是通过 `&str` 使用 |

### `str` 是什么？

`str` 是一个**动态大小类型（DST, Dynamically Sized Type）**，其大小在编译时未知，因此不能单独存在，必须通过引用 `&str` 或智能指针 `Box<str>` 使用。字符串字面量 `"hello"` 的类型是 `&'static str`。

## 133.2 String：拥有的可变字符串

`String` 是 Rust 标准库提供的可变、可增长、拥有权的 UTF-8 编码字符串类型，数据存储在堆上。

```rust,playable
fn main() {
    let mut s = String::from("hello");
    s.push_str(", world");  // 追加
    s.push('!');            // 追加单个字符
    println!("{}", s);      // hello, world!
}
```

### 创建 String

```rust
let s1 = String::from("hello");      // 从字符串字面量
let s2 = "hello".to_string();        // 从 &str
let s3 = String::from("你好");       // 支持 Unicode
```

## 133.3 &amp;str：借用的字符串切片

`&str` 是对字符串数据的借用引用，不拥有所有权，不可修改。

```rust,playable
fn main() {
    let s = String::from("hello world");
    let slice: &str = &s[0..5];  // "hello"
    println!("{}", slice);
}
```

字符串字面量就是 `&str`：

```rust
let s: &str = "hello";  // &'static str，指向二进制文件中的静态数据
```

## 133.4 转换关系

### String → &amp;str

```rust,playable
fn main() {
    let s = String::from("hello");
    let s_ref: &str = &s;           // 自动解引用转换
    let s_ref2: &str = &s[..];      // 切片语法
    let s_ref3: &str = s.as_str();  // 显式方法
    println!("{} {} {}", s_ref, s_ref2, s_ref3);
}
```

### &amp;str → String

```rust,playable
fn main() {
    let s: &str = "hello";
    let owned: String = s.to_string();   // 从 &str 创建 String
    let owned2: String = String::from(s); // 同上
    println!("{} {}", owned, owned2);
}
```

### 转换开销

| 转换 | 开销 | 说明 |
|------|------|------|
| `String` → `&str` | 无 | 只是借用，不复制数据 |
| `&str` → `String` | 堆分配 + 数据复制 | 需要在堆上分配新内存并复制 |

## 133.5 函数参数的选择

### 建议：参数接受 `&str`

函数参数优先接受 `&str`，这样调用者可以传入 `String`（自动强制转换）或字符串字面量，无需事先转换：

```rust,playable
fn print_length(s: &str) {
    println!("{}", s.len());
}

fn main() {
    print_length("hello");          // &str 字面量，直接传入
    let s = String::from("world");
    print_length(&s);               // &String 自动强制转换为 &str
    print_length(s.as_str());       // 显式转换
}
```

### 何时使用 String 作为参数

只有当函数需要**拥有**字符串数据（例如存储到结构体中、返回给调用者）时，才接受 `String`：

```rust,playable
struct User {
    name: String,  // 结构体拥有数据，使用 String
}

impl User {
    fn new(name: String) -> Self {
        User { name }  // 获取所有权
    }
}
```

## 133.6 常见方法

| 类型 | 常见方法 | 说明 |
|------|---------|------|
| `String` | `push_str`, `push`, `insert`, `replace`, `trim`, `to_lowercase` | 修改或查询 |
| `&str` | `len`, `is_empty`, `contains`, `find`, `split`, `chars`, `bytes`, `as_bytes` | 查询，不修改 |
| `str`（通过 `&str`）| 同上 | 同上 |

```rust,playable
fn main() {
    let s = String::from("  Hello World  ");
    println!("{}", s.trim());           // "Hello World"
    println!("{}", s.to_lowercase());   // "  hello world  "
    
    let sr: &str = &s;
    println!("{}", sr.len());           // 16（字节长度）
    println!("{}", sr.contains("World")); // true
    for c in sr.chars() {
        print!("{} ", c);
    }
    println!();
}
```

## 133.7 避免不必要的克隆

### ❌ 错误示例：不必要的克隆

```rust
fn process(s: String) {
    println!("{}", s);
}

fn main() {
    let s = String::from("hello");
    process(s.clone());  // 不必要的克隆，s 仍然可用
    println!("{}", s);   // s 还能用，但浪费了分配
}
```

### ✅ 正确示例：使用引用

```rust
fn process(s: &str) {
    println!("{}", s);
}

fn main() {
    let s = String::from("hello");
    process(&s);  // 借用，不克隆
    println!("{}", s);   // s 仍然可用
}
```

## 133.8 练习

### 练习 1：String 与 &amp;str 转换

编写一个程序，定义一个 `String` 变量，将其转换为 `&str` 传递给一个函数；再定义一个 `&str` 变量，将其转换为 `String` 并修改后打印。

### 练习 2：函数参数接受 &amp;str

编写一个函数 `count_vowels(s: &str) -> usize`，统计字符串中的元音字母数量。在 `main` 中分别传入字符串字面量和 `String` 变量，验证都能正常工作。

### 练习 3：避免克隆

编写一个程序，对比使用 `clone()` 和使用引用 `&str` 传递字符串的性能差异（可以通过观察代码逻辑理解，不必实际 benchmark）。

### 练习 4：结构体持有字符串

定义一个 `Book` 结构体，包含 `title: String` 字段。实现一个 `new(title: &str) -> Book` 构造函数，在内部将 `&str` 转换为 `String` 存储。

## 小结

- `String`：拥有、可变、堆存储，适合需要修改或拥有字符串数据的场景
- `&str`：借用、不可变、栈引用，适合函数参数和不需要修改的文本
- `str`：动态大小类型，不能单独存在，总是通过 `&str` 使用
- `String` → `&str` 无开销，`&str` → `String` 需要堆分配和复制
- 函数参数优先接受 `&str`，需要拥有数据时使用 `String`
- 避免不必要的 `clone()`，优先使用引用传递

## 参考

- [The Rust Programming Language - 字符串](https://doc.rust-lang.org/book/ch08-02-strings.html)
- [Rust By Example - 字符串](https://doc.rust-lang.org/rust-by-example/std/str.html)
- [Rust 标准库文档 - String](https://doc.rust-lang.org/std/string/struct.String.html)
- [Rust 标准库文档 - str](https://doc.rust-lang.org/std/primitive.str.html)
