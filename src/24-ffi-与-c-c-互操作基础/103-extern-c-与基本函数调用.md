# 第 103 章：extern "C" 与基本函数调用

&gt; **本章目标**：掌握使用 `extern "C"` 块声明外部函数，掌握调用 C 函数的语法，理解 `extern` 关键字的作用，能编写调用 C 库函数的 Rust 代码。

## 103.1 extern "C" 块

使用 `extern "C"` 块声明外部 C 函数：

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

## 103.2 调用外部函数

所有对外部函数的调用都必须包裹在 `unsafe` 块中：

```rust,playable
extern "C" {
    fn puts(s: *const u8);
}

fn main() {
    let s = std::ffi::CString::new("Hello").unwrap();
    unsafe {
        puts(s.as_ptr());
    }
}
```

## 103.3 练习

### 练习 1：调用 abs

编写一个程序，使用 FFI 调用 C 标准库的 `abs` 函数。

### 练习 2：调用 puts

编写一个程序，使用 FFI 调用 C 标准库的 `puts` 函数，打印一个字符串。

## 小结

- `extern "C"` 块用于声明外部 C 函数
- 调用外部函数必须包裹在 `unsafe` 块中
- 外部函数使用 C 调用约定

## 参考

- [The Rust Programming Language - FFI](https://doc.rust-lang.org/book/ch19-01-unsafe-rust.html)
