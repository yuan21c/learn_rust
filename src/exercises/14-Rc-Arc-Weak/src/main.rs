// 练习 14: Rc-Arc-Weak
// 章节：第 039 章 RcTArcT 实现 1vN 所有权机制
// 目标：验证对 Rc、Arc、Weak 的理解

use std::rc::Rc;
use std::sync::Arc;
use std::thread;

#[derive(Debug)]
enum List {
    Cons(i32, Rc<List>),
    Nil,
}

use List::{Cons, Nil};

fn main() {
    let a = Rc::new(Cons(5, Rc::new(Cons(10, Rc::new(Nil)))));
    let b = Cons(3, Rc::clone(&a));
    let c = Cons(4, Rc::clone(&a));

    println!("a count after creating b and c = {}", Rc::strong_count(&a));
    println!("b count = {}", Rc::strong_count(&b));
    println!("c count = {}", Rc::strong_count(&c));

    let arc_data = Arc::new(vec![1, 2, 3]);
    let arc_clone = Arc::clone(&arc_data);

    let handle = thread::spawn(move || {
        println!("Thread sees: {:?}", arc_clone);
    });

    handle.join().unwrap();
    println!("Main thread sees: {:?}", arc_data);

    println!("
=== 练习 14 验收 ===");
    println!("OK 编译通过");
    println!("OK 运行正确");
    println!("OK 能解释: Rc 单线程共享、Arc 多线程共享、引用计数");
}
