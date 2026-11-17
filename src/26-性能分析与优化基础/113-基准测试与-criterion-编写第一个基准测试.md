# 第 113 章：基准测试与 criterion：编写第一个基准测试

&gt; **本章目标**：掌握基准测试的概念，学习使用 `criterion` crate 编写基准测试，理解基准测试结果的含义，能编写可重复的性能测试代码。

基准测试（Benchmarking）是性能分析的重要组成部分，它通过在受控环境下重复执行代码并测量执行时间，来评估代码的性能。Rust 社区中最常用的基准测试库是 `criterion`。

## 113.1 什么是基准测试

基准测试是指在标准化环境下反复运行某段代码，测量其执行时间、内存使用等指标，以评估其性能。与单元测试不同，基准测试关注的是性能而非正确性。

## 113.2 安装 criterion

在 `Cargo.toml` 中添加 criterion 依赖：

```toml
[dev-dependencies]
criterion = "0.5"

[[bench]]
name = "my_benchmark"
harness = false
```

## 113.3 编写第一个基准测试

创建 `benches/benchmarks.rs` 文件：

```rust,playable
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn fibonacci(n: u32) -> u32 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("fibonacci 20", |b| b.iter(|| fibonacci(black_box(20))));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
```

运行基准测试：

```bash
cargo bench
```

### 关键概念

- `criterion_group!`：定义基准测试组
- `criterion_main!`：定义基准测试入口
- `bench_function`：定义单个基准测试
- `black_box`：防止编译器优化掉被测代码
- `b.iter()`：执行被测代码多次并测量时间

## 113.4 理解基准测试结果

运行 `cargo bench` 后，会在 `target/criterion/reports` 目录下生成 HTML 报告。报告包含：

- 平均执行时间
- 标准差
- 置信区间
- 直方图

## 113.5 比较不同实现

```rust,playable
fn fibonacci_recursive(n: u32) -> u32 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci_recursive(n - 1) + fibonacci_recursive(n - 2),
    }
}

fn fibonacci_iterative(n: u32) -> u32 {
    let mut a = 0;
    let mut b = 1;
    for _ in 0..n {
        let temp = a + b;
        a = b;
        b = temp;
    }
    a
}

fn fibonacci_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("fibonacci");
    group.bench_function("recursive 20", |b| b.iter(|| fibonacci_recursive(black_box(20))));
    group.bench_function("iterative 20", |b| b.iter(|| fibonacci_iterative(black_box(20))));
    group.finish();
}

criterion_group!(benches, fibonacci_benchmark);
criterion_main!(benches);
```

## 113.6 练习

### 练习 1：编写基准测试

编写一个计算阶乘的函数，并为其编写基准测试。

### 练习 2：比较不同实现

编写两个实现相同功能的函数，使用基准测试比较它们的性能。

### 练习 3：测量不同输入大小

编写一个基准测试，测量不同输入大小下函数的执行时间。

## 小结

- 基准测试是通过反复运行代码并测量性能的过程
- `criterion` 是 Rust 生态中最常用的基准测试库
- `criterion_group!` 和 `criterion_main!` 用于定义基准测试组和入口
- `black_box` 防止编译器优化掉被测代码
- 基准测试结果包括平均执行时间、标准差、置信区间等

## 参考

- [criterion crate 文档](https://docs.rs/criterion)
- [The Rust Performance Book - 基准测试](https://nnethercote.github.io/perf-book/benchmarking.html)
