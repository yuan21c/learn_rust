# 第十二章：闭包与迭代器

本章介绍 Rust 的两个函数式特性：**闭包（Closures）**和**迭代器（Iterators）**。它们让你能够编写简洁、表达力强的代码，同时在编译期保持零开销抽象。

## 12.1 闭包

闭包是可以捕获其周围环境中变量的匿名函数。闭包使用 `|参数| 表达式` 语法定义。

### 基础用法

```rust,playable
fn main() {
    let x = 4;

    let equal_to_x = |z| z == x;
    let y = 4;
    assert!(equal_to_x(y));
}
```

闭包 `equal_to_x` 捕获了环境变量 `x`，即使 `x` 不在闭包的参数列表中，闭包仍然可以使用它。

### 闭包的类型推断

闭包不需要为参数和返回值标注类型，编译器可以自动推断。不过如果需要，也可以显式标注：

```rust
let equal_to_x = |z: i32| -> bool { z == x };
```

### 捕获环境变量

闭包可以以三种方式捕获环境变量，与函数获取参数的方式类似：

1. **不可变借用**（`&T`）：闭包只读取环境变量
2. **可变借用**（`&mut T`）：闭包修改环境变量
3. **移动所有权**（`move`）：闭包获取环境变量的所有权

```rust,playable
fn main() {
    // 不可变借用
    let x = 4;
    let equal_to_x = |z| z == x;
    // x 仍可使用

    // 可变借用
    let mut num = 5;
    let mut add_num = |i: i32| num += i;
    add_num(3);
    println!("num = {}", num); // 输出 8

    // 移动所有权
    let s = String::from("hello");
    let takes_ownership = move || println!("{}", s);
    takes_ownership();
    // s 已被移动，不能再使用，下面这行会编译错误：
    // println!("{}", s);
}
```

`move` 关键字强制闭包获取捕获变量的所有权，这在将闭包传递给新线程时特别有用。

### 闭包可以存储

闭包可以被赋值给变量，然后像函数一样调用：

```rust
let add_one = |x| x + 1;
let result = add_one(5);
println!("{}", result); // 输出 6
```

## 12.2 迭代器

迭代器允许你对一系列项目执行某些任务。Rust 的迭代器是**惰性**的：只有在调用消费适配器（如 `collect`、`sum`、`next`）时，迭代器才会开始工作。

### 迭代器基础

```rust,playable
let v1 = vec![1, 2, 3];
let mut v1_iter = v1.iter();

assert_eq!(v1_iter.next(), Some(&1));
assert_eq!(v1_iter.next(), Some(&2));
assert_eq!(v1_iter.next(), Some(&3));
assert_eq!(v1_iter.next(), None);
```

`v1.iter()` 创建一个迭代不可变引用的迭代器。`next()` 方法返回下一个元素，如果没有更多元素则返回 `None`。

### 消费适配器

消费适配器会消耗迭代器并产生结果，最常用的有：

- `sum()`：求和
- `collect()`：收集为集合（如 `Vec`）

```rust,playable
let v2 = vec![1, 2, 3];
let total: i32 = v2.iter().sum();
println!("sum = {}", total); // 输出 6
```

### 迭代器适配器

迭代器适配器对迭代器进行变换，产生新的迭代器。它们是惰性的，必须配合消费适配器才会执行。

#### `map`

将每个元素通过闭包转换：

```rust,playable
let v3 = vec![1, 2, 3, 4, 5];
let doubled: Vec<i32> = v3.iter().map(|x| x * 2).collect();
println!("doubled: {:?}", doubled); // 输出 [2, 4, 6, 8, 10]
```

#### `filter`

根据条件过滤元素：

```rust,playable
let evens: Vec<i32> = v3.iter()
    .filter(|x| **x % 2 == 0)  // x 是 &i32，需要两次解引用
    .copied()
    .collect();
println!("evens: {:?}", evens); // 输出 [2, 4]
```

注意：`iter()` 产生的是引用，`filter` 闭包中的 `x` 是 `&i32`，需要 `*x` 解引用一次得到 `i32`。如果要得到拥有所有权的值，可以使用 `.copied()`。

#### 链式调用

迭代器适配器可以链式调用，形成表达力强的数据处理流水线：

```rust,playable
let result: i32 = v3.iter()
    .filter(|x| **x > 2)
    .map(|x| *x * 10)
    .sum();
println!("result = {}", result); // 输出 120
```

### 自定义迭代器

你可以为自己的类型实现 `Iterator` trait，只需要实现 `next` 方法：

```rust,playable
struct Counter {
    count: u32,
}

impl Counter {
    fn new() -> Counter {
        Counter { count: 0 }
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        self.count += 1;
        if self.count < 6 {
            Some(self.count)
        } else {
            None
        }
    }
}

let mut counter = Counter::new();
assert_eq!(counter.next(), Some(1));
assert_eq!(counter.next(), Some(2));
assert_eq!(counter.next(), Some(3));
assert_eq!(counter.next(), Some(4));
assert_eq!(counter.next(), Some(5));
assert_eq!(counter.next(), None);
```

## 12.4 练习题

### 练习 1：闭包计算器

编写一个闭包，接受两个 `i32` 参数并返回它们的和、积和差。然后编写一个函数，接受这个闭包作为参数并调用它。

**提示**：闭包可以像普通值一样传递，但因为不同的闭包具有不同的匿名类型，通常需要使用 `impl Fn(i32, i32) -> i32` 或 `&dyn Fn(i32, i32) -> i32` 作为参数类型。

### 练习 2：过滤偶数并求和

给定一个 `Vec<i32>`，使用迭代器适配器过滤出所有偶数，然后求和。

**提示**：使用 `filter` 和 `sum`。

### 练习 3：自定义迭代器：斐波那契

实现一个自定义迭代器 `Fibonacci`，生成斐波那契数列（0, 1, 1, 2, 3, 5, 8, ...）。

**提示**：在 `next` 方法中保存前两个数字，每次调用返回下一个数字并更新状态。

### 练习 4：将迭代器结果收集到 HashMap

给定一个字符串 slice，统计每个单词出现的次数，结果存储在 `HashMap<&str, i32>` 中。

**提示**：使用 `split_whitespace()` 创建迭代器，然后用 `fold` 或 `for` 循环构建 HashMap。
