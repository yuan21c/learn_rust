# 第 095 章：编译优化、LTO 与 PGO

## 学习目标

- 理解 Rust 编译优化级别与 Cargo profile。
- 说明 LTO 的作用及编译成本。
- 理解 PGO 的插桩、工作负载采集、profile 合并和再编译流程。
- 区分 Cargo profile 字段与 rustc/LLVM 工具链参数。

## 1. Rust 编译流程概览

简化来看，Rust 编译器将源代码解析并进行类型检查，生成 MIR，再降低为 LLVM IR，最后由 LLVM 优化并生成目标机器码。链接阶段还可能进行跨 crate 优化。

优化不是越高越好：更激进的优化可能增加编译时间、内存占用或二进制大小。性能结论必须基于代表性工作负载测量。

## 2. Cargo 优化级别

Cargo profile 在 Cargo.toml 的 [profile] 中配置：

```toml
[profile.release]
opt-level = 3
```

常见 opt-level：
- 0：不进行常规优化，适合开发调试。
- 1：较低优化级别。
- 2：较高优化级别。
- 3：更激进优化，可能增加编译成本。
- "s"：偏向减小代码体积。
- "z"：更激进地优化代码体积。

具体效果取决于程序、目标平台和编译器版本，不应承诺 opt-level 越高运行一定越快。

## 3. LTO

链接时优化允许编译器在链接阶段利用跨 crate 的信息进行优化。Cargo 支持：

```toml
[profile.release]
lto = "thin"
```

常见设置包括 false、true、"thin"。thin LTO 通常在优化收益与构建成本之间折中；fat LTO 可进行更全面的跨模块优化，但可能增加编译时间和内存消耗。LTO 通常用于发布构建，不适合默认加入开发 profile。

## 4. PGO 的工作原理

Profile-Guided Optimization（PGO）使用程序运行时采集的 profile 数据指导后续优化。流程分为：

1. 插桩构建：编译器在程序中加入 profile 采集代码。
2. 代表性运行：使用真实或接近真实的工作负载执行插桩程序，生成原始 profile 数据。
3. 合并数据：使用 LLVM 的 llvm-profdata 将原始数据合并为 profile 文件。
4. 使用 profile 重新构建：编译器读取 profile 数据，优化分支预测、代码布局等决策。

**PGO 不是 Cargo profile 的标准字段。** 不能在 [profile.release] 中写 `pgo = true`。PGO 通过 rustc/LLVM 参数或专门工具驱动。

## 5. 使用 rustc 的 profile 参数

下面展示通用工作流。路径和环境变量语法需按操作系统调整；执行前应确认当前 Rust 工具链包含匹配版本的 LLVM 工具。

Unix shell 示例：

```bash
mkdir -p /tmp/rust-pgo-data

# 1. 插桩构建
RUSTFLAGS="-Cprofile-generate=/tmp/rust-pgo-data" cargo build --release

# 2. 使用代表性输入运行插桩程序
./target/release/my_program

# 3. 合并插桩运行产生的 .profraw 文件
llvm-profdata merge -o /tmp/rust-pgo-data/merged.profdata /tmp/rust-pgo-data/*.profraw

# 4. 使用 profile 数据重新构建
RUSTFLAGS="-Cprofile-use=/tmp/rust-pgo-data/merged.profdata" cargo build --release
```

插桩程序必须覆盖真实重要路径；若采集工作负载与生产流量差异很大，PGO 可能优化错误的热点。上例中的通配符由 Unix shell 展开；PowerShell 等环境需要使用对应的文件枚举方式。执行前还要确保 llvm-profdata 与编译器使用兼容的 LLVM profile 格式。某些工具链需要安装 llvm-tools-preview 组件，或使用匹配版本的 LLVM 工具。不同目标平台、工具链版本和构建布局可能需要调整参数。也可以使用 cargo-pgo 等工具封装工作流，但它们属于额外工具，不是 Cargo 内置 profile 字段。

## 6. 其他发布选项

```toml
[profile.release]
codegen-units = 1
panic = "abort"
```

减少 codegen-units 可能让优化器获得更大范围的代码，但通常会降低编译并行度、增加构建时间。panic = "abort" 改变 panic 时的终止策略，可能减少二进制体积，但不适用于需要栈展开清理的场景。应根据应用需求选择。

## 7. 练习

1. 对同一工作负载比较 opt-level 2 与 3 的构建时间和运行时间。
2. 启用 thin LTO，测量构建时间、二进制大小和性能。
3. 按 PGO 四步流程采集 profile，确保运行输入具有代表性。
4. 比较未采集 profile 与 PGO 构建的性能，并记录测试环境与数据。

## 小结

Cargo profile 控制常规构建优化；LTO 提供跨 crate 优化；PGO 使用真实运行 profile 指导优化。PGO 不是 Cargo profile 的 pgo=true 字段，而是通过 rustc/LLVM 参数或工具完成插桩、采集、合并和再构建。
