// 练习 25: 字符串处理
// 章节：第 023 章 用字符串存储 utf-8 编码文本
// 目标：验证对 String、&str 的理解

fn main() {
    // 任务 1: String 和 &str
    let s1 = String::from("hello");
    let s2: &str = "world";

    let s3 = s1 + " " + s2;
    println!("s3 = {}", s3);

    // 任务 2: 字符串转换
    let s4 = String::from("hello");
    let s5: &str = &s4;
    println!("s5 = {}", s5);

    let s6 = s5.to_string();
    println!("s6 = {}", s6);

    // 任务 3: 字符串切片
    let s7 = String::from("hello world");
    let hello = &s7[0..5];
    let world = &s7[6..11];
    println!("hello = {}, world = {}", hello, world);

    println!("
=== 练习 25 验收 ===");
    println!("OK 编译通过");
    println!("OK 运行正确");
    println!("OK 能解释: String、&str、转换、切片");
}
