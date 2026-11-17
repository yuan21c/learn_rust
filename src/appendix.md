# 附录

本书的附录部分提供快速查阅参考，包括关键字、运算符与符号、可推导的 Trait、实用开发工具和 Rust 版本说明。

---

# 附录 A：关键字

Rust 的关键字分为三类：**保留关键字**（目前使用）、**未使用的保留关键字**（未来可能使用）和**原始标识符**（使用 `r#` 前缀可作为标识符）。

## 目前使用的关键字

| 关键字 | 说明 |
|--------|------|
| `as` | 类型转换或重命名导入 |
| `async` | 定义异步函数或块 |
| `await` | 等待异步操作完成 |
| `break` | 退出循环 |
| `const` | 定义常量或不变指针 |
| `continue` | 继续下一次循环 |
| `crate` | 引用当前 crate 根 |
| `else` | if 表达式的分支 |
| `enum` | 定义枚举 |
| `extern` | 链接外部代码（FFI） |
| `false` | 布尔值 false |
| `fn` | 定义函数 |
| `for` | 遍历迭代器 |
| `if` | 条件判断 |
| `impl` | 实现 trait 或方法 |
| `in` | for 循环的集合 |
| `let` | 绑定变量 |
| `loop` | 无限循环 |
| `match` | 模式匹配 |
| `mod` | 定义模块 |
| `move` | 闭包获取所有权 |
| `mut` | 可变 |
| `pub` | 公有可见性 |
| `ref` | 模式匹配中的引用绑定 |
| `return` | 从函数返回 |
| `static` | 全局静态变量 |
| `struct` | 定义结构体 |
| `super` | 父模块 |
| `trait` | 定义 trait |
| `true` | 布尔值 true |
| `type` | 类型别名 |
| `unsafe` | 不安全代码块 |
| `use` | 导入符号 |
| `where` | 约束子句 |
| `while` | 循环 |
| `dyn` | 动态分发 trait 对象 |

## 未使用的保留关键字

这些关键字当前未使用，但未来可能被使用，不能作为标识符：

`abstract`, `become`, `box`, `do`, `final`, `macro`, `override`, `priv`, `typeof`, `unsized`, `virtual`, `yield`

## 原始标识符

使用 `r#` 前缀可以使用关键字作为标识符：

```rust
let r#type = 5;
let r#match = 10;
```

---

# 附录 B：运算符和符号

## 算术运算符

| 运算符 | 说明 | 示例 |
|--------|------|------|
| `+` | 加法 | `a + b` |
| `-` | 减法 | `a - b` |
| `*` | 乘法 | `a * b` |
| `/` | 除法 | `a / b` |
| `%` | 取模 | `a % b` |

## 赋值运算符

| 运算符 | 说明 | 示例 |
|--------|------|------|
| `=` | 简单赋值 | `a = b` |
| `+=` | 加法赋值 | `a += b` |
| `-=` | 减法赋值 | `a -= b` |
| `*=` | 乘法赋值 | `a *= b` |
| `/=` | 除法赋值 | `a /= b` |
| `%=` | 取模赋值 | `a %= b` |

## 比较运算符

| 运算符 | 说明 | 示例 |
|--------|------|------|
| `==` | 等于 | `a == b` |
| `!=` | 不等于 | `a != b` |
| `>` | 大于 | `a > b` |
| `<` | 小于 | `a < b` |
| `>=` | 大于等于 | `a >= b` |
| `<=` | 小于等于 | `a <= b` |

## 逻辑运算符

| 运算符 | 说明 | 示例 |
|--------|------|------|
| `&&` | 逻辑与 | `a && b` |
| `\|\|` | 逻辑或 | `a \|\| b` |
| `!` | 逻辑非 | `!a` |

## 按位运算符

| 运算符 | 说明 | 示例 |
|--------|------|------|
| `&` | 按位与 | `a & b` |
| `\|` | 按位或 | `a \| b` |
| `^` | 按位异或 | `a ^ b` |
| `!` | 按位取反 | `!a` |
| `<<` | 左移 | `a << b` |
| `>>` | 右移 | `a >> b` |

## 其他符号

| 符号 | 说明 | 示例 |
|--------|------|------|
| `::` | 路径分隔符 | `std::io::Result` |
| `.` | 成员访问 | `obj.method()` |
| `,` | 分隔符 | `fn(a, b)` |
| `;` | 语句终止符 | `let x = 5;` |
| `->` | 返回类型箭头 | `fn f() -> i32` |
| `=>` | match 分支箭头 | `pat => expr` |
| `&` | 引用（借用） | `&x` |
| `&mut` | 可变引用 | `&mut x` |
| `*` | 解引用/裸指针 | `*ptr` |
| `!` | 宏调用/never 类型 | `println!()` / `!` |
| `..` | 范围/结构体更新 | `1..5` / `..other` |
| `..=` | 包含范围 | `1..=5` |
| `<>` | 泛型参数 | `Vec<i32>` |
| `[]` | 数组/索引 | `[1, 2, 3]` / `arr[0]` |
| `{}` | 块/格式化 | `{}` / `format!()` |
| `()` | 元组/函数调用 | `()` / `f()` |

---

# 附录 C：可推导的 Trait

Rust 标准库提供了多个可以通过 `#[derive]` 自动实现的 trait。使用 `#[derive(Trait1, Trait2, ...)]` 可以避免手写样板代码。

