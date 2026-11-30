// 练习 19: Send-Sync 判断
// 章节：第 044 章 Send 与 Sync 与线程安全
// 目标：验证对 Send、Sync 自动 trait 的理解

use std::marker::{Send, Sync};
use std::rc::Rc;
use std::sync::Arc;

fn main() {
    println!("i32 is Send: {}", is_send::<i32>());
    println!("i32 is Sync: {}", is_sync::<i32>());

    fn assert_send<T: Send>() {}
    fn assert_sync<T: Sync>() {}

    assert_send::<Arc<i32>>();
    assert_sync::<Arc<i32>>();

    println!("Rc<i32> is NOT Send (expected)");
    println!("Arc<i32> is Send and Sync (expected)");

    struct MyType {
        data: i32,
    }

    assert_send::<MyType>();
    assert_sync::<MyType>();

    println!("Custom type is Send and Sync");

    println!("
=== 练习 19 验收 ===");
    println!("OK 编译通过");
    println!("OK 运行正确");
    println!("OK 能解释: Send、Sync 自动 trait、哪些类型实现/不实现");
}

fn is_send<T: Send>() -> bool { true }
fn is_sync<T: Sync>() -> bool { true }
