# 第十章：测试

测试是确保代码正确性的重要手段。Rust 内置了测试支持，你可以使用 `cargo test` 命令运行所有测试，无需额外安装测试框架。

本章主要讲解：编写测试、测试的组织（单元测试与集成测试）、常用断言宏、测试结果的控制。

## 10.1 编写测试

Rust 的测试函数使用 `#[test]` 属性标记。测试函数应该放在 `#[cfg(test)]` 模块中，这样它们只会在运行 `cargo test` 时被编译和执行，不会影响生产代码。

### 一个简单的测试

```rust,playable
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }
}
```

- `#[cfg(test)]`：表示这个模块只在测试时编译
- `use super::*`：导入父模块（即你的库代码）中的所有公有项
- `#[test]`：标记这个函数是一个测试
- `assert_eq!`：断言两个值相等，不等时打印两个值并 panic

### 检查 panic

如果你想测试代码在某些条件下是否会 panic，可以使用 `#[should_panic]` 属性：

```rust,playable
#[test]
#[should_panic(expected = "Guess value must be less than or equal to 100")]
fn greater_than_100() {
    Guess::new(200);
}
```

`expected` 参数可选，用于检查 panic 信息是否包含指定文本。

### 常用断言宏

| 宏 | 说明 |
|----|------|
| `assert!(condition)` | 断言条件为真，否则 panic |
| `assert_eq!(left, right)` | 断言左右两个值相等 |
| `assert_ne!(left, right)` | 断言左右两个值不相等 |

### 自定义 panic 信息

`assert_eq!` 和 `assert_ne!` 都可以添加自定义消息：

```rust,playable
let result = greeting("Carol");
assert!(
    result.contains("Carol"),
    "问候语没有包含名字，实际结果是：{}",
    result
);
```

## 10.2 测试的组织

Rust 中的测试分为两种：**单元测试**和**集成测试**。

### 单元测试

单元测试放在与被测代码同一文件中的 `#[cfg(test)] mod tests` 模块中。它们可以测试私有函数和私有结构体，因为它们与被测代码在同一个 crate 内。

典型结构：

```rust,playable
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_adds_two() {
        assert_eq!(add(2, 2), 4);
    }
}
```

### 集成测试

集成测试放在 `tests/` 目录中，每个 `.rs` 文件都是一个独立的测试 crate。集成测试只能使用被测 crate 的公有 API，就像外部用户使用你的库一样。

创建 `tests/integration_test.rs`：

```rust
use chapter10::add;

#[test]
fn integration_add_test() {
    assert_eq!(add(2, 2), 4);
}
```

注意：集成测试中不需要 `#[cfg(test)]`，因为 `tests/` 目录下的文件默认只在测试时编译。

### 测试模块与子模块

你可以将单元测试进一步拆分成子模块，按功能组织：

```rust
#[cfg(test)]
mod tests {
    mod math_tests {
        use super::super::*;

        #[test]
        fn add_works() {
            assert_eq!(add(2, 2), 4);
        }
    }

    mod string_tests {
        use super::super::*;

        #[test]
        fn greeting_works() {
            let result = greeting("world");
            assert!(result.contains("world"));
        }
    }
}
```

### 运行测试

```bash
cargo test                    # 运行所有测试
cargo test it_works           # 只运行名称包含 "it_works" 的测试
cargo test -- --ignored       # 运行被标记为 #[ignore] 的测试
cargo test -- --test-threads=1  # 使用单线程运行测试
```

### 忽略测试

如果某个测试耗时较长，暂时不想运行，可以用 `#[ignore]` 标记：

```rust,playable
#[test]
#[ignore]
fn expensive_test() {
    // 耗时的测试
}
```

## 10.4 练习题

### 练习 1：编写单元测试

为第 4 章（结构体）中的 `Rectangle` 结构体编写单元测试，测试以下功能：
1. `area()` 方法正确计算面积
2. `can_hold()` 方法正确判断一个矩形是否能容纳另一个

将测试放在与 `Rectangle` 相同的文件中的 `#[cfg(test)] mod tests` 里。

### 练习 2：编写集成测试

在 `tests/` 目录下创建一个集成测试文件，测试第 7 章（集合类型）中 HashMap 的插入和查询功能。

**提示**：集成测试需要使用 `use` 导入你的 crate，并且只能调用公有 API。

### 练习 3：should_panic 测试

为第 8 章（错误处理）中的 `Guess` 结构体编写 `#[should_panic]` 测试，验证当输入值超出 1~100 范围时会正确 panic。

**提示**：使用 `#[should_panic(expected = "...")]` 检查 panic 信息。

### 练习 4：自定义断言消息

编写一个函数 `divide(a: i32, b: i32) -> i32`，当除数为 0 时 panic。编写测试验证除以 0 时会 panic，并在 panic 消息中包含“除数不能为 0”。
