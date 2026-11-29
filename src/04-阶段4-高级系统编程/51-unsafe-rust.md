# 第 51 章：不安全 Rust：五种兵器与 unsafe 块

> **本章深度**：L3 高级机制与工程实践
> **前置要求**：第 3 章所有权、第 4 章借用、第 33 章生命周期、第 46 章 Pin 与 Unpin
> **require**：Rust 1.0+ (unsafe 稳定)
> **后续关联**：第 84 章 FFI 安全抽象、第 104 章不错的 unsafe 队列、第 125 章别名模型与 Miri 实战

---

## 为什么需要 Unsafe Rust

Rust 的核心承诺是内存安全与类型安全，这通过借用检查器在编译期强制执行。但有些操作编译器无法静态验证，Rust 提供了**不安全 Rust（Unsafe Rust）**作为逃生舱，允许程序员在明确知道自己在做什么时绕过某些安全检查。

### Problem：为什么需要 Unsafe Rust？

Rust 的安全保证建立在编译期借用检查之上。但某些操作编译器无法静态验证：
- 与 C/C++ 互操作（FFI）
- 实现借用检查器无法理解的数据结构（如自引用、无锁队列）
- 性能关键路径的手动优化
- 操作系统底层交互

Unsafe Rust 是**逃生舱**，不是常规工具。它将安全验证责任从编译器转移给程序员。

### Motivation：设计动机

Rust 的设计目标是：**无 GC、无数据竞争、零成本抽象**。但编译期借用检查器有盲区：

| 场景 | 为什么编译器无法验证 | Unsafe 解决方案 |
|------|---------------------|----------------|
| FFI 互操作 | C 代码无生命周期/所有权信息 | `extern "C"` + 裸指针 |
| 自引用结构体 | 编译器无法跟踪移动后的指针有效性 | `Pin` + `PhantomPinned` |
| 无锁数据结构 | 编译器无法推导原子操作的正确性 | 原子操作 + 内存序 |
| 硬件/OS 交互 | 寄存器、内存映射 IO 无类型系统 | `asm!`、裸指针、内存映射 |

**Unsafe Rust 是逃生舱，不是常规工具。** 它将安全验证责任从编译器转移给程序员。只有在确实需要绕过编译器检查时，才考虑使用 `unsafe`。

---

## 安全契约标准化模板

> **所有 `unsafe` 代码块、函数、trait 实现必须包含此契约文档。**
> 详见：`docs/unsafe-safety-contract-template.md`

```rust
/// # Safety
///
/// ## 前置条件
/// - [调用前必须满足的条件，如指针有效、对齐、生命周期等]
///
/// ## 不变量
/// - [代码维护的不变量，如数据结构完整性、所有权状态等]
///
/// ## 后置条件
/// - [执行后保证的状态，如返回值有效、状态更新等]
///
/// ## 调用者责任
/// - [调用者必须保证的条件，如不移动数据、不同时访问等]
///
/// ## 违反后果
/// - 未定义行为：[具体 UB 类型，如悬垂指针、双重释放、数据竞争等]
///
/// ## 验证方法
/// - Miri: `cargo miri test -p <crate>`
/// - 审查清单: [关键审查点]
/// - 测试用例: [覆盖边界情况的测试]
```

---

## 五种兵器与标准化契约示例

不安全 Rust 的能力集合被称为"五种兵器"，每种都有标准化的安全契约模式。

---

### 兵器 1：解引用裸指针（`*const T`、`*mut T`）

裸指针与引用 `&T` / `&mut T` 的区别：
- 可以为空（null）
- 没有借用规则限制（可以同时拥有多个可变裸指针）
- 没有生命周期保证
- 解引用需要 `unsafe` 块

```rust,playable
fn main() {
    let num = 5;
    let r1 = &num as *const i32;
    let r2 = &num as *const i32;

    // Safety: r1/r2 非空、对齐、指向有效内存、生命周期覆盖本次解引用
    // 不变量: r1/r2 指向的内存未被同时可变借用
    // 后置条件: 返回的值是有效的 i32
    // 调用者责任: 保证 ptr 有效性、对齐、生命周期
    // 违反后果: UB - 悬垂指针、未初始化读取、别名违规
    // 验证方法: Miri: `cargo miri test`
    unsafe {
        println!("r1 是：{}", *r1);
        println!("r2 是：{}", *r2);
    }
}
```

---

### 兵器 2：调用不安全函数（`unsafe fn`）

某些标准库函数被标记为 `unsafe`，调用时必须包裹在 `unsafe` 块中：

