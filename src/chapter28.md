# 第二十八章：攻克编译错误

Rust 编译器以其详尽的错误信息著称，很多时候编译器不仅会告诉你哪里错了，还会给出修复建议。本章介绍常见的编译错误类型、如何阅读编译器错误信息，以及如何系统性地修复它们。

本章主要讲解：对抗编译检查、生命周期错误、重复借用错误、类型未限制、幽灵数据与 PhantomData、Rust 常见陷阱。

## 28.1 对抗编译检查

Rust 的编译检查器（borrow checker）会在编译期强制执行所有权和借用规则。初学者常会觉得编译器在“阻挠”自己，但实际上编译器是在帮你在编译期发现潜在的运行时错误。

### 常见的编译检查场景

1. **移动后使用**：变量的所有权移动后，不能再使用原变量
2. **不可变变量修改**：没有 `mut` 却试图修改变量
3. **越界访问**：数组或 vector 索引超出范围（运行时 panic）
4. **未处理的错误**：`Result` 或 `Option` 没有被处理

### 如何与编译器协作

- **仔细阅读错误信息**：Rust 的错误信息通常包含错误位置、错误原因和修复建议
- **使用 `--explain`**：`rustc --explain E0382` 可以查看特定错误代码的详细解释
- **临时使用 `unwrap()` 或 `expect()`**：在原型开发阶段，可以先用 `unwrap()` 快速推进，稍后再替换为正确的错误处理
- **添加类型标注**：当编译器无法推断类型时，手动添加类型标注

## 28.2 生命周期错误

生命周期错误通常涉及引用的有效性。最常见的是“悬垂引用”（dangling reference）：引用指向的数据已经被释放。

### 悬垂引用错误

```rust
// 错误示例（编译失败）：
fn dangle() -> &str {
    let s = String::from("hello");
    &s  // s 在函数结束时被 drop，返回的引用悬垂
}
```

### 修复方案

```rust,playable
// 修复方案 1：返回拥有所有权的 String
fn no_dangle() -> String {
    let s = String::from("hello");
    s
}

// 修复方案 2：调用者提供缓冲区
fn copy_to_buffer(s: &str, buffer: &mut [u8]) -> usize {
    let bytes = s.as_bytes();
    let len = bytes.len().min(buffer.len());
    buffer[..len].copy_from_slice(&bytes[..len]);
    len
}
```

### 生命周期标注错误

当函数接收多个引用并返回引用时，需要标注生命周期以告诉编译器返回值与哪个输入引用相关联：

```rust,playable
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
```

如果省略生命周期标注，编译器会报错，提示需要添加 `'a`。

## 28.3 重复借用错误

Rust 的借用规则：在任意给定时间，要么有任意数量的不可变引用，要么有且仅有一个可变引用，二者不能共存。

### 错误示例

```rust,playable
fn main() {
    let mut s = String::from("hello");

    let r1 = &s; // 不可变借用
    let r2 = &s; // 不可变借用，可以共存
    println!("{} {}", r1, r2);

    // 错误：在 r1 和 r2 仍然可用时，创建可变借用
    // let r3 = &mut s;
    // println!("{}", r3);
}
```

### 修复方案

确保不可变引用在创建可变引用之前已经不再使用：

```rust,playable
fn main() {
    let mut s = String::from("hello");

    let r1 = &s;
    let r2 = &s;
    println!("{} {}", r1, r2); // r1 和 r2 最后一次使用在此

    // 现在可以创建可变借用了
    let r3 = &mut s;
    println!("{}", r3);
}
```

或者将不可变借用的作用域限制在更小的范围内：

```rust,playable
fn main() {
    let mut s = String::from("hello");

    {
        let r1 = &s;
        let r2 = &s;
        println!("{} {}", r1, r2);
    } // r1 和 r2 在这里超出作用域

    let r3 = &mut s;
    println!("{}", r3);
}
```

## 28.4 类型未限制

当编译器无法确定类型时，会报“类型未限制”错误。这通常发生在泛型函数或 `collect()` 调用中。

### 错误示例

```rust,playable
// 错误：编译器不知道 v 应该是 Vec<i32> 还是 Vec<String> 等
let v = vec![]; 
v.push(1);
```

### 修复方案

添加显式类型标注：

```rust,playable
let v: Vec<i32> = vec![]; // 或者 let mut v: Vec<i32> = Vec::new();
v.push(1);
```

或者使用类型推断的上下文：

```rust,playable
let v: Vec<_> = (0..5).collect(); // 编译器可以根据后续使用推断类型
```

