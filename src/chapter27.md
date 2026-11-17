# 第二十七章：性能分析与优化进阶

本章深入讲解性能优化的进阶话题：内存布局与数据局部性、字符串操作性能、move 语义深入、Clone 与 Copy、CPU 缓存优化、堆与栈、内存分配器、LLVM/LTO/PGO 编译优化、编译速度提升。

## 27.1 内存布局与数据局部性：结构体排列、缓存行

### 结构体填充与对齐

Rust 结构体的字段会按照声明顺序排列，编译器会在字段之间插入填充字节以满足对齐要求。字段顺序不同会导致结构体大小不同：

```rust,playable
use std::mem::size_of;

#[repr(C)]
struct PersonBad {
    a: u8,   // 1 字节
    b: u64,  // 8 字节，需要对齐到 8 字节边界，中间插入 7 字节填充
    c: u8,   // 1 字节
}

#[repr(C)]
struct PersonGood {
    a: u8,   // 1 字节
    c: u8,   // 1 字节
    b: u64,  // 8 字节，紧凑排列
}

fn main() {
    println!("PersonBad 大小：{}", size_of::<PersonBad>());   // 24 字节
    println!("PersonGood 大小：{}", size_of::<PersonGood>()); // 16 字节
}
```

### 数据局部性

CPU 缓存行（Cache Line）通常是 64 字节。如果经常一起访问的数据在内存中靠近，缓存命中率会更高。在处理大量结构体数组时，应该：

1. 将经常一起访问的字段放在结构体中相邻位置
2. 避免结构体过大，导致一次缓存行加载无法覆盖有用数据
3. 考虑使用结构体数组（AoS）还是数组结构体（SoA）的布局，根据访问模式选择

```rust,playable
// 如果经常只访问 x 和 y，不需要 z，可以考虑分开存储
struct Point {
    x: f64,
    y: f64,
    z: f64, // 如果很少访问，它会浪费缓存带宽
}
```

## 27.2 字符串操作性能

### String vs &str

- `String` 是堆分配的、可增长的字符串，拥有所有权
- `&str` 是字符串切片，是对字符串数据的借用，不拥有所有权

在函数参数中，优先使用 `&str` 而不是 `&String`，因为 `&str` 更通用，可以接受 `String` 和字符串字面量：

```rust,playable
// 不太优雅
fn print_string(s: &String) {}

// 更好
fn print_string(s: &str) {}
```

### 字符串拼接

使用 `format!` 或 `push_str` 比使用 `+` 运算符更高效，因为 `+` 会移动所有权并可能导致多次分配：

```rust,playable
// 不太优雅
let s = "Hello".to_string() + " " + &"world".to_string();

// 更好
let s = format!("{} {}", "Hello", "world");

// 或者
let mut s = String::from("Hello");
s.push_str(" ");
s.push_str("world");
```

### 避免不必要的 to_string()

```rust,playable
// 不必要
let s: String = "hello".to_string();

// 更好，直接使用字符串字面量
let s: &str = "hello";
```

## 27.3 move 语义深入

Rust 的 move 语义意味着赋值或函数参数传递时，所有权会转移，原变量不可再使用。这避免了浅拷贝和双重释放问题。

```rust,playable
fn main() {
    let s1 = String::from("hello");
    let s2 = s1; // 所有权移动给 s2
    // println!("{}", s1); // 编译错误：s1 已被移动
    println!("{}", s2);
}
```

对于实现了 `Copy` trait 的类型（如整数、浮点数、布尔值、字符、元组中仅包含 Copy 类型的元组），赋值会自动复制，原变量仍可使用。

对于没有实现 `Copy` 的类型，如果需要复制，可以显式调用 `.clone()`（深拷贝）或 `.copy()`（如果实现了 `Copy`）。

### 何时使用 move

- 将所有权转移给函数，函数负责后续生命周期
- 将所有权转移给新线程（`thread::spawn`）
- 避免不必要的深拷贝，提升性能

## 27.4 Clone 与 Copy

### Clone

`Clone` trait 提供 `.clone()` 方法进行显式深拷贝：

```rust,playable
let s1 = String::from("hello");
let s2 = s1.clone(); // 深拷贝，s1 和 s2 各自拥有独立的内存
println!("s1 = {}, s2 = {}", s1, s2);
```

### Copy

`Copy` 类型在赋值时自动复制，不需要 `.clone()`：

```rust,playable
let x = 5;
let y = x; // 自动复制，x 仍可使用
println!("x = {}, y = {}", x, y);
```

可以为自定义类型派生 `Copy`，但前提是该类型所有字段都实现了 `Copy`：

```rust,playable
#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}
```

### Clone 与 Copy 的选择

| 特性 | Clone | Copy |
|------|-------|------|
| 复制方式 | 显式调用 `.clone()` | 隐式自动复制 |
| 开销 | 可能较高（深拷贝） | 极低（栈上复制） |
| 适用场景 | 堆分配数据、大型结构体 | 小型标量类型 |
| 实现 | `#[derive(Clone)]` | `#[derive(Copy)]`（需先实现 Clone） |

