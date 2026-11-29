# 第 93 章：CPU 缓存性能优化

> **本章目标**：理解 CPU 缓存层级，掌握缓存行、缓存命中率概念，理解缓存友好的数据布局，能编写缓存友好的代码提升性能。

CPU 缓存是弥补 CPU 与内存速度差异的关键。理解缓存工作原理并编写缓存友好的代码，可以显著提升程序性能。

## 120.1 缓存层级

现代 CPU 通常有多级缓存：

| 缓存级别 | 容量 | 访问延迟 | 说明 |
|---------|------|---------|------|
| L1 | 32-64 KB | ~1 ns | 每个核心独享，最快 |
| L2 | 256 KB - 1 MB | ~3-10 ns | 每个核心独享 |
| L3 | 8-64 MB | ~10-40 ns | 多个核心共享 |
| 内存 | GB 级 | ~60-100 ns | 主内存，最慢 |

## 120.2 缓存命中率

缓存命中率（Cache Hit Rate）是指从缓存中获取数据的次数占总访问次数的比例。命中率越高，性能越好。

## 120.3 缓存友好的数据布局

### 数组 vs 链表

数组元素在内存中连续存放，遍历时可以充分利用缓存行预取：

```rust,playable
fn sum_array(arr: &[i32]) -> i32 {
    let mut sum = 0;
    for i in 0..arr.len() {
        sum += arr[i]; // 顺序访问，缓存友好
    }
    sum
}
```

链表节点在内存中可能分散，遍历时每个节点都可能导致缓存未命中：

```rust
struct Node {
    value: i32,
    next: Option<Box<Node>>,
}
```

## 120.4 结构体拆分（Structure Splitting）

如果结构体中某些字段访问频率高、某些字段访问频率低，可以将高频访问字段分离到单独的结构体中，提高缓存利用率：

```rust,playable
// 不推荐：所有字段都放在一起，访问热点字段时也会加载冷字段
struct User {
    id: u64,
    name: String,
    email: String,
    last_login: u64, // 经常访问
    created_at: u64,  // 很少访问
    updated_at: u64,  // 很少访问
}

// 推荐：将高频访问字段分离
struct User {
    id: u64,
    name: String,
    email: String,
    meta: UserMeta, // 低频访问字段分离
}

struct UserMeta {
    last_login: u64,
    created_at: u64,
    updated_at: u64,
}
```

## 120.5 练习

### 练习 1：数组遍历

编写一个程序，比较按行遍历和按列遍历二维数组的性能差异。

### 练习 2：结构体布局优化

编写两个结构体，字段顺序不同，比较访问性能差异。

### 练习 3：缓存行填充

编写一个多线程程序，比较使用和不使用缓存行填充的性能差异。

## 小结

- CPU 缓存有多级（L1、L2、L3），越靠近 CPU 越快
- 顺序访问数组可以利用缓存行预取
- 结构体字段布局影响缓存利用率
- 缓存行伪共享会导致多线程性能下降
- 将高频访问字段分离可以提高缓存利用率

## 参考

- [What Every Programmer Should Know About Memory](https://people.freebsd.org/~lstewart/articles/cpumemory.pdf)
- [Rust 性能书 - 内存布局](https://nnethercote.github.io/perf-book/layout.html)
