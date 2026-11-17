# 第二章：基础语法

本章介绍 Rust 最基础的语法元素：变量与可变性、数据类型、函数、注释和控制流。如果你熟悉其他编程语言，大部分内容会很直观；唯一需要特别注意的地方是 Rust 对**可变性**的严格管理。

## 2.1 变量与可变性

在 Rust 中，变量默认是**不可变**的。这意味着一旦绑定了值，就不能再修改。如果需要修改，必须显式使用 `mut` 关键字。

```rust,playable
fn main() {
    let x = 5;
    println!("x 的值是：{}", x);
    // x = 6; // 这行会编译错误，因为 x 不可变

    let mut y = 5;
    println!("y 的值是：{}", y);
    y = 6;
    println!("y 的新值是：{}", y);
}
```

### 常量

除了不可变变量，Rust 还有 `const` 常量。常量总是不可变的，并且必须注明类型：

```rust,playable
const MAX_POINTS: u32 = 100_000;

fn main() {
    println!("最大点数：{}", MAX_POINTS);
}
```

常量与不可变变量的区别：
- 常量不能使用 `mut`
- 常量必须标注类型
- 常量可以在任何作用域声明，包括全局作用域
- 常量只能绑定到常量表达式，不能绑定到函数调用或在运行时才能计算出的值

### 遮蔽 (Shadowing)

Rust 允许你使用相同的名字声明一个新变量，这叫做“遮蔽”。新变量会“遮蔽”前一个：

```rust,playable
fn main() {
    let z = 5;
    let z = z + 1;
    let z = z * 2;
    println!("z 的最终值是：{}", z); // 输出 12
}
```

遮蔽与 `mut` 的区别：
- 遮蔽可以改变变量的类型，但 `mut` 不能
- 遮蔽创建的是新变量，而 `mut` 修改的是同一个变量

## 2.2 数据类型

Rust 是静态类型语言，编译器需要知道所有变量的类型。大多数情况下，编译器可以推断类型，但在某些情况下需要显式标注。

### 标量类型

标量表示单个值。Rust 有四种基本标量类型：

1. **整数类型**：`i8`, `i16`, `i32`, `i64`, `i128`（有符号），`u8`, `u16`, `u32`, `u64`, `u128`（无符号），以及与机器字长相关的 `isize` 和 `usize`
2. **浮点数**：`f32`，`f64`（默认）
3. **布尔**：`bool`，取值 `true` 或 `false`
4. **字符**：`char`，表示 Unicode 标量值，用单引号括起来

```rust,playable
fn main() {
    let a = 50;       // i32，整数默认类型
    let b = 3.14;     // f64，浮点数默认类型
    let c = true;     // bool
    let d = '🦀';      // char
    println!("{} {} {} {}", a, b, c, d);
}
```

### 复合类型

Rust 有两种基本复合类型：**元组 (tuple)** 和 **数组 (array)**。

#### 元组

元组可以将多个类型不同的值打包成一个复合类型。元组的长度是固定的，创建后不能增删元素：

```rust,playable
fn main() {
    let tup: (i32, f64, u8) = (500, 6.4, 1);

    // 解构
    let (x, y, z) = tup;
    println!("元组解构：{} {} {}", x, y, z);

    // 通过点号 + 索引直接访问
    println!("直接访问第一个元素：{}", tup.0);
}
```

#### 数组

数组中的每个元素类型必须相同，长度在编译时就固定：

```rust,playable
fn main() {
    let arr = [1, 2, 3, 4, 5];
    println!("数组第一个元素：{}", arr[0]);
    println!("数组第二个元素：{}", arr[1]);
}
```

如果尝试访问数组边界之外的索引，Rust 会在运行时 panic（退出并报错）。

## 2.3 函数

函数名和变量名使用 snake_case 风格（所有字母小写，单词间用下划线分隔）。

### 函数定义

```rust,playable
fn main() {
    another_function(10, 'H');
}

fn another_function(x: i32, unit: char) {
    println!("另一个函数：{} {}", x, unit);
}
```

### 函数返回值

函数可以返回值。返回值的类型需要在箭头 `->` 后面声明。函数体的最后一行表达式（没有分号）就是返回值：

```rust,playable
fn main() {
    println!("plus_one(5) = {}", plus_one(5));
}

fn plus_one(x: i32) -> i32 {
    x + 1  // 没有分号，这是表达式，作为返回值
}
```

注意：如果加上分号 `x + 1;`，它就变成了语句，函数会返回 `()`（单元类型，类似其他语言的 `void`）而不是 `x + 1` 的结果。

## 2.4 注释

Rust 支持两种注释：

```rust,playable
fn main() {
    // 这是行注释，注释到行尾

    /*
     * 这是块注释
     * 可以跨多行
     */

    println!("Hello, world!"); // 代码后面也可以加注释
}
```

## 2.5 控制流

### if 表达式

```rust,playable
fn main() {
    let number = 3;

    if number < 5 {
        println!("条件为真");
    } else {
        println!("条件为假");
    }
}
```

`if` 是一个表达式，可以赋值给变量：

```rust,playable
fn main() {
    let condition = true;
    let number = if condition { 5 } else { 6 };
    println!("if 表达式结果：{}", number); // 输出 5
}
```

注意：`if` 和 `else` 两个分支的返回值类型必须一致。

### 循环

Rust 有三种循环：`loop`、`while`、`for`。

#### loop

`loop` 是无限循环，必须配合 `break` 退出：

```rust,playable
fn main() {
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 10 {
            break count * 2; // break 可以带返回值
        }
    };
    println!("loop 结果：{}", result); // 输出 20
}
```

#### while

当条件为真时继续循环：

```rust,playable
fn main() {
    let mut n = 3;
    while n != 0 {
        println!("{}!", n);
        n -= 1;
    }
    println!("LIFTOFF!!!");
}
```

#### for

`for` 用于遍历集合或范围：

```rust,playable
fn main() {
    let arr = [10, 20, 30, 40, 50];

    for element in arr.iter() {
        println!("元素：{}", element);
    }

    // 遍历范围 1..4（包含 1，不包含 4）
    for number in 1..4 {
        println!("{}!", number);
    }
}
```

## 2.6 练习题

### 练习 1：温度转换

编写程序，在华氏度和摄氏度之间转换。

公式：
- 摄氏度 = (华氏度 - 32) × 5/9
- 华氏度 = 摄氏度 × 9/5 + 32

**提示**：使用 `f64` 类型存储温度值。

### 练习 2：第 n 个斐波那契数

编写程序，计算并打印第 n 个斐波那契数（从 1 开始：1, 1, 2, 3, 5, 8, ...）。

**提示**：使用 `loop` 或 `for` 循环，保存前两个数字。

### 练习 3：圣诞十二日歌

打印《圣诞十二日歌》的歌词。每一天都对应一个礼物，并且要包含之前所有天的礼物。

**提示**：使用 `for` 循环遍历 1 到 12，在循环内部用 `match` 处理每一天的礼物。
