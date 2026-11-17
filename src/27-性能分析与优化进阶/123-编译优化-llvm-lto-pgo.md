# 第 123 章：编译优化：LLVM、LTO、PGO

&gt; **本章目标**：理解 Rust 编译过程，掌握 LLVM 优化级别，掌握 LTO（链接时优化）和 PGO（性能导向优化）的使用，能为发布版本配置优化选项以提升运行性能。

Rust 使用 LLVM 作为后端编译器，编译过程涉及多个阶段。理解编译优化选项可以帮助生成更高效的二进制文件。

## 123.1 Rust 编译流程

Rust 源码 → MIR（中间表示）→ LLVM IR → 机器码 → 可执行文件

每个阶段都有优化机会，其中 LLVM 阶段是最关键的。

## 123.2 优化级别

Rust 通过 `Cargo.toml` 的 `[profile]` 部分配置优化级别：

```toml
[profile.release]
opt-level = 3  # 最高优化级别
```

### 优化级别说明

| 级别 | 说明 | 适用场景 |
|------|------|---------|
| 0 | 无优化 | 调试构建 |
| 1 | 基础优化 | 平衡编译速度和性能 |
| 2 | 标准优化 | 默认发布级别 |
| 3 | 最高优化 | 最大性能，编译时间最长 |
| s | 优化代码大小 | 嵌入式设备 |
| z | 极致优化代码大小 | 极度受限环境 |

## 123.3 LTO（链接时优化）

LTO 允许编译器在链接阶段跨模块进行优化，可以进一步提升性能：

```toml
[profile.release]
lto = true  # 启用 LTO
# 或
lto = "fat"  # 完整 LTO，效果更好但编译更慢
# 或
lto = "thin"  # ThinLTO，平衡编译速度和优化效果
```

### LTO 的优点

- 可以跨模块内联函数
- 可以消除未使用的函数
- 可以进行更精确的死代码消除

### LTO 的缺点

- 编译时间显著增加
- 内存占用增加

## 123.4 PGO（性能导向优化）

PGO 是基于实际运行数据的优化，分为三个步骤：

1. **插桩编译**：生成带插桩的二进制文件
2. **运行采集**：运行程序收集执行数据
3. **优化编译**：基于采集数据重新编译

```toml
[profile.release]
pgo = true  # 启用 PGO
```

### PGO 工作流

```bash
# 1. 插桩编译
cargo build --release --profile=pgo-instrument

# 2. 运行采集数据
./target/release/pgo-instrument/my_program

# 3. 优化编译
cargo build --release --profile=pgo
```

## 123.4 其他优化选项

```toml
[profile.release]
codegen-units = 1  # 减少代码生成单元，提高优化效果但减慢编译
panic = 'abort'    # 减少二进制体积，禁用栈展开
```

## 123.5 练习

### 练习 1：启用 LTO

编写一个计算密集型程序，分别使用不同优化级别编译，比较执行时间。

### 练习 2：PGO 实践

编写一个程序，使用 PGO 流程优化，比较优化前后的性能差异。

### 练习 3：二进制体积优化

编写一个程序，尝试不同配置（panic = 'abort', codegen-units = 1 等），比较二进制体积。

## 小结

- 优化级别越高，代码执行越快，但编译时间越长
- LTO 可以跨模块优化，提升性能但增加编译时间
- PGO 基于实际运行数据优化，通常效果最好
- 代码生成单元数量影响编译并行度和优化效果

## 参考

- [Cargo Book - profile](https://doc.rust-lang.org/cargo/reference/profiles.html)
- [Rust 性能书 - 编译优化](https://nnethercote.github.io/perf-book/compile-time.html)
