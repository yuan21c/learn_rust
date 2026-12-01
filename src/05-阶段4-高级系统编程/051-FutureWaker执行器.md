# 第 051 章：Future、Waker 与执行器
## 本章定位

本章从底层机制解释 Future 如何被轮询、如何通过 Waker 通知执行器，以及执行器和运行时各自承担什么职责。它回答的是“异步任务如何获得进展”，而不是先教会读者如何编写日常 async 应用。

如果需要先了解异步模型解决的问题，可结合[第 053 章：异步编程简介](053-异步编程简介为何需要异步.md)阅读；async/await 的语法入口见[第 052 章](052-asyncawait入门.md)，状态机与 Pin 的进一步内容见[第 054 章](054-深入async.md)。


## 学习目标

- 理解 Future 的惰性与轮询模型。
- 说明 Poll、Context 和 Waker 各自的职责。
- 理解 Pending 必须伴随唤醒通知的协作约定。
- 区分 Future、异步任务、执行器和操作系统线程。
- 理解 Pin 为 !Unpin Future 提供的地址稳定保证。

## 1. 为什么需要 Future、Waker 和执行器

阻塞 I/O 会让当前线程等待结果；回调可以避免阻塞，却容易把控制流拆散。Rust 的 Future 抽象把“尚未完成的计算”表示为一个可轮询对象，执行器负责驱动它，事件源通过 Waker 通知执行器何时值得再次轮询。

这几个概念不是同一层：

| 概念 | 职责 |
|---|---|
| Future | 表示一个可能尚未完成的计算 |
| poll | 推进 Future；返回 Ready 或 Pending |
| Waker | 通知执行器：这个 Future 可能取得进展了 |
| Executor | 调度并轮询它管理的任务 |
| Runtime | 通常还管理 I/O 驱动、定时器、任务调度等设施 |
| Task | 运行时管理的 Future 执行单元 |

## 2. Future 与 Poll

标准库 Future 的核心接口：

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub trait Future {
    type Output;

    fn poll(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Self::Output>;
}
```

- `Poll::Ready(value)`：计算完成，结果为 value。完成后的 Future 不应再被轮询。
- `Poll::Pending`：当前无法完成。Future 应确保在未来可能取得进展时，已注册或安排了相应 Waker。
- `poll` 不应长时间阻塞；否则会阻塞执行器所在的线程，影响同一线程上的其他任务。

Future 是惰性的：调用 async 函数或创建 async 块会得到 Future，不代表函数体已经完整执行。执行器轮询它时，代码才会推进到完成或遇到尚未就绪的 await。

## 3. Context 与 Waker

Future 在 poll 中通过 Context 取得当前任务的 Waker：

```rust
use std::task::{Context, Poll};

fn poll_example(
    cx: &mut Context<'_>,
) -> Poll<()> {
    let waker = cx.waker();
    // 将 waker.clone() 注册到 I/O、定时器或其他事件源。
    let _registered_waker = waker.clone();

    Poll::Pending
}
```

典型协作过程：

1. 执行器调用 Future::poll。
2. Future 发现 I/O 或定时器尚未就绪。
3. Future 将当前 Waker 注册给对应事件源，然后返回 Pending。
4. 事件源就绪后调用 wake()。
5. 执行器收到通知，将任务重新安排轮询。
6. 下一次 poll 检查状态并返回 Pending 或 Ready。

Waker 不是“直接执行 Future”的按钮；它是唤醒/调度通知。调用 wake 不保证 Future 会立即运行，也不保证在哪个线程运行。

## 4. 教学示例：一个可被唤醒的定时器 Future

下面示例用后台线程模拟定时器事件源。它只在首次 poll 时启动线程，并在状态中保存最新 Waker，避免每次 poll 都创建一个线程。

```rust
use std::{
    future::Future,
    pin::Pin,
    sync::{Arc, Mutex},
    task::{Context, Poll, Waker},
    thread,
    time::Duration,
};

struct SharedState {
    completed: bool,
    started: bool,
    waker: Option<Waker>,
}

struct TimerFuture {
    shared: Arc<Mutex<SharedState>>,
    duration: Duration,
}

impl TimerFuture {
    fn new(duration: Duration) -> Self {
        Self {
            shared: Arc::new(Mutex::new(SharedState {
                completed: false,
                started: false,
                waker: None,
            })),
            duration,
        }
    }
}

impl Future for TimerFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        // TimerFuture 没有自引用字段，因此当前类型实现 Unpin。
        let this = self.get_mut();
        let mut state = this.shared.lock().expect("timer state poisoned");

        if state.completed {
            return Poll::Ready(());
        }

        // 保存本次 poll 的 Waker；执行器可能在两次 poll 之间变化。
        state.waker = Some(cx.waker().clone());

        if !state.started {
            state.started = true;
            let shared = Arc::clone(&this.shared);
            let duration = this.duration;
            drop(state);

            thread::spawn(move || {
                thread::sleep(duration);

                let waker = {
                    let mut state = shared.lock().expect("timer state poisoned");
                    state.completed = true;
                    state.waker.take()
                };

                if let Some(waker) = waker {
                    waker.wake();
                }
            });
        }

        Poll::Pending
    }
}
```

这里的后台线程只是模拟定时器驱动，不是生产级运行时实现。真实运行时会将 I/O 和定时器注册到平台事件机制中。该示例也刻意保持简单，没有处理线程创建失败或运行时关闭等生产问题。

## 5. Pin 在这里做什么

Future::poll 接收 Pin<&mut Self>，是因为某些 Future 在被轮询后可能包含自引用状态；若这类值被移动，自引用就可能失效。

Pin 的核心保证是：对于 !Unpin 类型，安全代码不能随意移动被 Pin 固定的值。它不意味着：
- 所有 Future 都是 !Unpin；
- 每个 Future 都一定含有自引用；
- Pin 会自动修复错误的指针或生命周期；
- tokio::spawn 的 Send 约束来自 Pin。

本例 TimerFuture 没有自引用字段，因此是 Unpin；get_mut() 可以安全使用。

## 6. 组合 Future 与运行时

Future 可以组合，但组合器通常来自生态 crate，例如 futures：

```rust
use futures::future::{join, try_join};

