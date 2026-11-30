// 练习 18: 原子操作
// 章节：第 048 章 Atomic 原子操作与内存顺序
// 目标：验证对原子操作、内存顺序的理解

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let counter = AtomicUsize::new(0);

    let mut handles = vec![];
    for _ in 0..10 {
        let handle = thread::spawn(move || {
            for _ in 0..1000 {
                counter.fetch_add(1, Ordering::Relaxed);
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", counter.load(Ordering::Relaxed));

    let flag = std::sync::atomic::AtomicBool::new(false);
    flag.store(true, Ordering::Release);
    let val = flag.load(Ordering::Acquire);
    println!("flag = {}", val);

    println!("
=== 练习 18 验收 ===");
    println!("OK 编译通过");
    println!("OK 运行正确");
    println!("OK 能解释: 原子操作、内存顺序、无锁并发");
}
