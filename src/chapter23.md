# 第二十四章：FFI 与 C/C++ 互操作基础

FFI（Foreign Function Interface，外部函数接口）是 Rust 与其他编程语言（主要是 C 和 C++）互操作的机制。通过 FFI，Rust 可以调用 C 库中的函数，也可以被 C 语言调用。

本章主要讲解 FFI 的基础知识：FFI 简介、`extern "C"`、基本类型互操作、不安全代码与 FFI、跨语言内存管理基础。

## 24.1 FFI 简介：为何需要与 C/C++ 互操作

Rust 是一门现代系统编程语言，但 C 和 C++ 生态中有大量成熟的库（如 OpenSSL、libcurl、zlib 等）。通过 FFI，Rust 可以：

1. 调用已有的 C/C++ 库，无需重新造轮子
2. 将 Rust 代码编译为 C 可调用的库，嵌入到现有 C/C++ 项目中
3. 逐步将旧项目迁移到 Rust，而不需要一次性重写

FFI 涉及**不安全代码（unsafe）**，因为编译器无法验证外部代码的内存安全性，开发者需要自行确保正确性。

## 24.2 extern "C" 与基本函数调用

使用 `extern "C"` 块声明要调用的外部 C 函数。调用外部函数必须放在 `unsafe` 块中：

```rust,playable
use std::os::raw::c_int;

unsafe extern "C" {
    fn abs(input: c_int) -> c_int;
}

fn main() {
    unsafe {
        println!("绝对值：{}", abs(-3));
    }
}
```

### 关键点

- `extern "C"` 表示使用 C 调用约定（ABI），确保函数名和参数传递方式与 C 兼容
- `std::os::raw` 模块提供了与 C 类型对应的原始类型，如 `c_int`、`c_char`、`c_double` 等
- 调用外部函数必须在 `unsafe` 块中，因为编译器无法验证外部函数的行为
- 外部函数默认是不安全的，即使函数本身很安全

### 常用的 C 原始类型

| C 类型 | Rust 类型 | 说明 |
|--------|-----------|------|
| `int` | `c_int` | 有符号整数 |
| `unsigned int` | `c_uint` | 无符号整数 |
| `char` | `c_char` | 字符 |
| `float` | `c_float` | 单精度浮点 |
| `double` | `c_double` | 双精度浮点 |
| `void*` | `*mut c_void` / `*const c_void` | 通用指针 |

## 24.3 基本类型互操作

### 基本标量类型

整数、浮点数、布尔值等标量类型可以直接在 FFI 中传递，只要使用对应的 `c_*` 类型：

```rust,playable
use std::os::raw::{c_int, c_double};

unsafe extern "C" {
    fn add(a: c_int, b: c_int) -> c_int;
    fn multiply(a: c_double, b: c_double) -> c_double;
}

fn main() {
    unsafe {
        println!("{}", add(2, 3));
        println!("{}", multiply(2.5, 3.5));
    }
}
```

### 结构体互操作

要在 Rust 和 C 之间传递结构体，需要使用 `#[repr(C)]` 确保内存布局与 C 兼容：

```rust,playable
use std::os::raw::c_int;

#[repr(C)]
struct Point {
    x: c_int,
    y: c_int,
}

unsafe extern "C" {
    fn distance(p: Point) -> c_int;
}

fn main() {
    let p = Point { x: 3, y: 4 };
    unsafe {
        println!("距离：{}", distance(p));
    }
}
```

### 关键点

- `#[repr(C)]` 告诉编译器使用 C 的内存布局规则，字段顺序、对齐方式与 C 一致
- 结构体字段必须使用 `c_*` 原始类型
- 结构体按值传递时，Rust 和 C 都会复制整个结构体

## 24.4 不安全代码与 FFI

FFI 操作涉及以下不安全操作，都必须放在 `unsafe` 块中：

### 1. 调用外部函数

```rust,playable
unsafe extern "C" {
    fn abs(input: c_int) -> c_int;
}

unsafe {
    let result = abs(-3);
}
```

