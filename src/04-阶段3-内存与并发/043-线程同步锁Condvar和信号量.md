# 第 043 章：线程同步——Mutex、Condvar 与信号量

## 学习目标

- 解释数据竞争与互斥访问的关系。
- 使用 Mutex<T> 保护跨线程共享的可变状态。
- 理解 MutexGuard 的作用域、锁释放和 poison 语义。
- 使用 Condvar 等待状态变化，并始终围绕谓词循环检查条件。
- 区分互斥锁、条件变量、计数信号量和 WaitGroup 的职责。

## 1. 为什么需要同步

当多个线程访问同一份数据，且至少一个线程会修改它时，必须建立同步关系，避免数据竞争和不一致状态。

Rust 的类型系统会阻止普通安全代码产生数据竞争，但它不会自动替你决定业务状态何时准备好、线程何时应该等待。这些协作规则需要同步原语表达。

## 2. Mutex<T>：互斥访问

Mutex（mutual exclusion，互斥）确保同一时刻只有一个线程持有内部数据的访问权。调用 lock() 获取锁，成功后返回 MutexGuard<T>。守卫通过 Deref/DerefMut 访问数据，并在守卫销毁时释放锁。

```rust
use std::sync::Mutex;

fn main() {
    let value = Mutex::new(5);

    {
        let mut guard = value.lock().expect("mutex poisoned");
        *guard += 1;
    } // guard 销毁，锁在这里释放

    println!("{:?}", value);
}
```

锁的释放依赖 MutexGuard 的析构，不是依赖变量名或代码注释。若希望尽早释放锁，可以使用独立作用域或显式 drop(guard)。

### 2.1 Arc<Mutex<T>>：跨线程共享可变状态

Arc<T> 通过原子引用计数共享所有权；Mutex<T> 负责保护内部可变数据。两者解决不同问题：

- Arc 让多个线程持有同一个分配的所有权。
- Mutex 保证同一时刻只有一个线程通过锁守卫访问内部数据。

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut value = counter.lock().expect("mutex poisoned");
            *value += 1;
        }));
    }

    for handle in handles {
        handle.join().expect("worker panicked");
    }

    println!("结果：{}", *counter.lock().expect("mutex poisoned"));
}
```

每个线程拿到一个 Arc 克隆，进入线程后获取锁并修改计数器。主线程 join 所有工作线程后再读取结果，因此所有递增操作都已完成。

Mutex<T> 能否在线程间使用取决于 T 的 Send 约束。更精确的 trait 条件会在 Send/Sync 章节说明。

### 2.2 Poison：线程持锁期间 panic

标准库 Mutex 在持锁线程发生 panic 后，通常会被标记为 poisoned。后续 lock() 返回的 LockResult 可能包含 PoisonError，其中仍可取得守卫。

poison 是一种提醒：临界区可能只完成了一部分更新，数据不变量可能已经被破坏。不能不加判断地 unwrap，也不能认为 poison 一定意味着数据损坏。是否恢复取决于程序能否重新验证并修复数据状态。

## 3. 死锁与锁顺序

死锁是多个线程相互等待对方持有的资源，导致所有相关线程都无法继续。

典型情况：
- 线程 A 先持有锁 X，再等待锁 Y。
- 线程 B 先持有锁 Y，再等待锁 X。

常见预防措施：
1. 对多个锁规定全局一致的获取顺序。
2. 缩短持锁时间。
3. 避免在持锁期间调用未知代码或可能重入的回调。
4. 不要在等待外部事件时无必要地持有锁。

不要把“使用 Mutex”本身当作不会死锁的保证。锁的获取顺序和临界区边界仍然需要设计。

## 4. Condvar：等待某个条件成立

条件变量（Condvar）让线程在某个共享状态尚未满足时进入等待。它通常与 Mutex 配合：

- Mutex 保护谓词所依赖的共享状态。
- Condvar 让线程在条件不成立时释放锁并等待。
- 通知线程修改状态后通知等待者。
- 被唤醒的线程重新获得锁，再次检查谓词。

**通知本身不是条件成立的证明。** 线程可能因虚假唤醒而返回，也可能被通知后在重新获得锁之前，状态又被其他线程改变。因此必须循环检查谓词。

### 4.1 完整示例：等待任务就绪

```rust
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