## 28.5 幽灵数据与 PhantomData

当结构体包含泛型参数但字段中没有实际使用该泛型类型时，编译器会发出警告或无法正确推断变异性（variance）。此时可以使用 `std::marker::PhantomData<T>` 来告诉编译器该结构体与 `T` 有逻辑关联。

### 错误示例

```rust
// 错误：T 没有被使用，编译器无法确定变异性
struct Holder<T> {
    value: u32,
}
```

### 修复方案

```rust,playable
use std::marker::PhantomData;

struct Holder<T> {
    value: u32,
    _marker: PhantomData<T>, // 告诉编译器 Holder 与 T 有关联
}

fn main() {
    let h: Holder<String> = Holder { value: 42, _marker: PhantomData };
    println!("value = {}", h.value);
}
```

### 常见用法

- 标记结构体拥有某种类型的数据（虽然字段中不直接持有）
- 影响自动推导的 `Send`/`Sync` 等自动 trait

## 28.6 Rust 常见陷阱

### 1. for 循环中使用外部数组

```rust,playable
let arr = [1, 2, 3];
for i in 0..3 {
    println!("{}", arr[i]);
}
```

不要试图在循环中修改 `arr` 的元素而不使用可变引用。

### 2. 线程类型导致的栈溢出

递归调用过深或在栈上分配过大的数组会导致栈溢出。对于大型数据，应使用 `Box` 或 `Vec`（堆分配）。

```rust,playable
// 不太好：大数组在栈上
let large_array = [0; 100_000_000]; // 可能栈溢出

// 更好：在堆上
let large_vec = vec![0; 100_000_000];
```

### 3. 算术溢出导致 panic

在调试模式下，整数溢出会 panic；在发布模式下会进行环绕（wrapping）。可以使用显式方法避免：

```rust,playable
let a: u8 = 255;
let b = a.wrapping_add(1); // 结果为 0，不 panic
let b = a.checked_add(1);  // 返回 None，不 panic
```

### 4. 闭包中奇怪的生命周期

闭包捕获环境变量时，可能会意外地延长变量的生命周期或导致借用冲突。需要注意闭包的捕获模式（不可变借用、可变借用、移动）。

### 5. 可变变量不可变？

```rust
let mut x = 5;
let y = &x; // y 是不可变引用
// x = 6; // 错误：不能在有不可变引用时修改 x
```

一旦创建了不可变引用，在引用有效期间不能修改原变量。

### 6. 可变借用失败引发的深入思考

```rust
let mut s = String::from("hello");
let r1 = &s;
let r2 = &mut s; // 错误：不可变引用和可变借用不能同时存在
```

### 7. 不太勤快的迭代器

Rust 的迭代器是惰性的，只有调用消费适配器（如 `collect`、`sum`、`for` 循环）时才会执行。忘记调用消费适配器会导致代码不执行。

```rust,playable
let v = vec![1, 2, 3];
v.iter().map(|x| x * 2); // 没有任何效果！
// 需要：
let doubled: Vec<_> = v.iter().map(|x| x * 2).collect();
```

### 8. 奇怪的序列 x..y

`1..5` 表示 1, 2, 3, 4（不包含 5）；`1..=5` 表示 1, 2, 3, 4, 5（包含 5）。容易混淆这两者。

## 28.7 练习题

### 练习 1：移动后使用

故意编写下面这段代码，观察编译器报什么错，然后修复它：

```rust
let s1 = String::from("hello");
let s2 = s1;
println!("{}", s1); // 编译错误：s1 已被移动
```

### 练习 2：生命周期标注

编写一个函数 `longest<'a>(x: &'a str, y: &'a str) -> &'a str`，返回两个字符串切片中较长的那个。尝试省略生命周期标注，观察编译器错误，然后添加正确的标注。

### 练习 3：重复借用

编写一个程序，尝试同时创建一个不可变引用和一个可变引用指向同一个 `String`，观察编译错误。然后修改代码，让不可变引用在创建可变引用之前超出作用域。

### 练习 4：PhantomData

定义一个包含泛型参数 `T` 但字段中不直接使用 `T` 的结构体。不使用 `PhantomData` 时观察编译器警告，然后添加 `PhantomData<T>` 字段，观察警告消失。

### 练习 5：算术溢出

编写一个程序，对 `u8` 类型的变量执行 `255 + 1`，在调试模式和发布模式下分别观察行为。然后使用 `wrapping_add` 或 `checked_add` 避免 panic。
