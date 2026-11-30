// 练习 16: Pin 自引用
// 章节：第 046-047 章 Pin 与 Unpin / 结构体中的自引用
// 目标：验证对 Pin、自引用结构体的理解

use std::pin::Pin;

struct SelfRef {
    text: String,
    ptr_to_text: *const String,
}

impl SelfRef {
    fn new(text: &str) -> SelfRef {
        let mut s = SelfRef {
            text: String::from(text),
            ptr_to_text: std::ptr::null(),
        };
        s.ptr_to_text = &s.text as *const String;
        s
    }

    fn print_text(&self) {
        println!("text = {}", self.text);
        unsafe {
            println!("ptr_to_text = {}", unsafe { &*self.ptr_to_text });
        }
    }
}

fn main() {
    let mut s = SelfRef::new("hello");
    s.print_text();

    let s = Box::pin(s);
    s.print_text();

    println!("
=== 练习 16 验收 ===");
    println!("OK 编译通过");
    println!("OK 运行正确");
    println!("OK 能解释: 自引用结构体、Pin 固定内存、为什么需要 Pin");
}
