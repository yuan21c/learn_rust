use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::thread;
use std::time::{Duration, Instant};

struct TimerFuture {
    start_time: Instant,
    duration: Duration,
}

impl TimerFuture {
    fn new(duration: Duration) -> Self {
        TimerFuture {
            start_time: Instant::now(),
            duration,
        }
    }
}

impl Future for TimerFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if Instant::now() >= self.start_time + self.duration {
            Poll::Ready(())
        } else {
            let waker = cx.waker().clone();
            let duration = self.duration;
            let _start_time = self.start_time;
            thread::spawn(move || {
                thread::sleep(duration);
                waker.wake();
            });
            Poll::Pending
        }
    }
}

fn main() {
    let _future = TimerFuture::new(Duration::from_millis(100));
    println!("TimerFuture created successfully");
}
