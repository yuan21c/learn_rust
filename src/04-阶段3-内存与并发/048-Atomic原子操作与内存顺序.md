# 第 048 章：Atomic——原子操作与内存顺序

## 学习目标

- 理解原子操作与普通读写的区别。
- 使用 AtomicBool、AtomicUsize 等原子类型实现共享状态。
- 准确解释 Relaxed、Acquire、Release、AcqRel 和 SeqCst 的保证。
- 区分“某个变量的原子性”与“线程之间普通内存访问的同步”。
- 根据问题选择原子操作或 Mutex，而不是单纯追求无锁代码。

## 1. 什么是原子操作

多个线程并发读写同一普通变量，若至少一个访问是写入且没有同步，就可能形成数据竞争。原子类型提供不可分割的读改写操作，使多个线程可以安全地访问同一个原子变量。

原子性只说明某个原子操作不会被其他线程观察为“做了一半”。它不自动意味着：
- 其他普通变量也受到保护；
- 一组多个原子操作构成一个不可分割事务；
- 任意内存顺序都能建立线程间的数据发布关系。

## 2. 原子计数器

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..100 {
                counter.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("结果：{}", counter.load(Ordering::Relaxed));
}
```

每次 fetch_add 都是原子读改写操作，返回修改前的值。这里计数器只用于累计数量，线程不依赖它来发布其他普通数据，因此 Relaxed 足够。

## 3. Ordering：原子操作的排序保证

Ordering 描述原子操作与其他内存访问之间的排序约束。它不是一个简单的“安全等级”，也不能只按强弱表格来替代对程序关系的分析。

### 3.1 Relaxed

Relaxed 只保证该原子变量上的操作具有原子性和单一修改顺序，不通过它建立与其他普通内存访问之间的 synchronizes-with 关系。

适合独立统计计数、采样次数等不承担同步职责的状态。

### 3.2 Release 与 Acquire

Release 通常用于发布端的原子写入或读改写操作；Acquire 通常用于接收端的原子读取或读改写操作。

当 Acquire 操作读取到 Release 操作写入的值（或符合规则的 release sequence 中的值）时，两者可以建立 synchronizes-with 关系。由此，Release 之前的操作 happens-before Acquire 之后的操作。

概念示意（仅表达线程间顺序，不是可直接编译的 Rust 程序）：

```text
线程 A（发布者）              线程 B（接收者）

写入普通数据 payload
flag.store(true, Release)  →  flag.load(Acquire) 读到 true
                              读取普通数据 payload
```

正确建立上述同步关系后，线程 B 对 payload 的读取才能观察到线程 A 在发布前完成的写入。实际 Rust 程序还必须通过合法的共享内存封装保证 payload 的访问本身符合类型和别名规则；不能仅凭一个原子标志就对任意普通变量进行并发读写。

Acquire/Release 不要求所有线程对所有原子操作都看到一个全局统一顺序。它建立的是由匹配的发布与获取操作形成的同步关系。

### 3.3 AcqRel

AcqRel 同时提供 Acquire 与 Release 语义，主要用于读改写操作，例如 fetch_add、swap 或成功的 compare_exchange。

它适用于一次操作既要接收此前发布的信息，又要向后续线程发布信息的场景。单纯 load 不能使用 AcqRel；store 也不能使用 AcqRel。

### 3.4 SeqCst

SeqCst（Sequentially Consistent，顺序一致性）在相应 Acquire/Release 保证之外，为所有 SeqCst 原子操作建立一个全局一致的总顺序，并要求该顺序与各线程的 happens-before 关系一致。

它通常更容易推理，但不代表它在所有程序和硬件上都必然显著更慢。是否产生额外成本取决于目标平台和编译器。

## 4. Ordering 选择示例

| 场景 | 常见选择 | 原因 |
|---|---|---|
| 独立统计计数 | Relaxed | 只需要计数本身原子更新 |
| 发布初始化完成标志 | 发布端 Release、接收端 Acquire | 建立前后操作的同步关系 |
| 读改写同时接收并发布状态 | AcqRel | 同时需要获取和释放语义 |
| 需要所有 SeqCst 操作的全局总顺序 | SeqCst | 提供顺序一致性保证 |

不要把“锁实现、无锁结构一律用 AcqRel”当作通用规则。无锁算法的正确内存序取决于具体算法证明；错误选择可能导致跨线程可见性问题。

## 5. compare_exchange：比较并交换

compare_exchange(expected, new, success, failure) 会原子地比较当前值：
- 若当前值等于 expected，则写入 new，并使用 success 顺序；
- 否则不写入，返回实际值，并使用 failure 顺序。

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

fn main() {
    let state = AtomicUsize::new(0);

    let first = state.compare_exchange(
        0,
        1,
        Ordering::AcqRel,
        Ordering::Acquire,
    );
    assert_eq!(first, Ok(0));

    let second = state.compare_exchange(
        0,
        2,
        Ordering::AcqRel,
        Ordering::Acquire,
    );
    assert_eq!(second, Err(1));
}
```

