# 第 19 章：用 Vector 存储列表

&gt; **本章目标**：掌握 `Vec<T>` 的创建、元素访问、插入与删除、遍历方式，理解 `Vec` 的堆内存分配与动态扩容机制，能在实际程序中正确选择并使用向量。

`Vec<T>`（向量）是 Rust 标准库中最常用的集合类型，它允许存储同一类型的多个值，且值在内存中连续排列。向量可以动态增长或缩小，数据存储在堆上。

## 19.1 创建向量

### 使用 `Vec::new()` 创建空向量

```rust,playable
fn main() {
    let mut v: Vec<i32> = Vec::new();
    v.push(5);
    v.push(6);
    v.push(7);
    println!("{:?}", v);
}
```

输出：

```
[5, 6, 7]
```

&gt; 注意：使用 `Vec::new()` 时，由于没有任何元素，编译器无法推断 `T` 是什么类型，必须添加类型标注 `Vec<i32>`，或者在后续 `push` 时让编译器推断（但最好显式标注）。

### 使用 `vec!` 宏创建带初始值的向量

```rust,playable
fn main() {
    let v = vec![1, 2, 3];
    println!("{:?}", v);
}
```

输出：

```
[1, 2, 3]
```

`vec!` 宏更简洁，且编译器可以根据初始值推断类型。

## 19.2 读取向量元素

有两种方式读取向量元素：使用下标语法 `&[]` 和使用 `get()` 方法。

### 下标语法

```rust,playable
fn main() {
    let v = vec![1, 2, 3, 4, 5];
    let third: &i32 = &v[2];
    println!("第三个元素是：{}", third);
    
    // let does_not_exist = &v[100]; // 运行时 panic：index out of bounds
}
```

下标语法在索引越界时会**运行时 panic**。

### `get()` 方法

`get()` 返回 `Option<&T>`，索引越界时返回 `None`，不会 panic：

```rust,playable
fn main() {
    let v = vec![1, 2, 3, 4, 5];

    match v.get(2) {
        Some(third) => println!("第三个元素是：{}", third),
        None => println!("没有第三个元素"),
    }

    match v.get(100) {
        Some(_) => println!("有元素"),
        None => println!("索引 100 越界，返回 None"),
    }
}
```

**建议**：当不确定索引是否有效时，优先使用 `get()`；当确定索引在范围内时，可以使用下标语法。

### 借用规则注意

向量的元素访问受借用规则约束：不能在持有不可变引用的同时修改向量：

```rust,playable
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0]; // 不可变借用
    // v.push(6);      // 错误：不能在不可变借用存在时可变借用
    println!("第一个元素是：{}", first);
}
```

这是因为 `push` 可能导致向量重新分配内存，旧的引用会失效。

## 19.3 向量的插入与删除

### 追加元素（push）

```rust,playable
fn main() {
    let mut v = Vec::new();
    v.push(5);
    v.push(6);
    v.push(7);
    println!("{:?}", v);
}
```

### 删除最后一个元素（pop）

```rust,playable
fn main() {
    let mut v = vec![1, 2, 3];
    let last = v.pop(); // 返回 Option<i32>
    println!("弹出：{:?}", last);
    println!("剩余：{:?}", v);
}
```

`pop()` 返回 `Option<T>`，如果向量为空则返回 `None`。

### 插入与删除指定位置

`insert()` 和 `remove()` 可以在指定位置插入或删除元素，但需要移动后续元素，性能开销较大：

```rust,playable
fn main() {
    let mut v = vec![1, 2, 3, 4];
    v.insert(2, 99); // 在索引 2 处插入 99
    println!("插入后：{:?}", v);
    
    v.remove(2); // 删除索引 2 的元素
    println!("删除后：{:?}", v);
}
```

输出：

```
插入后：[1, 2, 99, 3, 4]
删除后：[1, 2, 3, 4]
```

## 19.4 遍历向量

### 不可变引用遍历

```rust,playable
fn main() {
    let v = vec![100, 32, 57];
    for i in &v {
        println!("{}", i);
    }
}
```

### 可变引用遍历（修改每个元素）

```rust,playable
fn main() {
    let mut v = vec![100, 32, 57];
    for i in &mut v {
        *i += 50;
    }
    println!("{:?}", v);
}
```

输出：

```
[150, 82, 107]
```

注意：通过可变引用修改元素时，需要使用解引用运算符 `*`。

## 19.5 向量的内存模型

向量的数据存储在**堆**上。向量本身是一个结构体，包含三个字段：
- 指向堆上数据的指针
- 当前元素数量（length）
- 已分配的容量（capacity）

当向量的元素数量超过当前容量时，Rust 会重新分配一块更大的内存，并将旧数据复制过去。这种动态扩容使向量可以灵活增长，但频繁的扩容会有性能开销。

如果知道向量大约需要多大，可以使用 `with_capacity()` 预分配容量，减少重新分配：

```rust,playable
fn main() {
    let mut v = Vec::with_capacity(100);
    // 最多可存储 100 个元素而无需重新分配
}
```

## 19.6 只能存储同一种类型

向量中的所有元素必须是相同类型。如果需要存储不同类型的元素，可以使用枚举或 trait 对象：

```rust,playable
enum SpreadsheetCell {
    Int(i32),
    Float(f64),
    Text(String),
}

fn main() {
    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];
}
```

这在第 28 章（攻克编译错误）和第 60 章（高级类型）会进一步展开。

## 19.7 练习

### 练习 1：列表交互

编写一个程序，向用户展示一个菜单，允许用户向向量中添加员工姓名、查看所有员工、或退出程序。使用循环和 `match` 处理用户输入。

### 练习 2：计算中位数

编写一个函数，给定一个整数向量，返回其中位数。需要先对向量排序（使用 `sort()` 方法），再根据长度奇偶计算中位数。

### 练习 3：字符串向量连接

编写一个程序，创建一个存储字符串的向量，将所有字符串连接成一个长字符串，中间用空格分隔，然后打印。

## 小结

- `Vec<T>` 是可动态增长的向量，存储在堆上，所有元素必须同类型
- 使用 `Vec::new()` 创建空向量（需类型标注），或使用 `vec![...]` 宏创建带初始值的向量
- 下标语法 `v[i]` 越界会 panic，`v.get(i)` 越界返回 `None`，推荐优先使用 `get()`
- 不可变借用存在时不能修改向量（借用规则）
- 使用 `push()`、`pop()`、`insert()`、`remove()` 修改向量
- 遍历向量可使用 `for i in &v` 或 `for i in &mut v`
- 预先知道大小时可用 `Vec::with_capacity()` 减少重新分配

## 参考

- [The Rust Programming Language - 使用 vector 存储列表](https://doc.rust-lang.org/book/ch08-01-vectors.html)
- [Rust By Example - Vec](https://doc.rust-lang.org/rust-by-example/std/vec.html)
- [Rust 标准库文档 - Vec](https://doc.rust-lang.org/std/vec/struct.Vec.html)
