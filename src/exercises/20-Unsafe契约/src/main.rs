// 练习 20: Unsafe 契约
// 章节：第 050 章 不安全 Rust 五种兵器与 unsafe 块
// 目标：验证对 unsafe、裸指针的理解

fn main() {
    // 任务 1: 裸指针
    let mut num = 5;
    let r1 = &num as *const i32;
    let r2 = &mut num as *mut i32;

    unsafe {
        println!("r1 is: {}", unsafe { *r1 });
        println!("r2 is: {}", unsafe { *r2 });
    }

    // 任务 2: unsafe 块
    unsafe {
        dangerous();
    }

    // 任务 3: 与 C 代码交互
    extern "C" {
        fn abs(input: i32) -> i32;
    }

    unsafe {
        println!("Absolute value of -3 according to C: {}", abs(-3));
    }

    println!("
=== 练习 20 验收 ===");
    println!("OK 编译通过");
    println!("OK 运行正确");
    println!("OK 能解释: unsafe、裸指针、extern C");
}

unsafe fn dangerous() {
    println!("dangerous function");
}