```rust,playable
fn main() {
    // Safety: 调用者已确认满足 dangerous() 的所有前置条件
    // 违反后果: 传播 dangerous() 的 UB
    unsafe {
        dangerous();
    }
}

/// # Safety
/// ## 前置条件
/// - 无（示例函数无前置条件）
/// ## 违反后果
/// - 无（示例函数无 UB）
unsafe fn dangerous() {
    println!("这是一个不安全函数");
}
```

---

### 兵器 3：访问/修改可变静态变量（`static mut`）

读写 `static mut` 变量是不安全的，因为 Rust 无法在编译期验证多线程访问的数据竞争：

```rust,playable
static mut COUNTER: u32 = 0;

fn main() {
    // Safety: 单线程访问，无并发数据竞争
    // 调用者责任: 多线程环境必须同步
    // 违反后果: UB - 数据竞争
    unsafe {
        COUNTER += 1;
        println!("计数器：{}", COUNTER);
    }
}
```

### 多线程数据竞争警告

`static mut` 在多线程环境下读写会导致**数据竞争**，属于未定义行为。Rust 无法在编译期验证多个线程同时访问 `static mut` 变量的安全性，因此：

1. **仅在单线程场景下使用**：如果确定程序只有一个线程访问该变量，可以谨慎使用 `static mut`。
2. **多线程场景请使用原子类型**：如果需要在多线程间共享可变计数器或状态，应优先使用 `std::sync::atomic` 模块中的原子类型（如 `AtomicU32`、`AtomicBool` 等），它们提供线程安全的读写操作，不需要 `unsafe`。

```rust,playable
use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);

fn main() {
    COUNTER.fetch_add(1, Ordering::SeqCst);
    println!("计数器：{}", COUNTER.load(Ordering::SeqCst));
}
```

原子类型在多线程环境下是安全的，避免了 `static mut` 的数据竞争风险。

---

### 兵器 4：实现不安全 Trait

某些 trait 被标记为 `unsafe`，实现它们时需要 `unsafe impl`：

```rust
/// # Safety
/// ## 不变量
/// - 实现满足 Trait 文档的所有安全契约
/// ## 违反后果
/// - UB：调用方依赖契约导致未定义行为
unsafe trait Foo {
    fn foo(&self);
}

unsafe impl Foo for i32 {
    fn foo(&self) {
        println!("i32 实现了 Foo");
    }
}
```

---

### 兵器 5：访问联合体字段

联合体（union）与结构体类似，但所有字段共享同一块内存。读取联合体字段是不安全的：

```rust,playable
#[repr(C)]
union MyUnion {
    i: i32,
    f: f64,
}

fn main() {
    let u = MyUnion { i: 1 };
    // Safety: 读取字段与最后写入字段类型一致（i32）
    // 联合体已正确初始化
    // 违反后果: UB - 类型模糊读取、未初始化读取
    unsafe {
        println!("u.i = {}", u.i);
    }
}
```

### 联合体的未定义行为

读取联合体字段时，程序员必须保证读取的字段与最后一次写入的字段类型一致。如果写入 `i32` 字段后读取 `f64` 字段（或反之），属于**类型模糊读取（type punning）**，是未定义行为。

此外，读取未初始化的联合体字段也是未定义行为。在使用联合体之前，应确保至少有一个字段已被正确初始化。

正确的做法是：始终通过同一字段读写，或使用 `std::mem::MaybeUninit` 等工具处理未初始化内存。

---

## 别名规则与 Stacked Borrows

Rust 的核心安全假设：**任意时刻，要么唯一可变访问，要么共享不可变访问。**

### Stacked Borrows 模型

Stacked Borrows 是 Rust 用于定义别名规则的形式化模型，Miri 使用它来检测别名违规。

| 概念 | 说明 |
|------|------|
| **标签** | 每个指针创建时分配唯一标签 |
| **栈** | 每个内存位置维护标签栈，记录借用历史 |
| **权限** | 栈顶标签决定当前访问权限 |

### 栈操作规则

1. **创建 `&mut`**：推入独占标签，移除所有共享标签
2. **创建 `&`**：推入共享标签（需栈顶兼容）
3. **通过 `&mut` 访问**：栈顶必须是该标签的独占权限
4. **通过 `&` 访问**：栈顶必须包含该共享标签
5. **标签过期**：引用离开作用域，标签从栈移除

### Tree Borrows（演进）

- 更精确的别名追踪
- 区分"读"和"写"权限
- 兼容更多合法模式（如内部可变性）

### 典型违规模式与 Miri 检测

