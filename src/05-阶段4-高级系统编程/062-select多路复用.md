# 第 062 章：select 多路复用

## 学习目标

- 使用 Tokio 的 `tokio::select!` 等待多个 Future。
- 理解分支竞争、随机优先级和 biased 模式。
- 理解未获选 Future 被 drop 的取消语义。
- 识别取消安全与非取消安全操作。
- 区分被 select! 轮询的 Future 与通过 spawn 启动的独立任务。

## 1. select! 的工作方式

`tokio::select!` 并发轮询多个分支，直到其中一个分支匹配并完成，然后执行对应 handler。未获选分支的 Future 会被 drop。

```rust
#[tokio::main]
async fn main() {
    tokio::select! {
        value = async {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            "first"
        } => println!("{value}"),
        _ = tokio::time::sleep(std::time::Duration::from_secs(1)) => {
            println!("timeout");
        }
    }
}
```

分支表达式会先被求值为 Future，然后由 select! 轮询；它不是按文本顺序依次执行完整分支。默认情况下，Tokio 会随机选择分支轮询顺序以帮助公平性。使用 `biased;` 可以按源码顺序轮询，但公平性责任由程序员承担。

## 2. 超时

```rust
use std::time::Duration;

#[tokio::main]
async fn main() {
    tokio::select! {
        result = slow_operation() => println!("result: {result}"),
        _ = tokio::time::sleep(Duration::from_millis(100)) => {
            println!("timed out");
        }
    }
}

async fn slow_operation() -> &'static str {
    tokio::time::sleep(Duration::from_secs(5)).await;
    "completed"
}
```

超时分支获胜后，slow_operation() 对应的 Future 会被 drop。若该操作已产生外部副作用，drop 不会自动撤销副作用。

## 3. 取消安全

取消安全指：Future 被 drop 后，如果调用者重新创建并再次等待该操作，不会丢失或重复消费不应丢失的进度。它是具体 API 的性质，不是所有 Future 自动具备的性质。

Tokio 文档中常见的例子：
- `mpsc::Receiver::recv()` 是取消安全的；若其他分支获胜，消息不会因此被 recv 消费后丢失。
- `AsyncReadExt::read()` 是取消安全的。
- `read_exact()`、`read_to_end()` 等操作不应被假定为取消安全；取消时可能已经消费部分输入。

对于非取消安全操作，可将 Future 放在循环外固定并复用，或使用协议层序号/缓冲区等方式显式保存进度。具体方案取决于操作语义。

## 4. select! 中的 spawned task

select! 取消的是它直接持有的分支 Future。若分支只是等待一个 JoinHandle，drop 这个 JoinHandle 通常会分离任务，而不是取消已 spawn 的任务。

若确实要取消 spawned task，应保留 JoinHandle 并调用 abort()，或使用 CancellationToken 等显式取消机制。

```rust
use std::time::Duration;

#[tokio::main]
async fn main() {
    let mut handle = tokio::spawn(async {
        loop {
            tokio::time::sleep(Duration::from_millis(100)).await;
            println!("background task");
        }
    });

    if tokio::time::timeout(Duration::from_millis(350), &mut handle)
        .await
        .is_err()
    {
        handle.abort();
        let _ = handle.await;
        println!("task cancelled");
    }
}
```

这里 timeout 等待的是 JoinHandle 的可变引用。超时后句柄仍可用，因此可以调用 abort，再 await 以观察任务取消结果。

## 5. 循环处理多个事件源

```rust
use tokio::sync::mpsc;
use tokio::time::{self, Duration};

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<String>(8);
    tokio::spawn(async move {
        let _ = tx.send("hello".to_owned()).await;
    });

    let mut interval = time::interval(Duration::from_secs(1));

    loop {
        tokio::select! {
            message = rx.recv() => match message {
                Some(message) => println!("message: {message}"),
                None => break,
            },
            _ = interval.tick() => println!("tick"),
        }
    }
}
```

若分支有条件禁用，应使用分支前的条件表达式；当所有分支均被禁用时，else 分支可以结束循环。实际应用还要处理通道关闭，否则定时器分支可能让循环一直运行。

## 6. 不存在的 tokio::try_select!

Tokio 提供的是 `tokio::select!`，没有 `tokio::try_select!` 宏。若多个分支返回 Result，可以在获选分支中使用 ? 或显式匹配：

```rust
async fn run() -> Result<(), Box<dyn std::error::Error>> {
    tokio::select! {
        result = operation_a() => {
            let value = result?;
            println!("A: {value}");
        }
        result = operation_b() => {
            let value = result?;
            println!("B: {value}");
        }
    }
    Ok(())
}
```

这里的 ? 只传播获选分支的错误；其他分支 Future 会被 drop。若需要等待所有操作并在任意一个失败时整体失败，应考虑 `tokio::try_join!`，它与竞速选择的语义不同。

## 7. 常见误区

| 误区 | 正确理解 |
|---|---|
| select! 等待所有分支 | 只等待一个获选分支完成 |
| 其他分支永远停止 | 直接持有的 Future 被 drop；spawn 的任务可能继续 |
| drop JoinHandle 会取消任务 | drop 通常分离任务；abort 才请求取消 |
| 所有 Future 都取消安全 | 取消安全取决于具体 API |
| try_select! 是 Tokio 宏 | Tokio 没有这个宏 |

## 8. 练习

1. 用 select! 实现 500ms 超时。
2. 比较 recv() 与 read_exact() 在取消后重试时的行为。
3. 启动一个 spawned task，在超时后 abort 并 await。
4. 用 select! 处理消息通道与定时器，并正确处理通道关闭。
5. 解释 select! 与 try_join! 的区别。

## 小结

select! 竞争多个 Future，获选分支完成后其他分支 Future 被 drop。取消安全由具体操作决定。drop JoinHandle 不等于取消 spawned task；Tokio 没有 tokio::try_select!，多个 Result 分支应在真实的 select! 分支中处理错误。
