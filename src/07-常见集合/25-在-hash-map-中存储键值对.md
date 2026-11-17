# 第 21 章：在 Hash Map 中存储键值对

&gt; **本章目标**：掌握 `HashMap<K, V>` 的创建、插入、查询、更新与删除，理解哈希映射的所有权与哈希函数，掌握 `Entry` API 的用法，能在实际程序中选择并使用哈希映射。

`HashMap<K, V>` 是一种存储键值对（key-value pairs）的集合，通过哈希函数将键映射到值，支持高效的查找、插入和删除。键 `K` 和值 `V` 可以是任意类型，但所有键必须同类型，所有值也必须同类型。

## 21.1 创建 Hash Map

需要先导入 `std::collections::HashMap`：

```rust,playable
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    println!("{:?}", scores);
}
```

输出（顺序可能不同）：

```
{"Yellow": 50, "Blue": 10}
```

注意：`HashMap` 不保证元素的顺序，遍历或打印时的顺序是不确定的。

### 使用 `collect` 从元组向量创建

如果有两个向量（一个存键，一个存值），可以使用 `zip` 和 `collect` 创建 `HashMap`：

```rust,playable
use std::collections::HashMap;

fn main() {
    let teams = vec![String::from("Blue"), String::from("Yellow")];
    let initial_scores = vec![10, 50];

    let scores: HashMap<_, _> = teams.iter().zip(initial_scores.iter()).collect();

    println!("{:?}", scores);
}
```

这里 `HashMap<_, _>` 让编译器推断键和值的类型。`zip` 将两个向量配对，`collect` 将配对收集到 `HashMap` 中。

## 21.2 访问哈希映射中的值

使用 `get()` 方法并传入键的引用，返回 `Option<&V>`：

```rust,playable
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);

    let team_name = String::from("Blue");
    let score = scores.get(&team_name);

    match score {
        Some(s) => println!("Blue 的得分是：{}", s),
        None => println!("没有该球队的得分"),
    }
}
```

输出：

```
Blue 的得分是：10
```

## 21.3 遍历哈希映射

使用 `for` 循环遍历所有键值对：

```rust,playable
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    for (key, value) in &scores {
        println!("{}: {}", key, value);
    }
}
```

输出顺序不确定：

```
Blue: 10
Yellow: 50
```

## 21.4 更新哈希映射

### 插入或替换值

如果键已存在，`insert()` 会替换旧值并返回旧值：

```rust,playable
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Blue"), 25); // 替换旧值

    println!("{:?}", scores); // {"Blue": 25}
}
```

### 仅在键不存在时插入：Entry API

`entry()` 方法配合 `or_insert()` 可以在键不存在时插入值，若已存在则不做修改：

```rust,playable
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);

    // Blue 已存在，不会插入
    scores.entry(String::from("Blue")).or_insert(50);
    // Yellow 不存在，会插入 50
    scores.entry(String::from("Yellow")).or_insert(50);

    println!("{:?}", scores);
}
```

输出：

```
{"Yellow": 50, "Blue": 10}
```

### 基于旧值更新

`or_insert()` 返回可变引用，可以基于当前值进行更新：

```rust,playable
use std::collections::HashMap;

fn main() {
    let text = "hello world wonderful world";
    let mut map = HashMap::new();

    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }

    println!("{:?}", map);
}
```

输出：

```
{"world": 2, "hello": 1, "wonderful": 1}
```

这里 `or_insert(0)` 返回 `&mut i32`，通过解引用 `*count += 1` 对计数加 1。

## 21.5 哈希映射的所有权

将值插入 `HashMap` 后，值的所有权会被移动到哈希映射中：

```rust,playable
use std::collections::HashMap;

fn main() {
    let field_name = String::from("颜色");
    let field_value = String::from("蓝色");

    let mut map = HashMap::new();
    map.insert(field_name, field_value);
    // field_name 和 field_value 此时已失效，不能再使用
}
```

如果需要保留原变量的使用权，可以插入引用，但必须确保引用的数据在哈希映射使用期间始终有效（涉及生命周期，第 31 章会详细介绍）。

## 21.6 哈希函数

Rust 默认使用 `SipHash` 哈希函数，它可以抵抗拒绝服务（DoS）攻击，但速度不是最快的。如果对性能有极高要求且不担心安全性问题，可以指定自定义的哈希函数，但这需要实现 `BuildHasher` trait，较为高级，本章不展开。

## 21.7 练习

### 练习 1：员工部门管理

编写一个程序，使用 `HashMap` 管理员工与部门的对应关系。程序应支持以下操作：
- 将员工添加到部门
- 查询某个部门的所有员工
- 查询某个员工所属的部门

使用循环和 `match` 处理用户输入。

### 练习 2：单词出现次数统计

编写一个程序，给定一段文本，统计每个单词出现的次数，结果存储在 `HashMap<String, i32>` 中，最后打印所有单词及其出现次数。

### 练习 3：Entry API 练习

编写一个程序，使用 `entry()` API 确保一个键只能被插入一次。如果键已存在，打印“已存在”；如果不存在，插入并打印“插入成功”。

## 小结

- `HashMap<K, V>` 存储键值对，键同类型、值同类型，不保证顺序
- 需导入 `std::collections::HashMap`
- 使用 `insert()` 插入或替换，`get()` 查询返回 `Option<&V>`
- 使用 `entry().or_insert()` 仅在键不存在时插入，可基于旧值更新
- 值插入后所有权会被移动，插入引用需注意生命周期
- 遍历 `HashMap` 得到 `(&K, &V)` 元组

## 参考

- [The Rust Programming Language - 在 hash map 中存储键值对](https://doc.rust-lang.org/book/ch08-03-hash-maps.html)
- [Rust By Example - HashMap](https://doc.rust-lang.org/rust-by-example/std/hash_map.html)
- [Rust 标准库文档 - HashMap](https://doc.rust-lang.org/std/collections/struct.HashMap.html)
