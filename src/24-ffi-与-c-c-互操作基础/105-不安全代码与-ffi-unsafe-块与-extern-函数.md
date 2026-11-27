# 第 105 章：不安全代码与 FFI：unsafe 块与 extern 函数

> **本章深度**：L2 核心机制
> **前置要求**：第 58 章 Unsafe Rust、第 51 章 Pin
> **require**：Rust 1.0+ (FFI 稳定)
> **后续关联**：第 106 章跨语言内存管理、第 111 章 FFI 安全抽象

---

## 105.1 unsafe 块

所有 FFI 调用都必须包裹在 `unsafe` 块中，因为编译器无法验证外部代码的安全性：

```rust,playable
extern "C" {
    fn abs(input: i32) -> i32;
}

fn main() {
    // Safety: abs 是 C 标准库函数，输入 -5 在有效范围内
    // 前置条件: 输入在 i32 范围内，非 INT_MIN
    // 不变量: C 库保证 abs 行为符合标准
    // 后置条件: 返回非负 i32
    // 调用者责任: 输入非 INT_MIN（避免溢出 UB）
    // 违反后果: UB - 溢出行为未定义
    // 验证方法: Miri: cargo miri test
    unsafe {
        println!("绝对值：{}", abs(-5));
    }
}
```

---

## 105.2 extern 函数声明

使用 `extern "C"` 块声明外部函数：

```rust,playable
extern "C" {
    fn abs(input: i32) -> i32;
    fn sqrt(x: f64) -> f64;
    fn puts(s: *const u8);
}
```

### extern 函数安全契约模板

```rust
/// # Safety
/// ## 前置条件
/// - 外部函数签名与 C 端完全匹配（参数类型、返回类型、调用约定）
/// - 参数值满足 C 函数的前置条件（如非空指针、有效范围）
/// - C 函数无副作用破坏 Rust 不变量（如不修改不可变数据）
/// ## 不变量
/// - C 函数遵循 C ABI 调用约定
/// - C 函数不抛出异常（或已在边界捕获）
/// ## 后置条件
/// - 返回值符合声明类型
/// - 全局状态未被破坏
/// ## 调用者责任
/// - 确保参数有效性、生命周期、对齐
/// - 多线程时确保 C 函数线程安全或外部加锁
/// ## 违反后果
/// - UB：栈破坏、内存损坏、数据竞争、未定义行为
/// ## 验证方法
/// - Miri: cargo miri test
/// - 代码审查：FFI 边界契约检查清单
```

---

## 105.3 安全封装

将不安全的 FFI 调用封装在安全的 Rust 函数中：

```rust,playable
extern "C" {
    fn abs(input: i32) -> i32;
}

/// 计算 i32 绝对值（安全封装）
/// 
/// # Safety
/// ## 前置条件
/// - 输入非 i32::MIN（INT_MIN 的绝对值溢出）
/// ## 后置条件
/// - 返回非负 i32
/// ## 调用者责任
/// - 输入非 i32::MIN
/// ## 违反后果
/// - UB：溢出行为未定义（C 标准库 abs(INT_MIN) 未定义）
/// ## 验证方法
/// - 单元测试覆盖边界值
/// - Miri: cargo miri test
pub fn safe_abs(input: i32) -> i32 {
    // Safety: 输入已检查非 i32::MIN
    if input == i32::MIN {
        panic!("i32::MIN 的绝对值溢出");
    }
    unsafe { abs(input) }
}

fn main() {
    println!("绝对值：{}", safe_abs(-5)); // 安全调用，无需 unsafe
    // 注意：safe_abs(i32::MIN) 会 panic 而非 UB
}
```

### 安全封装原则

1. **所有不安全操作封装在内部**：外部用户不需要编写 `unsafe` 块
2. **在封装层验证前置条件**：将 UB 风险转换为 panic 或 Result 错误
3. **使用 RAII 管理资源**：利用 `Drop` trait 自动释放资源
3. **提供安全的接口**：确保所有公有 API 都是安全的

---

## 105.4 练习

### 练习 1：封装 C 函数

编写一个安全的 Rust 函数，封装 C 标准库的 `abs` 函数，包含完整安全契约。

### 练习 2：多个外部函数

定义多个外部函数，在 unsafe 块中调用它们，为每个调用编写安全契约。

---

## 小结

- FFI 调用必须包裹在 `unsafe` 块中
- 使用 `extern "C"` 块声明外部函数
- **所有 FFI 调用必须附带标准化安全契约**（前置条件/不变量/后置条件/调用者责任/违反后果/验证方法）
- 应将不安全的 FFI 调用封装在安全的 Rust 函数中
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