| 违规模式 | 代码示例 | Miri 报告 |
|----------|----------|-----------|
| 同时可变/不可变 | `let x = &mut v; let y = &v;` | `Mutable aliasing` |
| 释放后使用 | `drop(v); let _ = *ptr;` | `Use after free` |
| 双重释放 | `drop(v); drop(v);` | `Double free` |
| 未初始化读取 | `let x: i32; let _ = x;` | `Uninitialized memory` |
| 栈上 Pin 移动 | `let mut x = ...; let p = Pin::new_unchecked(&mut x); move x;` | `Pin moved` |

---

## Miri 实战工作流

### 安装

```bash
rustup component add miri
```

### 运行测试

```bash
cargo miri test -p <crate>
cargo miri run --example <example>
```

### 报告解读

| 报告类型 | 含义 | 典型修复 |
|----------|------|----------|
| `Undefined Behavior` | 栈借用违规 | 检查指针创建/使用时机 |
| `Data Race` | 数据竞争 | 添加同步、使用原子操作 |
| `Invalid Memory Access` | 释放后使用/未初始化 | 检查 Drop 顺序、初始化顺序 |
| `Alignment` | 对齐要求不满足 | 使用 `align_of`、正确转换 |

### 常见 UB 分类与修复清单

1. 悬垂指针 → 检查生命周期、Drop 顺序
2. 双重释放 → 所有权转移正确性
3. 数据竞争 → 原子操作、锁、通道
4. 未初始化读取 → `MaybeUninit` 正确使用
5. 别名违规 → 缩短借用作用域、重构

---

## 不安全代码的责任

使用 `unsafe` 时，程序员需要自己确保：
- 不创建悬垂指针
- 不造成数据竞争
- 不违反汇编级别的不变量
- 不调用可能导致未定义行为的函数

Rust 编译器不会检查这些，一旦出错，行为是未定义的（可能崩溃、可能静默产生错误结果）。

### 未定义行为（UB）常见场景

在不安全 Rust 中，以下操作会导致未定义行为，程序员必须避免：

1. **解引用空指针或悬垂指针**：解引用 `null` 指针或已释放内存的指针。
2. **违反借用规则**：同时存在多个可变引用，或可变引用与不可变引用共存于同一数据。
3. **未初始化内存读取**：读取未初始化的内存（如 `MaybeUninit<T>` 未正确初始化直接读取）。
4. **破坏数据结构不变量**：例如修改 `Vec` 的长度字段导致与实际分配容量不一致。
5. **数据竞争**：多线程同时对同一内存进行非原子读写，其中至少一次是写操作。

### UB 的后果

未定义行为意味着 Rust 语言规范不保证程序的任何行为。可能的后果包括：

- 程序立即崩溃（段错误、非法指令）
- 静默产生错误结果（难以调试的逻辑错误）
- 优化后的表现与未优化时不同（编译器基于"未发生 UB"的假设进行优化）
- 不同平台、不同编译器版本表现不一致

因此，`unsafe` 块中的代码必须经过仔细审查，必要时使用 Miri 等工具验证。

---

## Miri 完整工作流指导

### 安装

```bash
rustup component add miri
```

### 运行测试

```bash
cargo miri test -p <crate>
cargo miri run --example <example>
```

### 报告解读

| 报告类型 | 含义 | 典型修复 |
|----------|------|----------|
| `Undefined Behavior` | 栈借用违规 | 检查指针创建/使用时机 |
| `Data Race` | 数据竞争 | 添加同步、使用原子操作 |
| `Invalid Memory Access` | 释放后使用/未初始化 | 检查 Drop 顺序、初始化顺序 |
| `Alignment` | 对齐要求不满足 | 使用 `align_of`、正确转换 |

### 常见 UB 分类与修复清单

1. 悬垂指针 → 检查生命周期、Drop 顺序
2. 双重释放 → 所有权转移正确性
3. 数据竞争 → 原子操作、锁、通道
4. 未初始化读取 → `MaybeUninit` 正确使用
5. 别名违规 → 缩短借用作用域、重构

---

## 标准化安全契约模板

> 详见：`docs/unsafe-safety-contract-template.md`

本章所有示例均使用此模板，请遵循。

---

## 五种兵器典型契约示例（完整版）

### 1. 解引用裸指针
```rust
/// # Safety
/// ## 前置条件
/// - `ptr` 非空、正确对齐、指向已初始化 `T`
/// - `ptr` 生命周期覆盖本次解引用
/// ## 不变量
/// - `ptr` 指向的内存未被同时可变借用
/// ## 后置条件
/// - 返回 `&T` 或 `&mut T` 指向有效内存
/// ## 调用者责任
/// - 保证 `ptr` 有效性、对齐、生命周期
/// ## 违反后果
/// - UB：悬垂指针、未初始化读取、别名违规
/// ## 验证方法
/// - Miri: `cargo miri test`
```

