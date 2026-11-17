# 第 143 章 章：Miri 与栈借用

&gt; **本章目标**：理解 Miri 的概念与作用，掌握使用 Miri 检测未定义行为（UB），理解栈借用（stack borrowing）规则，掌握在 unsafe 代码中编写可通过 Miri 验证的代码，能使用 Miri 调试 unsafe Rust 程序。

Miri 是 Rust 的一个解释执行器，用于在编译期检测 Rust 程序中的未定义行为（Undefined Behavior, UB）。对于编写 unsafe 代码的程序员来说，Miri 是不可或缺的工具，因为 unsafe 代码中的很多错误在普通编译和运行时不会立即显现，但会导致严重的内存安全问题。

## 143.1 什么是 Miri

Miri 是 Rust 编译器的一个子项目，它将 Rust 中间表示（MIR）解释执行，而不是编译成机器码运行。Miri 可以检测以下问题：

| 检测项目 | 说明 |
|---------|------|
| 栈借用违规 | 违反 Stacked Borrows 模型的指针使用 |
| 使用未初始化内存 | 读取未初始化的内存 |
| 空指针解引用 | 解引用空指针 |
| 越界访问 | 访问分配范围外的内存 |
| 使用后释放（Use After Free） | 访问已释放的内存 |
| 数据竞争 | 并发访问同一内存位置（至少一个是写） |

## 143.2 安装和使用 Miri

### 安装

```bash
rustup component add miri
```

或者使用 nightly 工具链：

```bash
rustup nightly component add miri
```

### 运行

```bash
cargo +nightly miri run
cargo +nightly miri test
```

Miri 会解释执行程序，运行速度比原生编译慢得多，但能发现很多普通运行不会发现的问题。

## 143.3 栈借用（Stacked Borrows）

栈借用是 Miri 用于验证指针使用合法性的模型。核心规则：

1. 每个内存位置有一个“借用栈”，记录当前谁对该内存有访问权
2. 创建引用时，将新的借用压入栈顶
3. 结束引用时，将借用从栈中移除
4. 只有栈顶的借用可以访问该内存
5. 原始指针（raw pointer）可以绕过部分检查，但创建原始指针时会“冻结”当前借用

### 栈借用违规示例

```rust,playable
fn main() {
    let mut x = 42;
    let r1 = &mut x as *mut i32;  // 创建可变原始指针，冻结 x 的借用
    let r2 = &x;                   // 错误：在 x 被原始指针冻结期间创建引用
    unsafe {
        println!("{}", *r1);     // 可能违反栈借用
    }
}
```

Miri 会检测出这种违反栈借用规则的行为。

## 143.4 使用 Miri 检测 unsafe 代码

回顾第 142 章的 unsafe 队列，我们可以用 Miri 验证它是否有未定义行为：

```bash
# 在项目根目录运行
cargo +nightly miri run
```

如果 Miri 发现问题，会输出详细的错误信息，指向具体的代码行和违规类型。

### 常见的 Miri 错误

| 错误类型 | 常见原因 |
|---------|---------|
| `Stacked Borrows violation` | 在原始指针冻结期间创建了引用，或使用了已被覆盖的借用 |
| `Uninitialized memory` | 读取了未初始化的内存（如 `MaybeUninit` 未正确初始化） |
| `Pointer out of bounds` | 指针超出了分配范围 |
| `Use after free` | 访问了已释放的内存 |

## 143.5 编写可通过 Miri 验证的 unsafe 代码

### 最佳实践

1. **尽量减少 unsafe 代码的范围**：将 unsafe 限制在小的、可审查的代码块中
2. **对外提供安全的 API**：unsafe 内部，安全外部
3. **使用 Miri 定期验证**：在 CI 中运行 `cargo miri test`
4. **不要假设裸指针操作是安全的**：每一次解引用都要确保指针有效且指向已分配内存
5. **遵循栈借用规则**：在持有原始指针期间，不要创建对同一内存的引用

## 143.6 练习

### 练习 1：安装 Miri

运行 `rustup component add miri`（或 nightly 版本），确认 Miri 已安装。

### 练习 2：用 Miri 运行第 142 章的队列

将第 142 章的 `unsafe` 队列代码放入一个新项目，运行 `cargo +nightly miri run`，确认没有未定义行为。

### 练习 3：故意制造栈借用违规

编写一个故意违反栈借用规则的程序（如在原始指针冻结期间创建引用），用 Miri 运行，观察错误信息。

### 练习 4：使用 MaybeUninit

编写一个使用 `std::mem::MaybeUninit` 的程序，手动初始化内存，用 Miri 验证没有读取未初始化内存。

## 小结

- Miri 是 Rust 的解释执行器，用于检测未定义行为
- Miri 可检测栈借用违规、使用未初始化内存、空指针解引用、越界访问、使用后释放等
- 安装：`rustup component add miri`，运行：`cargo +nightly miri run/test`
- 栈借用（Stacked Borrows）是 Miri 验证指针使用的核心模型
- 编写 unsafe 代码时应使用 Miri 定期验证，确保没有未定义行为

## 参考

- [Miri 项目页面](https://github.com/rust-lang/miri)
- [The Rustonomicon - 未定义行为](https://doc.rust-lang.org/nomicon/behavior-not-considered-undefined.html)
- [Stacked Borrows 模型](https://github.com/rust-lang/unsafe-code-guidelines/blob/master/wip/stacked-borrows.md)
