# 第 105 章：不安全代码与 FFI：unsafe 块与 extern 函数

> **本章目标**：理解 unsafe 块在 FFI 中的作用，掌握 extern 函数的声明和调用，理解 FFI 中的安全边界，能编写正确的 FFI 调用代码。

## 105.1 unsafe 块

所有 FFI 调用都必须包裹在 `unsafe` 块中，因为编译器无法验证外部代码的安全性：

```rust,playable
extern "C" {
    fn abs(input: i32) -> i32;
}

fn main() {
    unsafe {
        println!("绝对值：{}", abs(-5));
    }
}
```

## 105.2 extern 函数声明

使用 `extern "C"` 块声明外部函数：

```rust,playable
extern "C" {
    fn abs(input: i32) -> i32;
    fn sqrt(x: f64) -> f64;
    fn puts(s: *const u8);
}
```

## 105.3 安全封装

将不安全的 FFI 调用封装在安全的 Rust 函数中：

```rust,playable
extern "C" {
    fn abs(input: i32) -> i32;
}

pub fn safe_abs(input: i32) -> i32 {
    // 注意：C 标准库的 abs() 对 i32::MIN（INT_MIN）的行为是未定义的，
    // 因为 INT_MIN 的绝对值无法用 i32 表示。直接封装为“安全”函数
    // 具有误导性。生产代码中应优先使用 Rust 原生的 i32::abs()，
    // 或在调用前检查输入是否为 i32::MIN。
    unsafe { abs(input) }
}

fn main() {
    println!("绝对值：{}", safe_abs(-5)); // 安全调用，无需 unsafe
    // 注意：safe_abs(i32::MIN) 会触发未定义行为
}
```

## 105.4 练习

### 练习 1：封装 C 函数

编写一个安全的 Rust 函数，封装 C 标准库的 `abs` 函数。

### 练习 2：多个外部函数

定义多个外部函数，在 unsafe 块中调用它们。

## 小结

- FFI 调用必须包裹在 `unsafe` 块中
- 使用 `extern "C"` 块声明外部函数
- 应将不安全的 FFI 调用封装在安全的 Rust 函数中

## 参考

- [The Rust Programming Language - FFI](https://doc.rust-lang.org/book/ch19-01-unsafe-rust.html)
