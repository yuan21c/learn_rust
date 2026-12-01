# 第 001 章：安装-rust与工具链

> **本章目标**：在你的机器上安装 Rust 工具链，验证 `rustc` 和 `cargo` 可用，了解 `rustup` 管理多个工具链版本的基本方式，并能阅读本地标准库文档。

Rust 的编译器和包管理器是随 `rustup` 一起安装的。`rustup` 是 Rust 的官方工具链管理器，类似于其他语言中的版本管理工具（如 Node.js 的 nvm、Python 的 pyenv），它可以同时安装和切换多个 Rust 版本（稳定版、Beta、夜间），并方便地升级或卸载。

## 1.1 为什么使用 rustup

Rust 语言本身在快速演进，新特性会先在夜间 版本中推出，经过一段时间的测试后进入稳定版。直接下载单一的 `rustc` 二进制文件会导致你难以及时跟进更新，也无法在不同项目之间切换工具链。`rustup` 解决了这个问题：

- 可一次安装多个工具链（如 `stable`、`beta`、`nightly`），并随时切换
- 可为不同的项目指定不同的默认工具链
- 可一键更新所有已安装的工具链
- 自带标准库文档（`rustup doc`）和组件管理（`rustup component add`）

## 1.2 在 Linux 或 macOS 上安装

打开终端，运行以下命令：

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

该命令会下载并运行 `rustup` 安装脚本。安装过程中可能会提示你输入密码，完成后你会看到类似下面的输出：

```
Rust is installed now. Great!
```

安装完成后，按照提示将 Rust 的二进制目录（通常是 `~/.cargo/bin`）添加到 `PATH` 环境变量中，然后重新打开终端。

```bash
source $HOME/.cargo/env
```

验证安装是否成功：

```bash
rustc --version
cargo --version
```

如果输出类似如下内容，说明安装成功：

```
rustc 1.85.0
cargo 1.85.0
```

> 版本号会随 `rustup` 更新而变化，以上仅为示例。

### 链接器（Linker）

Rust 需要一个链接器将编译输出合并为一个可执行文件。大多数系统已经预装了链接器，但如果你在编译时遇到链接器错误，需要安装一个 C 编译器（通常会附带链接器）：

- **Ubuntu/Debian**：`sudo apt install build-essential`
- **macOS**：`xcode-select --install`
- **Windows**：安装 Visual Studio（带 C++ 生成工具）

C 编译器也有用，因为一些常用的 Rust 依赖包依赖 C 代码，需要 C 编译器来构建。

## 1.3 在 Windows 上安装

在 Windows 上，下载并运行 [rustup-init.exe](https://www.rust-lang.org/tools/install)，按照向导完成安装。安装过程中你会被提示安装 Visual Studio，它提供了链接器和所需的原生库，建议保留默认选项。

安装完成后，在命令提示符或 PowerShell 中验证：

```powershell
rustc --version
cargo --version
```

## 1.4 更新与卸载

使用 `rustup` 可以随时更新到最新稳定版：

```bash
rustup update
```

如需卸载 Rust 和 `rustup`：

```bash
rustup self uninstall
```

## 1.5 阅读本地文档

Rust 安装后自带一份标准库文档的本地副本，可离线阅读。在终端中运行：

```bash
rustup doc
```

这会在浏览器中打开本地文档页面。当你不确定某个标准库类型或函数的用法时，可以通过这个页面查阅 API 文档。

## 1.6 练习

### 练习 1：安装验证

在终端中运行 `rustc --version` 和 `cargo --version`，确认 Rust 工具链已正确安装。如果看到了版本号，说明安装成功。

### 练习 2：切换工具链

尝试安装夜间 工具链并切换过去，再切回稳定版：

```bash
rustup toolchain install nightly
rustup default nightly
rustc --version
rustup default stable
rustc --version
```

观察两次输出版本号的差异。

### 练习 3：打开本地文档

运行 `rustup doc`，在打开的页面中找到 `std::vec::Vec` 类型的文档，阅读它的 `push` 方法说明。

## 小结

- `rustup` 是 Rust 的官方工具链管理器，可管理多个 Rust 版本
- Linux/macOS 使用 `curl ... | sh` 安装，Windows 使用 `rustup-init.exe`
- 安装后需将 `~/.cargo/bin` 加入 `PATH` 并重新打开终端
- `rustc --version` 和 `cargo --version` 用于验证安装
- `rustup update` 可升级工具链，`rustup self uninstall` 可卸载
- `rustup doc` 可离线阅读标准库文档

## 参考

- [Rust 官方安装指南](https://www.rust-lang.org/tools/install)
- [The Rust Programming Language - 安装](https://doc.rust-lang.org/book/ch01-01-installation.html)
- [其他 Rust 安装方式](https://forge.rust-lang.org/infra/other-installation-methods.html)


## 参见附录

- 参见附录 E E-版本
- 参见附录 D D-实用开发工具
