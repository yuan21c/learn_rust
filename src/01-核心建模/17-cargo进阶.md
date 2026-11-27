# 第 39 章：发布 Crate 到 Crates.io

> **本章目标**：理解 Crates.io 的作用，掌握准备发布 crate 的步骤（Cargo.toml 元数据、README、许可证），掌握 `cargo login`、`cargo publish`、`cargo yank` 的使用，了解语义化版本与发布后的版本管理。

Crates.io 是 Rust 社区的包注册中心，开发者可以将自己的 crate 发布到上面，供其他 Rust 程序员使用。本章介绍如何将自己的 crate 发布到 Crates.io。

## 39.1 Crates.io 简介

Crates.io 是 Rust 的官方包注册中心，类似于 Python 的 PyPI、Node.js 的 npm 或 Ruby 的 RubyGems。当你在 `Cargo.toml` 中添加依赖时，Cargo 会默认从 Crates.io 下载对应的 crate。

## 39.2 准备发布 crate

在发布 crate 之前，需要确保 `Cargo.toml` 中的元数据完整，并且包含必要的文件。

### Cargo.toml 元数据

```toml
[package]
name = "my_crate"
version = "0.1.0"
edition = "2021"
authors = ["你的名字 <你的邮箱>"]
description = "一个简短的描述"
license = "MIT OR Apache-2.0"
repository = "https://github.com/你的用户名/my_crate"
documentation = "https://docs.rs/my_crate"

[dependencies]
```

关键字段说明：
- `name`：crate 名称，必须在 Crates.io 上唯一
- `version`：遵循语义化版本（SemVer），格式为 `主版本.次版本.修订版本`
- `edition`：Rust Edition，推荐使用 2021
- `authors`：作者列表（可选，Crates.io 现在从 Git 获取作者信息）
- `description`：简短描述，显示在 Crates.io 页面
- `license`：许可证，常用 `MIT`、`Apache-2.0` 或 `MIT OR Apache-2.0`
- `repository`：源码仓库地址
- `documentation`：文档地址

### 必要文件

发布前确保包含以下文件：
- `Cargo.toml`：清单文件
- `README.md`：项目说明，显示在 Crates.io 页面
- `LICENSE`：许可证文件
- `src/`：源代码目录

## 39.3 登录 Crates.io

发布前需要登录 Crates.io 账号：

```bash
cargo login
```

运行后会提示输入从 [Crates.io](https://crates.io/) 获取的 API token。你可以在 Crates.io 的账号设置页面生成 token。

## 39.4 发布 crate

在包的根目录下运行：

```bash
cargo publish
```

`cargo publish` 会执行以下步骤：
1. 检查 `Cargo.toml` 元数据是否完整
2. 对代码进行 `cargo check` 验证
3. 打包 crate 为 `.crate` 文件
4. 上传到 Crates.io

首次发布前，确保已经运行 `cargo login` 进行了身份验证。

### 发布前的检查清单

- [ ] `Cargo.toml` 中的 `name`、`version`、`description`、`license` 已填写
- [ ] 代码已通过 `cargo test` 验证
- [ ] `README.md` 已编写
- [ ] `LICENSE` 文件已添加
- [ ] 已运行 `cargo login`

## 39.5 语义化版本

Crates.io 遵循语义化版本（SemVer）：`主版本.次版本.修订版本`（`MAJOR.MINOR.PATCH`）。

| 版本部分 | 变更类型 | 示例 |
|---------|---------|------|
| 主版本（MAJOR） | 不兼容的 API 变更 | `1.0.0` → `2.0.0` |
| 次版本（MINOR） | 向下兼容的新功能 | `1.0.0` → `1.1.0` |
| 修订版本（PATCH） | 向下兼容的 Bug 修复 | `1.0.0` → `1.0.1` |

依赖时可以在 `Cargo.toml` 中指定版本要求：
- `"1.0"`：兼容 `1.0.x` 的最新版本（`^1.0.0`）
- `"=1.0.0"`：精确版本
- `">=1.0.0, <2.0.0"`：版本范围

## 39.6 撤回发布（yank）

如果发布了有问题的版本，可以使用 `cargo yank` 撤回：

```bash
cargo yank --vers 1.0.1   # 撤回特定版本
cargo unyank --vers 1.0.1  # 恢复已撤回的版本
```

撤回后，该版本不会从 Crates.io 删除，但新项目不能将其作为依赖。已依赖该版本的现有项目不受影响。

> 撤回不等于删除，它只是标记该版本不应被新项目使用。如果是敏感信息泄露等严重问题，应联系 Crates.io 管理员进行完整删除。

## 39.7 发布后的版本管理

发布新版本时，只需修改 `Cargo.toml` 中的 `version` 字段，再运行 `cargo publish` 即可。旧版本会保留在 Crates.io 上，既有项目可以继续使用旧版本，新项目可以选择升级到新版本。

## 39.8 练习

### 练习 1：准备发布

创建一个新的库包，在 `Cargo.toml` 中填写完整的元数据（名称、版本、描述、许可证、仓库地址），编写 `README.md` 和 `LICENSE` 文件。

### 练习 2：模拟发布流程

运行 `cargo publish --dry-run`，检查发布前的验证是否通过，查看会打包哪些文件。

### 练习 3：版本号选择

假设你的 crate 当前版本是 `0.1.0`，下面几种变更分别应该发布什么版本？
1. 修复一个拼写错误
2. 添加一个新的公共函数，不修改现有 API
3. 删除一个公共函数，修改现有 API

## 小结

- Crates.io 是 Rust 的官方包注册中心
- 发布前需完善 `Cargo.toml` 元数据、添加 `README.md` 和 `LICENSE`
- 使用 `cargo login` 验证身份，`cargo publish` 发布 crate
- 遵循语义化版本（SemVer）管理版本号
- `cargo yank` 可撤回有问题的版本，但不等于删除

### 依赖安全审计（cargo audit）

`cargo audit` 是 Rust 社区提供的依赖安全漏洞检查工具，扫描项目依赖树中的已知安全漏洞。

**安装**：
```bash
cargo install cargo-audit
```

**使用**：
```bash
# 运行依赖审计
cargo audit
```

在 CI/CD 流程中集成 `cargo audit` 可以在依赖出现安全漏洞时及时发现并修复，是现代 Rust 项目依赖管理的重要组成部分。

更多信息请参考 [cargo-audit 文档](https://rustsec.org/book/cargo-audit.html)。

## 参考

- [The Rust Programming Language - 发布 Crate 到 Crates.io](https://doc.rust-lang.org/book/ch14-02-publishing-to-crates-io.html)
- [Cargo Book - 发布](https://doc.rust-lang.org/cargo/reference/publishing.html)
- [Crates.io](https://crates.io)
