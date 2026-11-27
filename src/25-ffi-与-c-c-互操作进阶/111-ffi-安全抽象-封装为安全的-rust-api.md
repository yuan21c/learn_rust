# 第 111 章：FFI 安全抽象：封装为安全的 Rust API

> **本章深度**：L3 高级机制与工程实践
> **前置要求**：第 110 章复杂数据结构互操作
> **require**：Rust 1.0+ (FFI 稳定)
> **后续关联**：专题库 FFI 安全边界

---

FFI 调用本质上是不安全的，但可以通过封装层为使用者提供安全的 API。

---

## 111.1 封装原则

1. **所有不安全操作封装在内部**：外部用户不需要编写 `unsafe` 块
2. **使用 RAII 管理资源**：利用 `Drop` trait 自动释放资源
3. **提供安全的接口**：确保所有公有 API 都是安全的
4. **在封装层验证前置条件**：将 UB 风险转换为 panic 或 Result 错误
5. **为所有内部 unsafe 操作编写安全契约**

---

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
    /// 创建新字符串
    /// 
    /// # Safety
    /// ## 前置条件
    /// - C 函数 create_string 返回有效指针或 null
    /// - 返回的指针由 C 分配，需由 C 释放
    /// ## 不变量
    /// - ptr 非空时指向有效 C 字符串
    /// - MyString 拥有 ptr 的所有权，负责释放
    /// ## 后置条件
    /// - 返回 Some(MyString) 或 None
    fn new() -> Option<Self> {
        // Safety: create_string 返回 C 分配的指针
        // 前置条件: create_string 行为符合约定
        // 不变量: 返回指针由 C 分配，或 null
        // 后置条件: 返回有效指针或 null
        // 调用者责任: 无
        // 违反后果: UB - 空指针解引用、内存泄漏
        // 验证方法: 单元测试、Miri
        unsafe {
            let ptr = create_string();
            if ptr.is_null() {
                None
            } else {
                Some(Self { ptr })
            }
        }
    }
    
    /// 获取字符串内容
    /// 
    /// # Safety
    /// ## 前置条件
    /// - self.ptr 非空、指向有效 C 字符串
    /// - 字符串为有效 UTF-8（或允许损耗转换）
    /// ## 不变量
    /// - self.ptr 指向有效内存
    /// ## 后置条件
    /// - 返回 &str 或 None
    fn to_string_lossy(&self) -> Option<&str> {
        if self.ptr.is_null() {
            None
        } else {
            // Safety: self.ptr 非空、指向有效 C 字符串
            // 前置条件: ptr 非空、指向有效 C 字符串
            // 不变量: ptr 指向有效内存
            // 后置条件: 返回有效 &str 或 None
            unsafe {
                CStr::from_ptr(self.ptr).to_str().ok()
            }
        }
    }
}

