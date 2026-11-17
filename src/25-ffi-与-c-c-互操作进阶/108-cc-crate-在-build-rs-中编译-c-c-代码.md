# 第 108 章：cc crate：在 build.rs 中编译 C/C++ 代码

&gt; **本章目标**：掌握使用 cc crate 在构建脚本中编译 C/C++ 代码，理解构建脚本与 FFI 的配合，能编写混合 Rust 和 C/C++ 的项目。

cc crate 是 Rust 生态中常用的工具，用于在构建脚本（build.rs）中编译 C/C++ 代码，并将其链接到 Rust 程序中。

## 108.1 安装 cc crate

```toml
[build-dependencies]
cc = "1.0"
```

## 108.2 基本用法

```rust
// build.rs
fn main() {
    cc::Build::new()
        .file("src/native.c")
        .compile("mylib");
}
```

然后在 Rust 代码中使用：

```rust,playable
extern "C" {
    fn my_c_function() -> i32;
}

fn main() {
    unsafe {
        println!("结果：{}", my_c_function());
    }
}
```

## 108.3 完整示例

C 源文件 `src/native.c`：

```c
int my_c_function() {
    return 42;
}
```

构建脚本 `build.rs`：

```rust
fn main() {
    cc::Build::new()
        .file("src/native.c")
        .compile("mylib");
}
```

Rust 主程序 `src/main.rs`：

```rust,playable
extern "C" {
    fn my_c_function() -> i32;
}

fn main() {
    unsafe {
        println!("结果：{}", my_c_function());
    }
}
```

## 108.4 常用配置

```rust,playable
fn main() {
    cc::Build::new()
        .file("src/native.c")
        .include("include")  // 添加头文件搜索路径
        .flag("-std=c99")    // 添加编译标志
        .flag("-Wall")
        .compile("mylib");
}
```

## 108.5 练习

### 练习 1：编译 C 代码

编写一个简单的 C 函数，使用 cc crate 在构建脚本中编译并调用。

### 练习 2：多个 C 文件

编写多个 C 源文件，全部编译并链接到 Rust 程序中。

## 小结

- cc crate 用于在构建脚本中编译 C/C++ 代码
- `cc::Build::new().file().compile()` 是基本用法
- 生成的库可以通过 FFI 调用
- 可以添加头文件路径和编译标志

## 参考

- [cc crate 文档](https://docs.rs/cc)
