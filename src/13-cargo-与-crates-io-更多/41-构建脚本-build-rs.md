# 第 41 章 章：构建脚本 build.rs

&gt; **本章目标**：理解构建脚本（build.rs）的概念与作用，掌握 `build.rs` 的编写方式、`Cargo.toml` 中的 `build` 字段配置，掌握在构建脚本中生成代码、调用外部工具、设置环境变量的方法，能为需要编译 C/C++ 代码或生成代码的 crate 编写构建脚本。

构建脚本是一个名为 `build.rs` 的文件，放在 crate 的根目录（与 `Cargo.toml` 同级），与 `src/` 并列。Cargo 在编译 crate 之前会先编译并运行构建脚本，构建脚本可以执行自定义的构建步骤，如生成 Rust 代码、编译 C/C++ 代码、设置环境变量等。

## 35.1 构建脚本的基本结构

构建脚本是一个独立的 Rust 程序，入口是 `main` 函数：

```rust
// build.rs
fn main() {
    println!("cargo:rerun-if-changed=src/template.txt");
    
    // 自定义构建逻辑
}
```

### 在 Cargo.toml 中声明构建脚本

默认情况下，Cargo 会自动检测根目录下的 `build.rs`。也可以在 `Cargo.toml` 中显式指定：

```toml
[package]
build = "build.rs"  # 默认值，可省略
```

## 35.2 构建脚本的输出：cargo 指令

构建脚本通过向标准输出打印特定格式的指令来与 Cargo 通信。这些指令以 `cargo:` 开头。

### 常用指令

| 指令 | 说明 |
|------|------|
| `cargo:rerun-if-changed=PATH` | 当 PATH 文件变化时重新运行构建脚本 |
| `cargo:rustc-cfg=CFG` | 为 rustc 传递配置标志，可在代码中用 `cfg!` 检测 |
| `cargo:rustc-link-lib=LIB` | 链接指定的库 |
| `cargo:rustc-link-search=PATH` | 添加库搜索路径 |
| `cargo:include=PATH` | 添加头文件搜索路径 |
| `cargo:print=...` | 将值传递给 Cargo（较少使用） |

### 示例：rerun-if-changed

```rust
fn main() {
    // 当 src/ 目录下的文件变化时，重新运行构建脚本
    println!("cargo:rerun-if-changed=src/");
}
```

如果不指定 `rerun-if-changed`，Cargo 默认会监视 `build.rs` 本身的变化。

## 35.3 生成 Rust 代码

构建脚本可以生成 Rust 源码文件，写入到 `OUT_DIR` 环境变量指定的目录中，然后在主代码中通过 `include!` 宏引入。

### OUT_DIR 环境变量

Cargo 会为构建脚本设置 `OUT_DIR` 环境变量，指向构建输出目录。构建脚本可以将生成的文件写入此目录。

```rust
use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let dest_path = Path::new(&out_dir).join("generated.rs");
    
    fs::write(
        &dest_path,
        "pub fn generated_function() -> i32 {\n    42\n}\n",
    ).unwrap();
    
    println!("cargo:rerun-if-changed=build.rs");
}
```

在主代码中引入：

```rust
// src/lib.rs
include!(concat!(env!("OUT_DIR"), "/generated.rs"));

fn main() {
    println!("{}", generated_function()); // 42
}
```

## 35.4 调用外部工具

构建脚本可以调用系统上的外部工具，如 `gcc`、`clang`、`pkg-config` 等，用于编译 C/C++ 代码或检查系统环境。

### 示例：编译 C 代码

```rust
use std::process::Command;

fn main() {
    // 编译 C 源码为目标文件
    let status = Command::new("gcc")
        .args(&["-c", "src/native.c", "-o", "native.o"])
        .status()
        .expect("failed to execute gcc");
    
    assert!(status.success());
    
    // 告诉 rustc 链接生成的目标文件
    println!("cargo:rustc-link-search=native=.");
    println!("cargo:rustc-link-lib=dylib=native");
    
    println!("cargo:rerun-if-changed=src/native.c");
}
```

### 使用 cc crate（推荐）

手动调用 `gcc` 较为繁琐且跨平台支持不佳。社区提供了 [`cc`](https://crates.io/crates/cc) crate，专门用于在构建脚本中编译 C/C++ 代码：

```toml
# Cargo.toml
[build-dependencies]
cc = "1.0"
```

```rust
// build.rs
fn main() {
    cc::Build::new()
        .file("src/native.c")
        .compile("native");
    
    println!("cargo:rerun-if-changed=src/native.c");
}
```

`cc` crate 会自动处理编译器选择、标志设置、目标文件链接等，推荐优先使用。

## 35.5 构建脚本与依赖

构建脚本的依赖在 `Cargo.toml` 中的 `[build-dependencies]` 部分声明，与普通依赖（`[dependencies]`）分开：

```toml
[build-dependencies]
cc = "1.0"
```

构建脚本编译完成后，`[build-dependencies]` 中的 crate 不会包含在最终产物中，只用于构建过程。

## 35.6 常见使用场景

| 场景 | 实现方式 |
|------|---------|
| 生成 Rust 代码 | 写入 `OUT_DIR`，主代码用 `include!` 引入 |
| 编译 C/C++ 代码 | 使用 `cc` crate |
| 检查系统库是否存在 | 使用 `pkg-config` crate 或手动调用 `pkg-config` |
| 根据平台设置不同编译选项 | 在构建脚本中检测目标平台，输出 `cargo:rustc-cfg` |
| 将版本号写入代码 | 构建脚本读取 Git 版本，生成包含版本号的 Rust 代码 |

## 35.7 练习

### 练习 1：编写简单构建脚本

创建一个 crate，在根目录添加 `build.rs`，在其中打印一条信息（如 `println!("构建脚本运行中...")`）。运行 `cargo build`，确认构建脚本被执行。

### 练习 2：生成 Rust 代码

编写一个构建脚本，生成一个包含常量的 Rust 文件写入 `OUT_DIR`，在主代码中使用 `include!` 引入并打印该常量。

### 练习 3：使用 cc crate 编译 C 代码

创建一个简单的 C 源文件 `src/native.c`，使用 `cc` crate 在构建脚本中编译它，并在 Rust 代码中通过 `extern "C"` 调用 C 函数。

### 练习 4：rerun-if-changed 验证

在构建脚本中添加 `println!("cargo:rerun-if-changed=src/data.txt");`，创建 `src/data.txt` 文件。分别修改 `build.rs` 和 `src/data.txt`，观察构建脚本何时重新运行。

## 小结

- 构建脚本 `build.rs` 放在 crate 根目录，在编译前由 Cargo 运行
- 构建脚本通过 `cargo:` 指令与 Cargo 通信
- `OUT_DIR` 环境变量指向构建输出目录，可用于写入生成的文件
- 主代码可用 `include!(concat!(env!("OUT_DIR"), "/文件名"))` 引入生成的代码
- 构建脚本的依赖声明在 `[build-dependencies]` 中
- 推荐使用 `cc` crate 编译 C/C++ 代码，而非手动调用 `gcc`

## 参考

- [The Rust Programming Language - 构建脚本 build.rs](https://doc.rust-lang.org/book/ch15-03-build-scripts.html) (注：官方书中相关内容)
- [Cargo Book - 构建脚本](https://doc.rust-lang.org/cargo/reference/build-scripts.html)
- [cc crate](https://crates.io/crates/cc)
