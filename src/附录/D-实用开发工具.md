# 第 D 章：实用开发工具

本附录列出了 Rust 开发中常用的工具。

## 152.1 常用工具

| 工具 | 说明 | 安装命令 |
|------|------|----------|
| `cargo` | Rust 包管理器和构建系统 | 随 rustup 安装 |
| `rustc` | Rust 编译器 | 随 rustup 安装 |
| `rustup` | Rust 工具链管理器 | 官方安装脚本 |
| `rustfmt` | 代码格式化工具 | `rustup component add rustfmt` |
| `clippy` | 代码检查工具 | `rustup component add clippy` |
| `cargo-edit` | Cargo 依赖管理工具 | `cargo install cargo-edit` |
| `cargo-watch` | 文件变化时自动运行 | `cargo install cargo-watch` |
| `cargo-audit` | 依赖漏洞检查 | `cargo install cargo-audit` |
| `cargo-outdated` | 过期依赖检查 | `cargo install cargo-outdated` |

### 常用第三方库

| 库 | 说明 | 用途 |
|------|------|------|
| `serde` | 序列化/反序列化框架 | 将 Rust 数据结构与 JSON、TOML、YAML 等格式互相转换 |
| `tokio` | 异步运行时 | 构建异步网络应用 |
| `anyhow` | 错误处理 | 应用程序级错误包装 |
| `thiserror` | 错误处理 | 库级自定义错误类型 |

## 152.2 常用命令

```bash
# 创建新项目
cargo new my_project

# 构建项目
cargo build

# 发布构建
cargo build --release

# 运行项目
cargo run

# 测试
cargo test

# 代码格式化
cargo fmt

# 代码检查
cargo clippy

# 生成文档
cargo doc

# 发布 crate
cargo publish
```

## 152.3 练习

### 练习 1：安装工具

安装 rustfmt 和 clippy，对自己的项目运行 cargo fmt 和 cargo clippy。

### 练习 2：CI/CD 基础

创建一个 GitHub Actions 工作流文件 `.github/workflows/ci.yml`，在每次 push 时运行 `cargo build`、`cargo test` 和 `cargo clippy`。

## 152.4 CI/CD 基础

持续集成（CI）和持续交付（CD）是现代软件工程的标准实践。对于 Rust 项目，CI 通常包括：

1. **构建检查**：运行 `cargo build` 确保代码可编译
2. **测试运行**：运行 `cargo test` 确保测试通过
3. **代码检查**：运行 `cargo clippy` 确保代码符合规范
4. **格式检查**：运行 `cargo fmt --check` 确保格式一致

GitHub Actions 是最常用的 CI 平台。一个基本的 Rust CI 工作流示例：

```yaml
# .github/workflows/ci.yml
name: CI

on:
  push:
    branches: [ main ]
  pull_request:
    branches: [ main ]

jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      - name: Build
        run: cargo build
      - name: Run tests
        run: cargo test
      - name: Run clippy
        run: cargo clippy -- -D warnings
      - name: Check formatting
        run: cargo fmt --check
```

更多 CI/CD 内容请参考 [GitHub Actions 文档](https://docs.github.com/actions)。

## 152.5 代码格式化与检查工具详解

### rustfmt：代码格式化

`rustfmt` 是 Rust 官方的代码格式化工具，确保代码风格一致。

**安装**：
```bash
rustup component add rustfmt
```

**常用命令**：
```bash
# 格式化当前项目
cargo fmt

# 检查格式是否正确（不修改文件，常用于 CI）
cargo fmt --check

# 格式化特定文件
rustfmt src/main.rs
```

**配置**：
创建 `rustfmt.toml` 文件在项目根目录，可自定义格式化规则：
```toml
max_width = 100
imports_granularity = "Crate"
```

### clippy：代码检查工具

`clippy` 是 Rust 官方的代码检查工具，比编译器警告更全面，能发现常见错误、性能问题和风格问题。

**安装**：
```bash
rustup component add clippy
```

**常用命令**：
```bash
# 运行 clippy 检查
cargo clippy

# 将 clippy 警告视为错误（常用于 CI）
cargo clippy -- -D warnings

# 检查所有目标平台
cargo clippy --all-targets
```

**常用 lint 示例**：
- `clippy::needless_borrow`：不必要的引用
- `clippy::redundant_clone`：不必要的 clone
- `clippy::unnecessary_wraps`：不必要的包装

**配置**：
在代码中允许或拒绝特定 lint：
```rust
#[allow(clippy::needless_borrow)]
fn example(x: &i32) {
    let y = &*x; // 允许不必要的借用
}
```

更多配置请参考 [clippy 文档](https://rust-lang.github.io/rust-clippy/)。

## 参考

- [Cargo Book](https://doc.rust-lang.org/cargo/)
- [rustfmt 文档](https://github.com/rust-lang/rustfmt)
- [clippy 文档](https://rust-lang.github.io/rust-clippy/)


---

## 参见正文章节

- 参见第 001-安装-rust与工具链章
- 参见第 030-cargo进阶与发布章
