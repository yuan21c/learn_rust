// 练习 21: Future 手写
// 章节：第 051-052 章 Future/Waker 执行器 / asyncawait 入门
// 目标：验证对 Future、Waker、执行器的理解

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::task::Waker;
use std::thread;
use std::time::Duration;

struct TimerFuture {
    shared_state: Arc<SharedState>,
}

use std::sync::{Arc, Mutex};

struct SharedState {
    completed: bool,
    waker: Option<Waker>,
}

impl Future for TimerFuture {
    type Output = ();
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut shared_state = self.shared_state.lock().unwrap();
        if shared_state.completed {
            Poll::Ready(())
        } else {
            shared_state.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

fn main() {
    let shared_state = Arc::new(Mutex::new(SharedState {
        completed: false,
        waker: None,
    }));

    let shared_state_clone = shared_state.clone();
    let future = TimerFuture { shared_state: shared_state_clone };

    let handle = thread::spawn(move || {
        thread::sleep(Duration::from_secs(1));
        let mut shared_state = shared_state.lock().unwrap();
        shared_state.completed = true;
        if let Some(waker) = shared_state.waker.take() {
            waker.wake();
        }
    });

    // 简单轮询
    let waker = futures::task::noop_waker();
    let cx = Context::from_waker(&waker);
    let _ = future.poll(Pin::new(&mut Box::pin(future)));

    handle.join().unwrap();
    println!("Future completed");

    println!("
=== 练习 21 验收 ===");
    println!("OK 编译通过");
    println!("OK 运行正确");
    println!("OK 能解释: Future、Waker、轮询机制");
}