### 2. 调用不安全函数
```rust
/// # Safety
/// ## 前置条件
/// - 满足被调用函数的所有前置条件
/// ## 违反后果
/// - 传播被调用函数的 UB
```

### 3. 访问/修改可变静态变量
```rust
/// # Safety
/// ## 前置条件
/// - 单线程访问、或使用原子操作/锁同步
/// ## 调用者责任
/// - 多线程环境必须同步
/// ## 违反后果
/// - UB：数据竞争
```

### 4. 实现不安全 Trait
```rust
/// # Safety
/// ## 不变量
/// - 实现满足 Trait 文档的所有安全契约
/// ## 违反后果
/// - UB：调用方依赖契约导致未定义行为
```

### 5. 访问联合体字段
```rust
/// # Safety
/// ## 前置条件
/// - 读取字段与最后写入字段类型一致
/// - 联合体已正确初始化
/// ## 违反后果
/// - UB：类型模糊读取、未初始化读取
```

---

## 练习

### 练习 1：裸指针解引用

编写一个程序，创建一个整数变量，获取其不可变裸指针，在 `unsafe` 块中解引用并打印。为 `unsafe` 块编写完整安全契约。

### 练习 2：不安全函数

编写一个标记为 `unsafe fn` 的函数，在 `main` 中使用 `unsafe` 块调用它。为函数和调用处编写完整安全契约。

### 练习 3：可变静态变量

定义 `static mut COUNTER: i32`，在 `unsafe` 块中修改并打印它，观察多次运行的结果。为 `unsafe` 块编写完整安全契约，并思考多线程场景下的问题。

### 练习 4：联合体

定义一个包含 `i32` 和 `f64` 的联合体，在 `unsafe` 块中读取不同字段，观察内存重叠的效果。为 `unsafe` 块编写完整安全契约，并解释为什么类型模糊读取是 UB。

### 练习 5：Miri 实战

对 `examples/unsafe_queue` 运行 `cargo +nightly miri test`，分析输出（应无 UB）。尝试故意引入一个别名违规，观察 Miri 报告。

---

## 小结

- `unsafe` 允许执行五种操作：解引用裸指针、调用不安全函数、访问可变静态变量、实现不安全 trait、访问联合体字段
- `unsafe` 不关闭借用检查器，程序员需要自己保证内存安全
- **所有 `unsafe` 代码必须包含标准化安全契约**（前置条件/不变量/后置条件/调用者责任/违反后果/验证方法）
- `unsafe` 块中的代码可能导致未定义行为，应谨慎使用
- 不安全代码应封装在安全的抽象中，对外提供安全接口
- **必须使用 Miri 验证**：`cargo +nightly miri test --workspace`
- 别名规则通过 Stacked Borrows/Tree Borrows 形式化，Miri 可检测违规

---

## 参考

- [The Rust Programming Language - 不安全 Rust](https://doc.rust-lang.org/book/ch19-01-unsafe-rust.html)
- [The Rust Nomicon - 不安全 Rust](https://doc.rust-lang.org/nomicon/)
- [Rust 标准库文档 - unsafe](https://doc.rust-lang.org/std/primitive.pointer.html)
- [Miri 文档](https://github.com/rust-lang/miri)
- [Stacked Borrows 论文](https://plv.mpi-sws.org/rustbelt/)
- [The Rustonomicon - 别名规则](https://doc.rust-lang.org/nomicon/aliasing.html)
- [docs/unsafe-safety-contract-template.md](../docs/unsafe-safety-contract-template.md) - 本教程标准化安全契约模板

---

## 标准化安全契约模板（完整版）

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

- [The Rust Programming Language - 不安全 Rust](https://doc.rust-lang.org/book/ch19-01-unsafe-rust.html)
- [The Rust Nomicon - 不安全 Rust](https://doc.rust-lang.org/nomicon/)
- [Rust 标准库文档 - unsafe](https://doc.rust-lang.org/std/primitive.pointer.html)
- [Miri 文档](https://github.com/rust-lang/miri)
- [Stacked Borrows 论文](https://plv.mpi-sws.org/rustbelt/)
- [The Rustonomicon - 别名规则](https://doc.rust-lang.org/nomicon/aliasing.html)
- [docs/unsafe-safety-contract-template.md](../docs/unsafe-safety-contract-template.md) - 本教程标准化安全契约模板