fn main() {
    let state = Arc::new((Mutex::new(false), Condvar::new()));
    let worker_state = Arc::clone(&state);

    let worker = thread::spawn(move || {
        let (lock, condition) = &*worker_state;
        let mut ready = lock.lock().expect("mutex poisoned");

        while !*ready {
            ready = condition.wait(ready).expect("mutex poisoned");
        }

        println!("工作线程：条件已满足");
    });

    let (lock, condition) = &*state;
    {
        let mut ready = lock.lock().expect("mutex poisoned");
        *ready = true;
    } // 先释放 MutexGuard

    condition.notify_one();
    worker.join().expect("worker panicked");
}
```

关键点：
1. ready 是谓词，必须在持有同一把锁时读取和修改。
2. wait(guard) 会原子地释放锁并进入等待；被唤醒后重新获取锁，再返回新的 guard。
3. while 循环重新检查谓词，处理虚假唤醒和状态变化。
4. 示例在修改状态后释放锁，再调用 notify_one。通知通常放在解锁之后可以减少唤醒后立即争锁的情况；通知放在持锁期间也可以，但必须保持谓词更新与等待操作之间的同步正确性。
5. join 必须在 main 函数中、线程句柄仍在作用域内调用。

### 4.2 wait_while

标准库也提供 wait_while，可以把谓词循环交给 API：

```rust
let guard = condition
    .wait_while(guard, |ready| !*ready)
    .expect("mutex poisoned");
```

它仍然需要 MutexGuard，并且仍以谓词为依据；不要把它理解为“收到通知就返回”。

## 5. 信号量（Semaphore）

信号量维护一个计数，表示某类资源当前可获得的许可数量。线程获取许可时计数减少，释放许可时计数增加；没有许可时，获取操作等待。

典型用途：
- 限制同时访问某类资源的任务数量。
- 控制并发请求数。
- 管理固定数量的连接或工作槽位。

信号量与 Mutex 的区别：
- Mutex 的核心是互斥：同一时刻只有一个持有者进入临界区。
- 计数信号量允许最多 N 个持有者同时获得许可。
- 当 N=1 时，信号量可以表现出类似互斥的效果，但其 API 和所有权语义仍不同。

Rust 标准库没有提供通用的 std::sync::Semaphore。异步程序可以使用 Tokio 的 tokio::sync::Semaphore；同步程序可选择合适的第三方库，或在确有需要时基于 Mutex 与 Condvar 实现。

## 6. Semaphore 与 WaitGroup 不是一回事

WaitGroup 用于等待一组任务完成；它不用于限制同时访问资源的数量。

| 原语 | 核心问题 | 典型行为 |
|---|---|---|
| Mutex | 谁能进入临界区？ | 同时只允许一个持有者 |
| Condvar | 什么时候某个状态成立？ | 条件不满足时等待通知并重新检查 |
| Semaphore | 还有多少份许可？ | 最多允许 N 个持有者 |
| WaitGroup | 一组任务是否全部结束？ | 等待任务计数归零 |

不要把 WaitGroup 当成信号量，也不要用 Condvar 的一次通知代替对共享状态的检查。

## 7. 常见设计错误

- **只等待一次**：收到通知后直接继续，忽略虚假唤醒。应使用 while 或 wait_while。
- **不保护谓词**：在锁外读取或修改条件，可能产生丢失唤醒或竞态。谓词状态应由关联 Mutex 保护。
- **把通知当作状态**：通知不保存“条件已满足”的事实；真正的事实在共享谓词中。
- **持锁做慢操作**：长时间持锁会降低并发度，甚至导致死锁。
- **忽略 poison**：应判断临界区 panic 后数据是否仍满足不变量。

## 8. 练习

### 练习 1：共享计数器
使用 Arc<Mutex<usize>> 创建多个工作线程，每个线程执行固定次数的递增。主线程 join 全部线程后验证最终结果。

### 练习 2：Condvar 谓词
实现一个 ready 标志。工作线程在 while !ready 循环中等待；主线程在持锁时更新 ready，再通知工作线程。

### 练习 3：状态与通知
解释为什么即使 notify_one 已经被调用，等待线程醒来后仍然必须重新检查谓词。

### 练习 4：同步原语辨析
为“限制最多 4 个任务同时访问资源”和“等待 4 个任务全部完成”分别选择同步原语，并解释原因。

## 小结

- Mutex 用于互斥访问共享数据，MutexGuard 销毁时释放锁。
- Arc 共享所有权，Mutex 保护可变状态，两者职责不同。
- Mutex poison 提醒临界区 panic 后可能存在不完整状态。
- Condvar 必须与 Mutex 及谓词配合；等待后要重新检查谓词。
- 信号量管理计数许可；WaitGroup 等待任务完成，两者不能混淆。
- 同步原语只能提供机制，正确的锁顺序、状态不变量和临界区设计仍由程序负责。

## 参考

- [The Rust Programming Language：Shared-State Concurrency](https://doc.rust-lang.org/book/ch16-03-shared-state.html)
- [Rust 标准库：Mutex<T>](https://doc.rust-lang.org/std/sync/struct.Mutex.html)
- [Rust 标准库：Condvar](https://doc.rust-lang.org/std/sync/struct.Condvar.html)
- [Tokio：Semaphore](https://docs.rs/tokio/latest/tokio/sync/struct.Semaphore.html)
