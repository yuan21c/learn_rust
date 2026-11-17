# 第 109 章：build.rs 构建脚本基础

&gt; **本章目标**：理解构建脚本（build.rs）的概念，掌握编写构建脚本的基本方法，了解构建脚本与 FFI 的关系，能编写简单的构建脚本来自动化构建过程。

构建脚本（build.rs）是 Cargo 在编译 Rust 项目前执行的脚本，常用于自动化构建过程，如生成代码、编译 C/C++ 代码、设置环境变量等。

## 109.1 构建脚本基础

构建脚本放在项目根目录下的 `build.rs` 文件中：

```rust
// build.rs
fn main() {
    println!("cargo:rustc-link-lib=mylib");
    println!("cargo:rerun-if-changed=src/native.c");
}
```

## 109.2 构建脚本指令

构建脚本通过向标准输出打印特定指令来与 Cargo 通信：

| 指令 | 说明 |
|------|------|
| `cargo:rustc-link-lib=NAME` | 链接库名称 |
| `cargo:rustc-link-search=PATH` | 添加库搜索路径 |
| `cargo:rerun-if-changed=PATH` | 当文件变化时重新运行构建脚本 |
| `cargo:rustc-cfg=CFG` | 传递编译配置 |

## 109.3 环境变量

构建脚本可以访问 Cargo 提供的环境变量：

| 环境变量 | 说明 |
|----------|------|
| `CARGO_MANIFEST_DIR` | 包根目录 |
| `OUT_DIR` | 构建输出目录 |
| `TARGET` | 目标平台 |
| `OPT_LEVEL` | 优化级别 |
| `DEBUG` | 是否调试构建 |

```rust,playable
fn main() {
    println!("cargo:rustc-cfg=my_feature");
    println!("cargo:rustc-link-lib=mylib");
    println!("cargo:rustc-link-search={}/lib", std::env::var("CARGO_MANIFEST_DIR").unwrap());
}
```

## 109.4 与 FFI 结合

构建脚本常与 FFI 配合使用，先编译 C/C++ 代码，再链接到 Rust 程序：

```rust,playable
fn main() {
    // 编译 C 代码
    cc::Build::new()
        .file("src/native.c")
        .compile("mylib");
    
    // 告诉 Rust 链接此库
    println!("cargo:rustc-link-lib=mylib");
}
```

## 109.5 练习

### 练习 1：简单构建脚本

编写一个构建脚本，输出构建信息。

### 练习 2：结合 FFI

编写一个构建脚本，编译 C 代码并链接到 Rust 程序中。

## 小结

- 构建脚本放在项目根目录的 `build.rs` 中
- 通过 `cargo:` 前缀的指令与 Cargo 通信
- `OUT_DIR` 环境变量指向构建输出目录
- 常与 FFI 结合使用，编译 C/C++ 代码

## 参考

- [Cargo Book - 构建脚本](https://doc.rust-lang.org/cargo/reference/build-scripts.html)