## 常见的可推导 Trait

| Trait | 说明 | 适用类型 |
|-------|------|----------|
| `Debug` | 使用 `{:?}` 格式化打印 | 所有字段都实现 Debug |
| `Clone` | 显式复制 `.clone()` | 所有字段都实现 Clone |
| `Copy` | 隐式复制（栈上） | 所有字段都实现 Copy |
| `PartialEq` | 相等比较 `==` | 所有字段都实现 PartialEq |
| `Eq` | 等价关系（自反性等） | 所有字段都实现 Eq |
| `PartialOrd` | 部分顺序比较 `<` `>` 等 | 所有字段都实现 PartialOrd |
| `Ord` | 全序比较 | 所有字段都实现 Ord |
| `Hash` | 哈希，可用于 HashMap 键 | 所有字段都实现 Hash |
| `Default` | 默认值 `Default::default()` | 所有字段都实现 Default |

## 示例

```rust,playable
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p1 = Point { x: 1, y: 2 };
    let p2 = p1; // Copy，p1 仍可用
    println!("{:?}", p1); // Debug
    println!("{}", p1 == p2); // PartialEq
    let mut map = std::collections::HashMap::new(); // Hash
    map.insert(p1, 1);
    let p3 = Point::default(); // Default，值为 (0, 0)
}
```

## 不能自动推导的 Trait

以下 trait 不能通过 `#[derive]` 自动实现，需要手动实现：

- `Display`（`{}` 格式化）
- `Read`、`Write`（I/O trait）
- `Iterator`
- `Future`
- 自定义 trait

---

# 附录 D：实用开发工具

Rust 生态中有许多优秀的开发工具，可以提升开发效率和代码质量。

## 包管理与构建

| 工具 | 说明 | 安装命令 |
|------|------|----------|
| `cargo` | Rust 包管理器和构建系统（随 rustc 安装） | `rustup` 安装即包含 |
| `cargo-edit` | 在命令行管理依赖（`cargo add`、`cargo rm`、`cargo upgrade`） | `cargo install cargo-edit` |
| `cargo-watch` | 监听文件变化并自动运行命令 | `cargo install cargo-watch` |
| `cargo-expand` | 查看宏展开后的代码 | `cargo install cargo-expand` |

## 代码质量

| 工具 | 说明 | 安装命令 |
|------|------|----------|
| `rustfmt` | 代码格式化（随 rustc 安装） | `rustup component add rustfmt` |
| `clippy` | 代码静态检查（随 rustc 安装） | `rustup component add clippy` |
| `cargo-audit` | 检查依赖中的已知安全漏洞 | `cargo install cargo-audit` |

## 测试与性能

| 工具 | 说明 | 安装命令 |
|------|------|----------|
| `criterion` | 基准测试框架 | `cargo add criterion --dev` |
| `proptest` | 属性测试框架 | `cargo add proptest --dev` |
| `tokio-test` | 异步代码测试工具 | `cargo add tokio-test --dev` |

## 调试与分析

| 工具 | 说明 |
|------|------|
| `gdb` / `lldb` | 调试器 |
| `perf` | Linux 性能分析工具 |
| `valgrind` | 内存调试和分析 |
| `flamegraph` | 生成火焰图 |

## 常用 Cargo 命令

```bash
cargo new <项目名>           # 创建新项目
cargo build                  # 编译项目
cargo run                    # 编译并运行
cargo check                  # 快速检查代码能否编译
cargo test                   # 运行测试
cargo bench                  # 运行基准测试
cargo doc                    # 生成文档
cargo build --release        # 发布模式编译（优化）
cargo add <crate>            # 添加依赖（需 cargo-edit）
cargo upgrade                # 升级依赖（需 cargo-edit）
cargo fmt                    # 格式化代码
cargo clippy                 # 代码静态检查
```

---

# 附录 E：版本

## Rust 发布渠道

Rust 有三个发布渠道：

| 渠道 | 说明 | 适用场景 |
|------|------|----------|
| **Stable** | 稳定版，每 6 周发布一次 | 生产环境，绝大多数用户 |
| **Beta** | 测试版，稳定版的候选 | 提前测试新特性 |
| **Nightly** | 每日构建版，包含实验性特性 | 底层开发、尝试新特性 |

切换渠道：

```bash
rustup default stable
rustup default nightly
rustup override set nightly  # 仅当前项目
```

## 版本管理

```bash
rustup --version               # 查看 rustup 版本
rustc --version                # 查看编译器版本
cargo --version                # 查看 Cargo 版本
rustup list                    # 列出已安装的工具链
rustup install nightly         # 安装 nightly 工具链
rustup uninstall nightly       # 卸载 nightly 工具链
rustup update                  # 更新所有工具链
```

## 版本兼容性

Rust 保证**向后兼容**：稳定版代码在未来的稳定版中都能编译通过。这一点由 Rust 项目严格保障。

不稳定特性（需要 nightly 且使用 `#![feature(...)]`）不保证兼容性，可能在任何版本中更改或移除。

## 版本查询

查看 Rust 版本变更日志：

- https://github.com/rust-lang/rust/releases
- https://doc.rust-lang.org/nightly/unstable-book/

---

本书至此结束。祝你学习 Rust 愉快！
