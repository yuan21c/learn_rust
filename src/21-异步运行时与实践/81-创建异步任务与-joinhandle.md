# 第 81 章：创建异步任务与 JoinHandle

&gt; **本章目标**：掌握 `tokio::spawn` 创建异步任务，理解 `JoinHandle` 的用法，理解异步任务与线程的区别，能编写使用多个异步任务并发处理请求的程序。

Tokio 的异步任务是轻量级的并发执行单元，比操作系统线程更轻（只占用几百字节内存）。

## 81.1 tokio::spawn 创建任务

```rust,playable
use tokio::task::JoinHandle;

#[tokio::main]
async fn main() {
    let handle: JoinHandle<i32> = tokio::spawn(async {
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        42
    });

    let result = handle.await.unwrap();
    println!("任务结果：{}", result);
}
```

### JoinHandle

`JoinHandle<T>` 是任务的句柄：
- `.await`：等待任务完成，获取 `Result<T, JoinError>`
- 如果任务 panic，`.await` 返回 `Err(JoinError)`
- 如果 `JoinHandle` 被丢弃而不 `.await`，任务会被取消

## 81.2 多任务并发

```rust,playable
use tokio::task::JoinHandle;

#[tokio::main]
async fn main() {
    let mut handles = vec![];

    for i in 0..5 {
        let handle = tokio::spawn(async move {
            tokio::time::sleep(tokio::time::Duration::from_millis(50 * i as u64)).await;
            format!("任务 {} 完成", i)
        });
        handles.push(handle);
    }

    for handle in handles {
        let result = handle.await.unwrap();
        println!("{}", result);
    }
}
```

## 81.3 任务取消

```rust,playable
#[tokio::main]
async fn main() {
    let handle = tokio::spawn(async {
        loop {
            println!("运行中...");
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }
    });

    // 丢弃 handle，任务被取消
    drop(handle);
    
    println!("任务已取消");
}
```

## 81.4 练习

### 练习 1：基本任务

编写一个程序，使用 `tokio::spawn` 启动一个异步任务，任务休眠 200 毫秒后打印一条消息，主任务等待并获取结果。

### 练习 2：多任务并发

启动 5 个异步任务，每个任务打印自己的编号并休眠随机时间，使用 `JoinHandle` 等待所有任务完成并收集结果。

## 小结

- `tokio::spawn` 创建独立异步任务，返回 `JoinHandle`
- 异步任务轻量，可在单线程上运行成千上万个
- `spawn` 要求 Future 满足 `Send`
- `JoinHandle::await` 等待任务完成并获取结果
- 丢弃 `JoinHandle` 会取消对应任务

## 参考

- [Tokio 文档 - spawn](https://docs.rs/tokio/latest/tokio/task/fn.spawn.html)
- [Tokio 文档 - JoinHandle](https://docs.rs/tokio/latest/tokio/task/struct.JoinHandle.html)
