# 第七章：常见集合

Rust 标准库提供了几种最常用的集合类型：**Vector（动态数组）**、**字符串**和**Hash Map**。本章将介绍它们的用法、特点和适用场景。

## 7.1 用 Vector 存储列表

`Vec<T>`（简称 vector）允许你存储同一类型的多个值，它们在内存中是连续排列的。Vector 是堆上分配的，可以在运行时增删元素。

### 创建 Vector

```rust,playable
let mut v: Vec<i32> = Vec::new();
v.push(5);
v.push(6);
v.push(7);
v.push(8);
```

也可以使用 `vec!` 宏创建并初始化：

```rust,playable
let v = vec![1, 2, 3, 4, 5];
```

### 读取元素

有两种方式读取元素：

1. 使用索引 `&v[2]`：如果索引越界，程序会 panic
2. 使用 `v.get(2)`：返回 `Option<&T>`，越界时返回 `None`，更安全

```rust,playable
let v = vec![1, 2, 3, 4, 5];

let third: &i32 = &v[2];
println!("第三个元素是：{}", third);

match v.get(2) {
    Some(third) => println!("第三个元素是：{}", third),
    None => println!("没有第三个元素。"),
}
```

### 遍历 Vector

使用 `for` 循环遍历：

```rust,playable
let v = vec![100, 32, 57];
for i in &v {
    println!("{}", i);
}
```

如果需要修改每个元素，使用可变引用：

```rust,playable
let mut v = vec![1, 2, 3];
for i in &mut v {
    *i += 50;
}
```

## 7.2 用字符串存储 UTF-8 编码文本

Rust 标准库中的核心字符串类型有两个：

- **`String`**：可增长、可变、拥有所有权的 UTF-8 编码字符串（存储在堆上）
- **`&str`**：字符串切片，不可变的引用（通常指向 `String` 或字符串字面量）

### 创建 String

```rust,playable
let mut s = String::from("foo");
s.push_str("bar");
println!("{}", s); // 输出 foobar
```

`String::from` 可以从字符串字面量创建 `String`。也可以用 `to_string()`：

```rust
let s = "initial contents".to_string();
```

### 连接字符串

使用 `+` 运算符或 `format!` 宏：

```rust,playable
let s1 = String::from("Hello ");
let s2 = String::from("world!");
let s3 = s1 + &s2; // s1 被移动，不能再使用
println!("{}", s3);
```

注意：`+` 运算符会将左侧的 `String` 移动，右侧需要 `&str` 类型的引用。

如果要连接多个字符串而不移动任何一个，使用 `format!`：

```rust,playable
let s1 = String::from("tic");
let s2 = String::from("tac");
let s3 = String::from("toe");
let s = format!("{}-{}-{}", s1, s2, s3);
println!("{}", s); // 输出 tic-tac-toe
```

### 索引字符串

Rust 不允许使用 `[]` 索引 `String` 的单个字符，因为 UTF-8 字符可能占用不同数量的字节。如果确实需要访问某个位置，可以使用字符串切片，但要确保切片在字符边界上，否则会 panic。

## 7.3 在 Hash Map 中存储键值对

`HashMap<K, V>` 存储键值对，通过键可以快速查找对应的值。它存储在堆上，键和值可以是任意类型。

### 创建和插入

```rust,playable
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Yellow"), 50);
```

### 访问值

使用 `get` 方法返回 `Option<&V>`：

```rust,playable
let team_name = String::from("Blue");
let score = scores.get(&team_name).copied().unwrap_or(0);
println!("Blue 的分数：{}", score);
```

### 遍历

```rust,playable
for (key, value) in &scores {
    println!("{}: {}", key, value);
}
```

### 只在没有值时插入（entry API）

`entry` 方法允许你检查某个键是否已有值，如果没有则插入：

```rust,playable
scores.entry(String::from("Green")).or_insert(30);
```

如果 "Green" 已经存在，则不做任何操作；如果不存在，则插入值 30。

### 基于旧值更新

```rust,playable
let text = "hello world wonderful world";
let mut map = HashMap::new();

for word in text.split_whitespace() {
    let count = map.entry(word).or_insert(0);
    *count += 1;
}

println!("{:?}", map);
// 输出：{"world": 2, "hello": 1, "wonderful": 1}
```

`or_insert(0)` 返回一个可变引用，指向该键对应的值（如果不存在则先插入 0），然后通过 `*count += 1` 累加计数。

## 7.4 练习题

### 练习 1：列表中位数

给定一个整数列表，使用 vector 找出其中位数（排序后位于中间位置的值）和众数（出现次数最多的值）。

**提示**：先对 vector 排序，再找中间元素；众数可以用 HashMap 统计每个数字出现的次数。

### 练习 2：猪拉丁文（Pig Latin）

将字符串转换为猪拉丁文：
- 如果单词以元音字母开头，在末尾加上 "hay"
- 如果单词以辅音字母开头，将开头的辅音字母移到末尾，并加上 "ay"

**提示**：使用 `String` 的 `push_str` 和切片操作，判断第一个字符是否为元音。

### 练习 3：员工管理

使用 HashMap 实现一个简单的员工管理系统，支持以下操作：
- 添加员工到部门（“添加 Sally 到工程部”）
- 列出某个部门的所有员工
- 列出公司所有部门及其员工

**提示**：使用 `HashMap<String, Vec<String>>`，键是部门名，值是该部门的员工列表。