impl Drop for MyString {
    fn drop(&mut self) {
        // Safety: self.ptr 由 C 分配，需由 C 释放
        // 前置条件: self.ptr 由 create_string 分配，或 null
        // 不变量: ptr 非空时指向有效内存
        // 后置条件: 内存被正确释放
        // 调用者责任: 无（Drop 自动调用）
        // 违反后果: UB - 双重释放、内存泄漏
        // 验证方法: Miri + Valgrind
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

---

## 111.3 FFI 安全契约核心要素

跨语言 FFI 调用涉及以下安全契约，封装者和调用者都必须遵守：

### 1. 数据布局兼容
Rust 结构体与 C 结构体交互时，必须使用 `#[repr(C)]` 确保内存布局一致，字段顺序、对齐方式与 C 端完全匹配。

### 2. 所有权转移
跨语言传递指针时，必须明确哪一方负责释放内存。Rust 分配的内存应由 Rust 释放（通过 `Drop`），C 分配的内存应由 C 释放，避免跨语言双重释放或内存泄漏。

### 3. 异常边界
C++ 的异常机制与 Rust 的 `panic` 不兼容。FFI 边界绝不允许 `panic` 跨越到 C 代码，应在 Rust 内部捕获 `panic` 并转换为错误码返回。

### 4. 生命周期
C 端持有的 Rust 指针，其生命周期不得超过 Rust 端释放该指针的时间点，避免悬垂指针。

### 5. 线程安全
若 FFI 对象在多线程间共享，必须确保其类型实现 `Send`/`Sync`，或在 Rust 端加锁保护，避免数据竞争。

---

## 111.4 完整安全契约示例

```rust
/// # Safety
/// ## 前置条件
/// - C 端结构体定义与 Rust #[repr(C)] 结构体完全匹配
/// - C 函数遵循标准 C ABI 调用约定
/// - C 函数不抛出异常（或已在边界捕获）
/// - 传入指针非空、对齐、指向有效内存
/// ## 不变量
/// - 内存布局与 C 端完全一致
/// - 调用期间无并发修改共享状态
/// - Rust 侧不 panic 跨越 FFI 边界
/// ## 后置条件
/// - 返回值符合声明类型
/// - 全局状态未被破坏
/// - 所有权转移明确（Rust 释放 Rust 分配，C 释放 C 分配）
/// ## 调用者责任
/// - 确保参数有效性、生命周期、对齐
/// - 多线程时确保 C 函数线程安全或外部加锁
/// - 不在 FFI 边界 panic（使用 catch_unwind 捕获）
/// ## 违反后果
/// - UB：栈破坏、内存损坏、数据竞争、未定义行为
/// - 可能导致：崩溃、数据损坏、安全漏洞
/// ## 验证方法
/// - Miri: `cargo miri test -p <crate>`
/// - 代码审查：FFI 边界契约检查清单
/// - 单元测试：边界值、异常路径
/// - Valgrind/ASan：内存泄漏/双重释放检测
```

---

## 111.5 练习

### 练习 1：封装 C 库

选择一个简单的 C 库，为其编写安全的 Rust 封装层。为所有内部 `unsafe` 操作编写完整安全契约。

### 练习 2：资源管理

实现一个自动释放资源的封装结构体，使用 `Drop` trait 管理资源生命周期。

---

## 小结

- 使用 `#[repr(C)]` 确保结构体布局与 C 兼容
- 使用 `Drop` trait 自动释放资源
- 将不安全操作封装在安全的 API 中
- 公有 API 应该是安全的，不需要调用者编写 `unsafe`
- **所有 FFI 内部 unsafe 操作必须附带标准化安全契约**
- **必须使用 Miri 验证**：`cargo +nightly miri test --workspace`

---

## 标准化安全契约模板

```rust
/// # Safety
///
/// ## 前置条件
/// - [调用前必须满足的条件，如指针有效、对齐、生命周期等]
/// - 示例：`ptr` 必须非空、正确对齐、指向有效内存
///
/// ## 不变量
/// - [代码维护的不变量，如数据结构完整性、所有权状态等]
/// - 示例：队列节点形成有效链表、无循环引用
///
/// ## 后置条件
/// - [执行后保证的状态，如返回值有效、状态更新等]
/// - 示例：返回的指针指向已初始化内存
///
/// ## 调用者责任
/// - [调用者必须保证的条件，如不移动数据、不同时访问等]
/// - 示例：调用者必须保证 `Pin<Box<T>>` 指向的数据永不移动
///
/// ## 违反后果
/// - 未定义行为：[具体 UB 类型，如悬垂指针、双重释放、数据竞争等]
/// - 可能导致：崩溃、数据损坏、安全漏洞、编译器优化导致的逻辑错误
///
/// ## 验证方法
/// - Miri: `cargo miri test -p <crate>`
/// - 审查清单: [关键审查点]
/// - 测试用例: [覆盖边界情况的测试]
```

---

## 参考

- [The Rust Programming Language - FFI](https://doc.rust-lang.org/book/ch19-01-unsafe-rust.html)
- [docs/unsafe-safety-contract-template.md](../docs/unsafe-safety-contract-template.md) - 标准化安全契约模板
- [第 58 章：不安全 Rust](../17-高级特性/58-不安全-rust-五种兵器与-unsafe-块.md) - 核心章节