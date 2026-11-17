# 第二十六章：性能分析与优化基础

性能优化是系统编程中的重要环节。Rust 虽然在运行时性能上与 C/C++ 相当，但编写高性能代码仍然需要了解性能分析工具、基准测试方法和常见性能陷阱。

本章主要讲解：性能分析简介、基准测试 `criterion`、性能分析工具 `perf`/火焰图、常见性能陷阱。

## 26.1 性能分析简介：为何需要性能分析

性能优化的第一原则是：**先测量，再优化**。不要基于直觉进行“提前优化”，因为很多时候性能瓶颈不在你预期的地方。

性能分析的一般流程：

1. **建立基准**：使用 `criterion` 等工具测量当前代码的性能
2. **定位瓶颈**：使用 `perf`、火焰图等工具找出耗时最多的函数
3. **优化**：针对瓶颈进行代码或算法优化
4. **验证**：再次运行基准测试，确认优化有效且未引入回归

## 26.2 基准测试与 criterion：编写第一个基准测试

`criterion` 是 Rust 生态中最流行的基准测试框架，它提供统计学上的可靠测量结果，包括置信区间、异常值检测等。

### 安装 criterion

在 `Cargo.toml` 中添加：

```toml
[[bench]]
name = "my_bench"
harness = false

[dev-dependencies]
criterion = "0.5"
```

### 编写基准测试

创建 `benches/my_bench.rs`：

```rust,playable
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn fibonacci(n: u64) -> u64 {
    match n {
        0 => 1,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("fib 20", |b| b.iter(|| fibonacci(black_box(20))));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
```

### 关键点

- `black_box`：告诉编译器不要优化掉这段代码，确保基准测试真正执行
- `c.bench_function(name, |b| b.iter(...))`：定义一个基准测试，`b.iter()` 会多次运行闭包并统计时间
- `criterion_group!` 和 `criterion_main!`：宏用于注册基准测试入口

### 运行基准测试

```bash
cargo bench
```

输出示例：

```
fib 20          time:   [12.345 us 12.356 us 12.367 us]
                change: [-0.5% -0.2% +0.1%] (p = 0.08 < 0.05)
                No change in performance detected.
```

### 比较不同实现

```rust,playable
fn fibonacci_recursive(n: u64) -> u64 {
    match n {
        0 => 1,
        1 => 1,
        _ => fibonacci_recursive(n - 1) + fibonacci_recursive(n - 2),
    }
}

fn fibonacci_iterative(n: u64) -> u64 {
    let mut a = 1;
    let mut b = 1;
    for _ in 0..n {
        let c = a + b;
        a = b;
        b = c;
    }
    a
}

fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("fib recursive 20", |b| b.iter(|| fibonacci_recursive(black_box(20))));
    c.bench_function("fib iterative 20", |b| b.iter(|| fibonacci_iterative(black_box(20))));
}
```

通过对比两个基准测试的结果，可以直观地看到迭代版本远快于递归版本。

## 26.3 性能分析工具：perf 与火焰图

当基准测试发现性能问题后，需要更详细地定位瓶颈所在的函数和代码行。`perf` 是 Linux 上强大的性能分析工具。

### 使用 perf 采样

```bash
# 编译带调试信息的版本
RUSTFLAGS="-g" cargo build --release

# 运行 perf 采样
perf record -g ./target/release/your_binary

# 查看报告
perf report
```

### 火焰图

火焰图是一种可视化性能分析结果的工具，每一列代表一个函数，列宽代表该函数占用的 CPU 时间比例。

生成火焰图的步骤：

```bash
# 采样
perf record -F 99 -a -g -- ./target/release/your_binary

# 生成折叠堆栈
perf script > out.perf

# 使用 FlameGraph 工具生成 SVG
./stackcollapse-perf.pl out.perf > out.folded
./flamegraph.pl out.folded > flamegraph.svg
```

火焰图可以直观地显示哪些函数是热点，哪些函数的调用路径最耗时。

## 26.4 常见性能陷阱

### 1. 不必要的克隆（Clone）

Rust 的所有权系统有时会导致不必要的数据克隆，特别是在处理字符串和集合时：

```rust,playable
// 不太优雅：每次循环都克隆字符串
let strings: Vec<String> = vec!["hello".to_string(), "world".to_string()];
let mut result = String::new();
for s in &strings {
    result.push_str(&s.clone()); // 不必要的 clone
    result.push_str(" ");
}
```

更好的做法：

```rust,playable
let strings: Vec<String> = vec!["hello".to_string(), "world".to_string()];
let result = strings.join(" "); // 直接使用 join，避免 clone
```

### 2. 频繁的堆分配

在循环中反复创建 `Vec`、`String` 等会导致频繁的堆分配。可以预先分配足够的容量：

```rust,playable
// 不太优雅：多次重新分配
let mut v = Vec::new();
for i in 0..1000 {
    v.push(i);
}

// 更好：预先分配容量
let mut v = Vec::with_capacity(1000);
for i in 0..1000 {
    v.push(i);
}
```

### 3. 锁竞争

在多线程程序中，频繁的锁竞争会严重影响性能。可以使用无锁数据结构（如 `atomic` 类型）或减少锁的持有时间：

```rust,playable
use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);

// 使用原子操作代替 Mutex（适用于简单计数器）
COUNTER.fetch_add(1, Ordering::Relaxed);
```

### 4. 装箱（Boxing）过多

过多使用 `Box<T>` 会导致堆分配和间接访问。在性能敏感场景中，尽量使用栈分配或内联。

### 5. 字符串拼接

使用 `+` 运算符拼接字符串会导致多次分配。使用 `format!` 或 `String::push_str` 更高效：

```rust,playable
// 不太优雅
let s = "Hello".to_string() + " " + &"world".to_string();

// 更好
let s = format!("{} {}", "Hello", "world");
```

## 26.7 练习题

### 练习 1：编写第一个基准测试

使用 `criterion` 编写一个基准测试，比较以下两种求和实现的性能：

1. 使用 `for` 循环手动求和
2. 使用迭代器 `sum()` 求和

**提示**：使用 `black_box` 防止编译器优化掉求和结果。

### 练习 2：克隆消除优化

给定一段代码，其中在循环中反复克隆 `String`，优化它以消除不必要的克隆。使用 `criterion` 量化优化前后的性能差异。

### 练习 3：perf 火焰图分析

编写一个有意识地制造性能瓶颈的程序（例如嵌套循环进行大量计算），使用 `perf record` 和火焰图工具分析性能热点，找出最耗时的函数。

### 练习 4：容量预分配

编写两个程序，分别使用 `Vec::new()` 和 `Vec::with_capacity(n)` 来构建包含 n 个元素的 vector。使用 `criterion` 比较两者的性能差异，特别是当 n 很大时。
