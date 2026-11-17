# 第 114 章：性能分析工具：perf 与火焰图

&gt; **本章目标**：掌握 perf 工具的基本使用，理解火焰图的概念与读法，能使用 perf 采集性能数据并生成火焰图，定位程序中的性能热点。

性能分析工具是性能优化的重要助手。本章介绍 Linux 上常用的性能分析工具 perf 与火焰图，以及如何使用它们分析 Rust 程序的性能。

## 114.1 perf 工具简介

perf 是 Linux 内核自带的性能分析工具，可以收集 CPU 性能计数器、追踪内核和用户空间事件等。

### 安装 perf

```bash
# Ubuntu/Debian
sudo apt install linux-tools-common linux-tools-generic

# Arch Linux
sudo pacman -S linux-tools
```

## 114.2 常用 perf 命令

### 查看系统整体性能

```bash
perf stat ./my_program
```

perf stat 会显示程序运行期间的各种硬件计数器，如 CPU 周期、指令数、缓存命中率等。

### 采样分析

```bash
perf record ./my_program
perf report
```

perf record 会记录程序运行时的调用栈采样，perf report 可以以交互式界面查看结果。

### 查看热点函数

```bash
perf report --stdio
```

## 114.3 火焰图

火焰图（Flame Graph）是由 Brendan Gregg 开发的性能分析可视化工具，它将 perf 采集的调用栈数据转化为易于理解的图形。

### 安装 FlameGraph

```bash
git clone https://github.com/brendangregg/FlameGraph.git
```

### 生成火焰图

```bash
# 1. 采集数据
perf record -F 99 -a -g -- ./my_program

# 2. 生成折叠堆栈
perf script > out.perf

# 3. 生成火焰图
./FlameGraph/stackcollapse-perf.pl out.perf | ./FlameGraph/flamegraph.pl > flamegraph.svg
```

### 解读火焰图

火焰图的每一层代表一个函数调用：
- 宽度：该函数在CPU上的占比
- 宽度越宽，该函数占用CPU时间越多
- 上下层级：调用关系，下层调用上层
- 颜色：通常没有特定含义，仅用于区分不同函数

## 114.4 示例：分析 Rust 程序

```rust
fn fibonacci(n: u32) -> u32 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

fn main() {
    fibonacci(40);
}
```

使用 perf 分析：

```bash
rustc --release fib.rs
perf record -F 99 -a -g -- ./fib
perf script > out.perf
./FlameGraph/stackcollapse-perf.pl out.perf | ./FlameGraph/flamegraph.pl > flamegraph.svg
```

查看 flamegraph.svg，应该能看到 fibonacci 函数占据了绝大部分CPU时间。

## 114.5 练习

### 练习 1：使用 perf stat

编写一个程序，使用 perf stat 测量其CPU周期、指令数等指标。

### 练习 2：生成火焰图

编写一个计算密集型程序，使用 perf record 采集数据，生成火焰图，找出热点函数。

### 练习 3：比较优化前后

编写两个版本的程序（未优化和优化后），分别生成火焰图，对比性能差异。

## 小结

- perf 是 Linux 上强大的性能分析工具
- perf stat 用于查看整体性能指标
- perf record + perf script 用于采集详细采样数据
- 火焰图可视化调用栈，方便定位性能热点
- 宽度代表CPU占用比例，越宽越占用时间多

## 参考

- [perf 官方文档](https://perf.wiki.kernel.org/index.php/Main_Page)
- [FlameGraph 项目](https://github.com/brendangregg/FlameGraph)
- [Brendan Gregg 火焰图介绍](http://www.brendangregg.com/flamegraphs.html)
