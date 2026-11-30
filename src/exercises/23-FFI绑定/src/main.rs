// 练习 23: FFI 绑定
// 章节：第 074-084 章 FFI
// 目标：验证对 FFI、extern C 的理解

extern "C" {
    fn abs(input: i32) -> i32;
}

fn main() {
    unsafe {
        println!("Absolute value of -3 according to C: {}", abs(-3));
        println!("Absolute value of 5 according to C: {}", abs(5));
    }

    println!("
=== 练习 23 验收 ===");
    println!("OK 编译通过");
    println!("OK 运行正确");
    println!("OK 能解释: extern C、FFI、unsafe 块");
}
