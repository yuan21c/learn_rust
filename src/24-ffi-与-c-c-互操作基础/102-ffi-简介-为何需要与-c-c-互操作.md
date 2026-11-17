# 第 102 章：FFI 简介：为何需要与 C/C++ 互操作

&gt; **本章目标**：理解 FFI（Foreign Function Interface）的概念，了解 Rust 与 C/C++ 互操作的必要性，掌握 FFI 的基本安全模型，能理解为什么需要与 C/C++ 代码互操作。

FFI（Foreign Function Interface，外函数接口）是指一种编程语言调用另一种编程语言编写的函数的机制。Rust 通过 FFI 可以与 C/C++ 等语言编写的代码互操作。

## 102.1 为什么需要 FFI

尽管 Rust 是一门功能完整的语言，但在实际开发中，仍然需要与其他语言的代码交互，主要原因包括：

1. **现有代码库**：许多成熟的库是用 C/C++ 编写的，如 OpenSSL、libcurl、zlib 等
2. **系统 API**：操作系统的系统调用和库函数通常是用 C 语言提供的
3. **性能关键代码**：某些性能关键部分可能需要用 C/C++ 手动优化
4. **生态兼容**：需要与其他语言编写的应用程序集成

## 102.2 FFI 的基本模型

Rust 的 FFI 模型基于 C 语言的调用约定：

```
Rust 代码      FFI 边界      C/C++ 代码
  ↓              ↓            ↓
调用函数 ─────→ 传递参数 ─────→ 执行函数
  ↑              ↑            ↑
接收返回值 ←─── 返回结果 ─────┘
```

## 102.3 安全性考虑

FFI 涉及跨语言调用，编译器无法完全验证安全性：

1. **类型安全**：Rust 编译器无法验证 C 函数的参数类型是否匹配
2. **内存安全**：C 函数可能访问无效内存、发生缓冲区溢出
3. **生命周期**：C 函数可能持有指针超出其生命周期
4. **异常处理**：C++ 的异常机制与 Rust 的 panic 不兼容

因此，所有 FFI 调用都必须包裹在 `unsafe` 块中：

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

## 102.3 FFI 的使用场景

1. **调用系统 API**：调用操作系统提供的 C API
2. **使用现有库**：调用用 C/C++ 编写的库函数
3. **嵌入式开发**：与汇编或 C 代码交互
4. **跨语言集成**：与其他语言编写的组件集成

## 102.4 练习

### 练习 1：调用 C 函数

编写一个程序，使用 FFI 调用 C 标准库的 `abs` 函数，计算一个整数的绝对值。

### 练习 2：定义外部函数

定义一个外部函数声明，在 `unsafe` 块中调用它。

### 练习 3：理解 unsafe

思考：为什么 FFI 调用必须包裹在 `unsafe` 块中？

## 小结

- FFI 是跨语言调用函数的机制
- Rust 通过 FFI 可以与 C/C++ 代码互操作
- FFI 调用必须包裹在 `unsafe` 块中
- FFI 常用于调用系统 API、现有库函数等
- FFI 涉及内存安全风险，需要谨慎使用

## 参考

- [The Rust Programming Language - FFI](https://doc.rust-lang.org/book/ch19-01-unsafe-rust.html)
- [Rust By Example - FFI](https://doc.rust-lang.org/rust-by-example/ffi.html)
- [Rust 标准库文档 - ffi](https://doc.rust-lang.org/std/ffi/index.html)
