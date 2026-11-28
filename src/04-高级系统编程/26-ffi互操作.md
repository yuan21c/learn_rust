# 第 26 章：FFI 互操作

> **本章深度**：L2 核心机制
> **前置要求**：第 22 章 Unsafe Rust、第 17 章 Pin/Unpin
> **require**：Rust 1.0+ (FFI 稳定)
> **后续关联**：第 27 章性能工程、专题库/FFI 安全边界

---

## Problem：为什么需要 FFI？

### 核心痛点：生态互操作

| 场景 | 原因 | 替代方案 |
|------|--------|----------|
| 调用 C 库 | 生态成熟、性能关键 | 重写成本极高 |
| 系统调用 | OS API 多为 C | 内联汇编不可维护 |
| 嵌入式开发 | 硬件厂商提供 C SDK | Rust 生态尚未覆盖 |
| 渐进式迁移 | 大型 C/C++ 代码库 | 全部重写风险极高 |

### 如果没有 FFI 会怎样？

- 无法使用成熟 C 生态（OpenSSL、FFmpeg、SQLite 等）
- 无法直接调用系统 API
- 无法渐进式重写遗留系统

---

## Motivation：FFI 的设计动机

### 设计目标

1. **零成本抽象**：调用 C 函数零开销
2. **类型安全**：Rust 侧类型系统保护边界
3. **内存安全**：明确所有权转移边界
4. **零成本抽象**：无运行时开销

### 核心洞察

**FFI = 边界**。Rust 侧安全，C 侧不安全。边界处必须建立**契约**：谁分配谁释放、生命周期谁负责、线程安全谁保证。

---

## Mechanism：FFI 核心机制

### 基础语法

```rust
// 声明外部函数
extern "C" {
    fn abs(input: i32) -> i32;
    fn sqrt(x: f64) -> f64;
}

// 调用
fn main() {
    unsafe {
        println!("{}", abs(-5));
    }
}
```

### 类型映射表

| Rust 类型 | C 类型 | 说明 |
|-----------|--------|------|
| `i8` | `signed char` | 有符号 8 位 |
| `u8` | `unsigned char` | 无符号 8 位 |
| `i32` | `int` | 有符号 32 位 |
| `u32` | `unsigned int` | 无符号 32 位 |
| `f32` | `float` | 单精度 |
| `f64` | `double` | 双精度 |
| `bool` | `bool` (C99) | 布尔值 |
| `*const T` | `const T*` | 常量指针 |
| `*mut T` | `T*` | 可变指针 |
| `&T` | `const T*` | 隐式转换 |
| `&mut T` | `T*` | 隐式转换 |

---

## Usage：FFI 常见模式

### 基础调用

```rust
extern "C" {
    fn abs(input: i32) -> i32;
    fn sqrt(x: f64) -> f64;
}

fn main() {
    // Safety: abs 是 C 标准库函数，输入 -5 在有效范围内
    unsafe {
        println!("绝对值：{}", abs(-5));
        println!("平方根：{}", sqrt(16.0));
    }
}
```

### 字符串处理

```rust
use std::ffi::{CString, CStr};
use std::os::raw::c_char;

extern "C" {
    fn process_string(s: *const c_char) -> *mut c_char;
    fn free_string(s: *mut c_char);
}

fn main() {
    let input = CString::new("hello").unwrap();
    
    unsafe {
        let result_ptr = process_string(input.as_ptr());
        let result = CStr::from_ptr(result_ptr).to_string_lossy();
        println!("结果：{}", result);
        free_string(result_ptr as *mut c_char);
    }
}
```

### 结构体互操作

```rust
#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

extern "C" {
    fn print_point(p: Point);
}

fn main() {
    let p = Point { x: 1, y: 2 };
    // Safety: Point 使用 #[repr(C)] 保证与 C 布局一致
    unsafe { print_point(p); }
}
```

### 回调函数

```rust
extern "C" {
    fn register_callback(callback: extern "C" fn(i32));
    fn trigger_callback(value: i32);
}

extern "C" fn my_callback(value: i32) {
    println!("回调收到：{}", value);
}

fn main() {
    // Safety: my_callback 符合 extern "C" fn(i32) 签名
    unsafe {
        register_callback(my_callback);
        trigger_callback(42);
    }
}
```

---

## Trade-offs：FFI 的代价与边界

| 维度 | 优势 | 代价/风险 |
|------|------|-----------|
| 性能 | 零开销调用 | 无运行时检查 |
| 互操作 | 访问海量 C 生态 | 安全边界模糊 |
| 内存控制 | 精确控制生命周期 | 手动管理负担重 |
| 类型安全 | Rust 侧强保证 | C 侧无保护 |

### 适用 vs 避免

- **适用**：系统调用、成熟 C 库、性能热点、嵌入式开发
- **避免**：纯 Rust 能解决的场景、原型开发、安全关键路径

---

## Practice：实践验证

### 知识点练习（L1）：调用 C 函数

**目标**：使用 FFI 调用 C 标准库的 `abs` 函数

```rust
extern "C" {
    fn abs(input: i32) -> i32;
}

fn main() {
    // Safety: abs 是标准库函数
    unsafe {
        println!("{}", abs(-42));
    }
}
```

**验收**：
- [ ] 编译通过
- [ ] 输出 `42`
- [ ] 能解释为什么需要 `unsafe`

### 进阶挑战（L2）：封装 C 字符串处理

**目标**：封装 C 的 `strdup` 和 `free`

```rust
extern "C" {
    fn strdup(s: *const c_char) -> *mut c_char;
    fn free(ptr: *mut c_void);
}

fn dup_string(s: &str) -> String {
    // Safety: 封装 strdup/free
    todo!()
}
```

**验收**：
- [ ] 编译通过
- [ ] 正确处理内存释放
- [ ] 支持 UTF-8

### 常见错误诊断

```rust,compile_fail
extern "C" {
    fn abs(input: i32) -> i32;
}

fn main() {
    abs(-5); // 错误：缺少 unsafe
}
```