failure 顺序不能使用 Release 或 AcqRel，因为失败时没有执行写入。compare_exchange_weak 还允许在值看似匹配时偶发失败，常见于循环重试场景。

## 6. 原子类型与 Mutex

| 特性 | 原子类型 | Mutex |
|---|---|---|
| 保护对象 | 单个原子值及其内存顺序关系 | 临界区内的任意受保护数据 |
| 操作 | 原子 load/store/读改写 | 获取锁后访问数据 |
| 等待方式 | 具体操作可能重试或由算法安排等待 | lock 可能阻塞 |
| 正确性难度 | 内存序和算法证明较复杂 | 通常更容易推理 |
| 适用场景 | 标志、计数器、经证明的无锁算法 | 复杂共享状态和多字段不变量 |

原子类型并不自动等于“无锁”。具体操作是否 lock-free 可能受目标平台影响；即使底层操作 lock-free，围绕它构建的算法也未必无锁或无饥饿。

当需要同时维护多个字段的不变量时，Mutex 往往比一组原子变量更清晰、更安全。

## 7. 常见错误

- 用 Relaxed 标志发布普通数据，却没有其他同步关系。
- 认为一个原子变量可以让相邻普通变量自动线程安全。
- 将多个独立原子操作误认为一个整体事务。
- 在 compare_exchange 失败顺序中使用 Release/AcqRel。
- 为了“更快”而随意降低内存顺序，却没有算法层面的正确性证明。
- 把 SeqCst 的全局顺序误解成所有普通内存访问都自动同步。

## 8. 练习

### 练习 1：原子计数器
使用 AtomicUsize 和 Relaxed 创建多线程计数器。说明为什么 join 全部线程后读取最终计数时，不需要用该计数器发布其他数据。

### 练习 2：比较并交换
使用 compare_exchange 实现从状态 0 转换到状态 1 的一次性状态更新，并分别验证成功和失败结果。

### 练习 3：发布与获取
画出一个发布线程和一个接收线程的顺序图，标出 Release、Acquire、happens-before 关系。说明为什么 Acquire 必须读取到对应 Release 发布的值或 release sequence 中的值。

### 练习 4：选择同步原语
为“统计请求数量”和“同时更新余额与交易记录”分别选择原子类型或 Mutex，并说明原因。

## 小结

- 原子操作保证原子变量上的操作不可分割，但不自动保护其他普通数据。
- Relaxed 提供原子性，不建立跨线程发布/获取同步关系。
- Release/Acquire 在满足读值关系时建立 synchronizes-with 和 happens-before。
- AcqRel 用于同时需要获取和释放语义的读改写操作。
- SeqCst 为 SeqCst 原子操作提供全局一致总顺序。
- 正确内存序依赖具体算法；复杂共享状态通常优先考虑 Mutex。

## 参考

- [Rust 标准库：Atomic types](https://doc.rust-lang.org/std/sync/atomic/)
- [Rust 标准库：Ordering](https://doc.rust-lang.org/std/sync/atomic/enum.Ordering.html)
- [The Rustonomicon：Atomics](https://doc.rust-lang.org/nomicon/atomics.html)
