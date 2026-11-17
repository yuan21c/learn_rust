# 第 82 章：异步通道 mpsc 与 broadcast

&gt; **本章目标**：掌握 Tokio 异步通道的使用，理解 `tokio::sync::mpsc` 和 `tokio::sync::broadcast` 的区别，能编写使用异步通道进行任务间通信的程序。

Tokio 提供了异步通道，用于异步任务间的消息传递。

## 82.1 mpsc 通道（多生产者单消费者）

```rust,playable
use tokio::sync::mpsc;
use tokio::task;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<String>(32);

    let tx1 = tx.clone();
    task::spawn(async move {
        tx1.send("来自任务 1".to_string()).await.unwrap();
    });

    let tx2 = tx.clone();
    task::spawn(async move {
        tx2.send("来自任务 2".to_string()).await.unwrap();
    });

    drop(tx); // 丢弃原始发送端

    while let Some(msg) = rx.recv().await {
        println!("收到：{}", msg);
    }
}
```

## 82.2 broadcast 通道（多生产者多消费者）

```rust,playable
use tokio::sync::broadcast;
use tokio::task;

#[tokio::main]
async fn main() {
    let (tx, mut rx1) = broadcast::channel::<String>(32);
    let rx2 = tx.subscribe();

    task::spawn(async move {
        tx.send("消息 1".to_string()).unwrap();
    });

    task::spawn(async move {
        tx.send("消息 2".to_string()).unwrap();
    });

    // 两个接收者都能收到消息
    async {
        let msg = rx1.recv().await.unwrap();
        println!("接收者 1：{}", msg);
    }.await;

    async {
        let msg = rx2.recv().await.unwrap();
        println!("接收者 2：{}", msg);
    }.await;
}
```

## 82.3 mpsc vs broadcast

| 特性 | mpsc | broadcast |
|------|------|-----------|
| 消费者数量 | 1 | 多个 |
| 消息复制 | 否 | 是（每个接收者独立） |
| 消息丢失 | 不会 | 可能（缓冲区满时） |
| 适用场景 | 任务队列 | 发布-订阅 |

## 82.4 练习

### 练习 1：mpsc 基础

编写一个程序，使用 `mpsc` 通道在两个异步任务间传递消息。

### 练习 2：broadcast 广播

编写一个程序，使用 `broadcast` 通道向多个接收者广播消息。

## 小结

- `mpsc` 适合多生产者单消费者场景
- `broadcast` 适合多生产者多消费者场景
- 所有通道操作都是异步的，不会阻塞线程

## 参考

- [Tokio 文档 - mpsc](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html)
- [Tokio 文档 - broadcast](https://docs.rs/tokio/latest/tokio/sync/broadcast/index.html)