async fn combine() {
    let (left, right) = join(async { 1 }, async { 2 }).await;
    println!("{left} + {right}");
}
```

`join` 同时驱动两个 Future 并等待它们都完成；竞速选择可使用 futures 的 select 组合器，或 Tokio 的 `tokio::select!`。具体 API 取决于使用的 crate，不要把这些组合器误认为标准库 Future trait 的方法。

## 7. 为什么通常使用 Tokio 等运行时

手写执行器还需要处理任务队列、Waker 唤醒、并发访问、任务完成与 panic、I/O 事件注册、定时器和关闭流程。一个仅仅循环调用 poll 的示意代码，并不是可用的执行器。

实际应用通常使用 Tokio 等运行时：

```rust
#[tokio::main]
async fn main() {
    let timer = tokio::time::sleep(std::time::Duration::from_millis(100));
    timer.await;
    println!("timer completed");
}
```

## 8. 常见误区

- Future 创建后会自动运行：错误，必须由执行器或其他 Future 驱动。
- Pending 表示执行器会不停忙轮询：错误，Future 应注册 Waker 以便事件就绪后唤醒。
- wake() 会立即执行 Future：错误，它只通知执行器安排后续轮询。
- Pin 让所有 Future 永远不能移动：错误，关键在于 !Unpin 类型被固定后的保证。
- async 等同于新线程：错误，任务由运行时调度，通常不是每个 Future 一个 OS 线程。

## 9. 练习

1. 画出一次 Future 从 poll、Pending、wake 到再次 poll 的时序图。
2. 为定时器示例增加状态日志，观察首次 poll 与后续 poll 的区别。
3. 解释为什么 Waker 必须在事件源完成时被调用，而不是在 Future 返回 Pending 后立刻调用。
4. 比较 Future、Task、Executor、Runtime 和 OS thread 的职责。

## 小结

Future 表示计算，poll 推进计算，Pending 表示暂时无法完成，Waker 通知执行器重新调度。执行器负责轮询，运行时通常还管理 I/O 和定时器。Pin 为 !Unpin Future 的地址稳定提供类型级保证。
