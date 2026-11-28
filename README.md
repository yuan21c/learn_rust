# Rust 从零开始教程

这是一个面向有其他编程语言经验的零基础 Rust 学习者的中文教程项目，以 Rust 官方文档为主，代码经过实际测试。

---

## 项目结构

| 目录 | 说明 |
| ------ | ------ |
| `src/` | 教程正文（Markdown 章节，可用 mdBook 构建） |
| `src/SUMMARY.md` | 教程目录导航 |
| `examples/` | 可运行示例代码（Cargo 项目） |
| `projects/` | 阶段性和毕业工程项目（Cargo 项目） |
| `tests/` | 集成测试 |
| `docs/` | 配套文档（审查报告、修订计划、安全契约模板等） |
| `book.toml` | mdBook 构建配置 |
| `Cargo.toml` | Cargo Workspace 配置 |
| `rust-toolchain.toml` | Rust 工具链版本锁定（1.75.0） |

---

## 快速开始

### 构建教程图书

```bash
# 安装 mdBook（如未安装）
cargo install mdbook

# 安装 mdbook-playbook 预处理器（用于浏览器内可运行代码示例）
cargo install mdbook-playbook

# 构建图书
mdbook build

# 预览图书（本地服务器）
mdbook serve
```

构建产出在 `book/` 目录，预览地址通常为 `http://localhost:3000`。

### 运行示例代码

```bash
# 进入示例目录
cd examples/unsafe_queue

# 构建并运行
cargo run

# 运行测试
cargo test
```

### 运行工程项目

```bash
cd projects/cli-args-parser
cargo run
```

### 运行集成测试

```bash
cargo test
```

---

## 教程阶段

| 阶段 | 内容 |
| ------ | ------ |
| 阶段 0：入门基础 | 安装、变量/类型/函数/控制流、所有权、借用、Slice |
| 阶段 1：核心建模 | 结构体、枚举/模式匹配、模块/Crate/工作区、集合、错误处理 |
| 阶段 2：核心抽象 | 泛型、Trait、生命周期 |
| 阶段 3：内存与并发 | 智能指针、Pin/Unpin、自引用、线程/通道/锁、Send/Sync |
| 阶段 4：高级系统编程 | Unsafe Rust、Future/Waker/执行器、async/await、宏编程、FFI、性能工程 |
| 阶段 5：毕业工程实战 | 链表实现、生产级 Web Server |

---

## 相关链接

- [The Rust Programming Language (中文版)](https://doc.rust-lang.org/book/zh/)
- [Rust By Example](https://doc.rust-lang.org/rust-by-example/)
- [Rust 标准库文档](https://doc.rust-lang.org/std/)
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/)
- [Tokio 官方文档](https://docs.rs/tokio)
- [mdBook 官方文档](https://rust-lang.github.io/mdBook/)