### 2. 解引用裸指针

裸指针 `*const T` 和 `*mut T` 不携带所有权和借用信息，解引用它们是不安全的：

```rust,playable
unsafe {
    let mut num = 5;
    let r1 = &num as *const i32;
    let r2 = &mut num as *mut i32;

    println!("r1 是：{}", *r1);
    println!("r2 是：{}", *r2);
}
```

### 3. 访问或修改可变静态变量

```rust,playable
static mut COUNTER: u32 = 0;

unsafe {
    COUNTER += 1;
    println!("计数器：{}", COUNTER);
}
```

### 4. 实现不安全 trait

某些 trait 是不安全的，实现它们需要 `unsafe impl`。

### 5. 访问 union 的字段

```rust,playable
union MyUnion {
    f1: u32,
    f2: f32,
}

unsafe {
    let u = MyUnion { f1: 1 };
    println!("{}", u.f1);
}
```

## 24.5 跨语言内存管理基础

内存管理是 FFI 中最容易出错的部分。Rust 和 C/C++ 有不同的内存模型，需要小心处理所有权转移和内存释放。

### Box 与裸指针的转换

```rust,playable
fn main() {
    // 将 Box 转换为裸指针（所有权转移给调用者）
    let b = Box::new(5);
    let raw = Box::into_raw(b);

    unsafe {
        // 从裸指针恢复 Box（重新获得所有权）
        let b2 = Box::from_raw(raw);
        println!("从裸指针恢复：{}", b2);
    }
}
```

### 内存分配责任

- 如果 Rust 分配内存（`Box::new`），应该由 Rust 释放（`Box::from_raw` 或 drop）
- 如果 C 分配内存（`malloc`），应该由 C 释放（`free`）
- 不要混用：不要用 Rust 的 `drop` 释放 C 的 `malloc` 内存，也不要用 C 的 `free` 释放 Rust 的 `Box` 内存

### 字符串互操作

C 字符串是以空字符 `\0` 结尾的字节序列，而 Rust 的 `String` 和 `&str` 不是。跨语言传递字符串时需要注意：

```rust,playable
use std::ffi::{CString, CStr};
use std::os::raw::c_char;

unsafe extern "C" {
    fn c_function(s: *const c_char);
}

fn main() {
    let rust_string = String::from("Hello");
    let c_string = CString::new(rust_string).unwrap();

    unsafe {
        c_function(c_string.as_ptr());
    }
}
```

- `CString`：拥有所有权的、以 `\0` 结尾的 C 字符串
- `CStr`：借用的、以 `\0` 结尾的 C 字符串切片
- `CString::new()` 会检查内部是否包含空字节，如果包含则返回错误

## 24.6 练习题

### 练习 1：调用 C 库函数

编写一个 Rust 程序，调用 C 标准库的 `printf` 函数打印一行文字。

**提示**：
```rust
use std::ffi::CString;
use std::os::raw::c_char;

unsafe extern "C" {
    fn printf(format: *const c_char, ...) -> c_int;
}
```

### 练习 2：结构体传递

定义一个 C 兼结构体 `Rectangle`（包含 `width` 和 `height` 两个 `c_int` 字段），编写一个 C 函数 `area` 计算面积，在 Rust 中调用并打印结果。

**提示**：使用 `#[repr(C)]` 确保内存布局兼容。

### 练习 3：Box 转裸指针

编写一个函数，将 `Box<String>` 转换为裸指针，传递给一个“C 函数”（在 Rust 中模拟），然后从裸指针恢复 `Box` 并打印内容。

**提示**：使用 `Box::into_raw()` 和 `Box::from_raw()`。

### 练习 4：不安全代码审查

检查下面这段代码，找出潜在的不安全问题并说明如何修复：

```rust
let s = String::from("hello");
let ptr = s.as_ptr();
drop(s); // s 被释放了
unsafe {
    println!("{}", *ptr); // 使用后释放（Use After Free）！
}