## 27.5 CPU 缓存性能优化

### 缓存行友好的数据结构

CPU 从内存加载数据时，会一次加载一个缓存行（通常 64 字节）。如果结构体字段布局紧凑，经常一起访问的数据可能在同一缓存行中，减少内存访问次数。

```rust,playable
// 热数据放在一起，冷数据放在后面
struct User {
    id: u32,        // 经常访问
    name: String,   // 经常访问
    last_login: u64, // 经常访问
    created_at: u64, // 较少访问
    updated_at: u64, // 较少访问
    bio: String,    // 极少访问
}
```

### 避免 false sharing

False sharing 是指多个线程修改同一缓存行中不同的变量，导致缓存行在 CPU 核心之间不断传递，严重影响性能。可以通过给独立的原子变量添加填充来避免：

```rust,playable
use std::sync::atomic::AtomicU32;

#[repr(align(64))]
struct PaddedCounter {
    value: AtomicU32,
    _padding: [u8; 60], // 填充到 64 字节缓存行
}
```

## 27.6 堆与栈

### 栈（Stack）

- 存储大小已知、生命周期确定的数据
- 分配和释放极快（只是移动栈指针）
- 大小有限（通常几 MB）

### 堆（Heap）

- 存储大小未知或在运行时确定的数据
- 分配和释放较慢（涉及内存分配器）
- 大小较大（受限于系统内存）

```rust,playable
fn main() {
    let x = 5;           // 栈上
    let s = String::from("hello"); // 栈上有指针、长度、容量；堆上有实际字符串数据
    let b = Box::new(5); // 栈上有指针；堆上有 5
}
```

### 性能影响

栈上操作比堆上操作快得多。在性能敏感代码中，尽量减少不必要的堆分配，例如：

- 使用 `Vec::with_capacity` 预分配
- 使用 `Cow<str>` 避免不必要的 `String` 分配
- 使用 `&str` 代替 `String` 作为函数参数

## 27.7 内存分配器

Rust 默认使用系统的内存分配器（glibc 的 malloc 等）。对于特定场景，可以替换为其他分配器，如 `jemalloc`、`mimalloc` 或 `snmalloc`。

```toml
# Cargo.toml
[global_allocator]
# 使用 jemalloc
# static ALLOC: jemallocator::Jemalloc = jemallocator::Jemalloc;

# 使用 mimalloc
# static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;
```

更换分配器可以改善多线程并发下的分配性能，减少内存碎片。

## 27.8 编译优化：LLVM、LTO、PGO

### 发布模式

使用 `cargo build --release` 启用优化，对应 `Cargo.toml` 中的 `[profile.release]` 配置：

```toml
[profile.release]
opt-level = 3          # 优化级别 0-3，3 最高
debug = false          # 是否包含调试信息
lto = true             # 链接时优化
codegen-units = 1      # 代码生成单元，1 可产生更优代码但编译慢
panic = 'abort'        # panic 时直接终止，减少二进制体积
```

### LTO（链接时优化）

LTO 在链接阶段跨模块进行优化，可以内联跨 crate 的函数，消除无用代码。代价是编译时间显著增加。

### PGO（基于配置文件的优化）

PGO 先运行程序收集运行时概要文件，然后在第二次编译时使用概要信息进行优化（如热点代码内联、分支预测）。可以进一步提升性能，但流程更复杂。

## 27.9 编译速度提升

Rust 编译速度较慢，以下方法可以加快：

1. **减少代码生成单元**：`codegen-units = 1` 提高运行时性能但减慢编译；开发时可设为更大值（如 16）
2. **增量编译**：默认启用，只重新编译修改的模块
3. **缩短依赖链**：避免不必要的依赖，使用 `optional = true` 将不常用依赖标为可选
4. **使用 `cargo-chef` 或 `sccache`**：缓存编译结果，加快清理构建
5. **并行编译**：`cargo build --jobs N` 指定并行任务数

## 27.10 练习题

### 练习 1：结构体内存布局优化

定义一个包含多种字段类型（u8, u32, u64, bool）的结构体，尝试不同的字段顺序，使用 `std::mem::size_of` 比较不同顺序下的结构体大小。找出最紧凑的布局。

### 练习 2：Clone 与 Copy 性能对比

使用 `criterion` 比较以下两种实现的性能：
1. 一个实现了 `Clone` 但没有实现 `Copy` 的结构体，每次传递都调用 `.clone()`
2. 一个实现了 `Copy` 的结构体，直接赋值

### 练习 3：字符串拼接性能

使用 `criterion` 比较以下三种字符串拼接方式的性能：
1. `format!("{} {}", a, b)`
2. `a.to_string() + " " + &b`
3. 使用 `String::push_str` 手动拼接

### 练习 4：move 语义 vs 克隆

编写一个函数，接受一个大的 `Vec<String>` 并返回处理后的结果。对比两种实现：
1. 函数参数取所有权（`vec: Vec<String>`）
2. 函数参数借用并克隆（`vec: &Vec<String>`，内部 clone）

使用 `criterion` 测量两者的性能差异。
