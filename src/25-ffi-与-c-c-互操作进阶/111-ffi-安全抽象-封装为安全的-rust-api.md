# 第 111 章：FFI 安全抽象：封装为安全的 Rust API

> **本章目标**：理解如何将不安全的 FFI 调用封装为安全的 Rust API，掌握使用封装结构体和 Drop trait 管理资源，能编写安全的 FFI 抽象层。

FFI 调用本质上是不安全的，但可以通过封装层为使用者提供安全的 API。

## 111.1 封装原则

1. **所有不安全操作封装在内部**：外部用户不需要编写 `unsafe` 块
2. **使用 RAII 管理资源**：利用 `Drop` trait 自动释放资源
3. **提供安全的接口**：确保所有公有 API 都是安全的

## 111.2 示例：封装 C 字符串

```rust,playable
use std::ffi::CString;
use std::ffi::CStr;
use std::os::raw::c_char;

extern "C" {
    fn create_string() -> *mut c_char;
    fn free_string(s: *mut c_char);
}

struct MyString {
    ptr: *mut c_char,
}

impl MyString {
    fn new() -> Option<Self> {
        unsafe {
            let ptr = create_string();
            if ptr.is_null() {
                None
            } else {
                Some(Self { ptr })
            }
        }
    }
    
    fn to_string_lossy(&self) -> Option<&str> {
        if self.ptr.is_null() {
            None
        } else {
            unsafe {
                CStr::from_ptr(self.ptr).to_str().ok()
            }
        }
    }
}

impl Drop for MyString {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe {
                free_string(self.ptr);
            }
        }
    }
}

fn main() {
    if let Some(s) = MyString::new() {
        if let Some(text) = s.to_string_lossy() {
            println!("字符串：{}", text);
        }
    }
    // s 自动释放内存
}
```

## 111.3 练习

### 练习 1：封装 C 库

选择一个简单的 C 库，为其编写安全的 Rust 封装层。

### 练习 2：资源管理

实现一个自动释放资源的封装结构体。

## 小结

- 使用 `#[repr(C)]` 确保布局兼容
- 使用 `Drop` trait 自动释放资源
- 将不安全操作封装在安全的 API 中
- 公有 API 应该是安全的，不需要调用者编写 `unsafe`

## 111.4 FFI 安全契约

跨语言 FFI 调用涉及以下安全契约，封装者和调用者都必须遵守：

1. **数据布局兼容**：Rust 结构体与 C 结构体交互时，必须使用 `#[repr(C)]` 确保内存布局一致，字段顺序、对齐方式与 C 端完全匹配。
2. **所有权转移**：跨语言传递指针时，必须明确哪一方负责释放内存。Rust 分配的内存应由 Rust 释放（通过 `Drop`），C 分配的内存应由 C 释放，避免跨语言双重释放或内存泄漏。
3. **异常边界**：C++ 的异常机制与 Rust 的 `panic` 不兼容。FFI 边界绝不允许 `panic` 跨越到 C 代码，应在 Rust 内部捕获 `panic` 并转换为错误码返回。
4. **生命周期**：C 端持有的 Rust 指针，其生命周期不得超过 Rust 端释放该指针的时间点，避免悬垂指针。
5. **线程安全**：若 FFI 对象在多线程间共享，必须确保其类型实现 `Send`/`Sync`，或在 Rust 端加锁保护，避免数据竞争。

## 参考

- [The Rust Programming Language - FFI](https://doc.rust-lang.org/book/ch19-01-unsafe-rust.html)
