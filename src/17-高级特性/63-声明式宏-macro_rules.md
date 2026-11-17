# 第 63 章：声明式宏 macro_rules!

&gt; **本章目标**：掌握 `macro_rules!` 声明式宏的基本语法，理解宏的匹配器、重复结构、元变量，能编写简单的声明式宏。

声明式宏（Declarative Macro）使用 `macro_rules!` 宏定义，是 Rust 中最常用的宏类型。它通过模式匹配将输入的代码转换为另一段代码。

## 63.1 基本语法

```rust,playable
macro_rules! say_hello {
    () => {
        println!("Hello!");
    };
}

fn main() {
    say_hello!();
}
```

宏调用使用感叹号 `!` 而不是括号 `()`。

## 63.2 匹配器与元变量

宏的每条规则由**匹配器**（matcher）和**转换体**（transcriber）组成。匹配器使用 `$name:fragment` 形式的元变量捕获输入片段：

| 片段说明符 | 匹配内容 |
|-----------|---------|
| `block` | 块表达式 `{ ... }` |
| `expr` | 表达式 |
| `stmt` | 语句 |
| `ident` | 标识符 |
| `ty` | 类型 |
| `path` | 路径 |
| `literal` | 字面量 |
| `pat` | 模式 |
| `meta` | 元数据 |
| `tt` | 树标记（任意 token 树） |

```rust,playable
macro_rules! create_function {
    ($func_name:ident) => {
        fn $func_name() {
            println!("调用了 {:?}", stringify!($func_name));
        }
    };
}

create_function!(foo);
create_function!(bar);

fn main() {
    foo();
    bar();
}
```

## 63.3 重复结构

使用 `$(...)*` 或 `$(...)+` 语法匹配重复结构：

```rust,playable
macro_rules! calculate {
    (eval $e:expr) => {
        {
            let val: i32 = $e;
            println!("{} = {}", stringify!{$e}, val);
        }
    };
    
    (eval $e:expr, $(; $e:expr),* $(;)?) => {
        $(
            calculate! { eval $e }
        )*
    };
}

fn main() {
    calculate! {
        eval 1 + 2,
        eval 3 + 4,
        eval 5 + 6
    }
}
```

## 63.4 重复计数

`$(...)*` 表示零次或多次重复，`$(...)+` 表示一次或多次重复：

```rust,playable
macro_rules! sum {
    () => {
        0
    };
    ($head:expr $(, $tail:expr)*) => {
        {
            let mut sum = $head;
            $(
                sum = sum + $tail;
            )*
            sum
        }
    };
}

fn main() {
    println!("{}", sum!());           // 0
    println!("{}", sum!(1));          // 1
    println!("{}", sum!(1, 2, 3));    // 6
    println!("{}", sum!(1, 2, 3, 4)); // 10
}
```

## 63.5 卫生（Hygiene）

宏系统具有卫生特性：宏中引入的新标识符不会与调用处的标识符冲突：

```rust,playable
macro_rules! define_var {
    ($name:ident, $value:expr) => {
        let $name = $value;
    };
}

fn main() {
    let x = 10;
    define_var!(x, 20); // 这里的 x 是宏内部的新绑定
    println!("{}", x); // 输出：10
}
```

## 63.6 练习

### 练习 1：min 宏

编写一个 `min!` 宏，接受两个或多个表达式，返回最小值。

### 练习 2：println 宏

编写一个 `my_println!` 宏，接受一个格式化字符串和可选参数，打印格式化后的内容。

### 练习 3：生成 getter 宏

编写一个宏，为给定的字段名生成 getter 方法。

## 小结

- `macro_rules!` 用于定义声明式宏
- 元变量使用 `$name:fragment` 语法
- 重复结构使用 `$(...)*` 或 `$(...)+`
- 宏具有卫生特性，宏内标识符不会意外冲突
- `stringify!` 可以将表达式转换为字符串

## 参考

- [The Rust Programming Language - 宏](https://doc.rust-lang.org/book/ch19-06-macros.html)
- [Rust By Example - 宏](https://doc.rust-lang.org/rust-by-example/macros.html)
- [The Little Book of Rust Macros](https://danielkeep.github.io/tlborm/book/index.html)
