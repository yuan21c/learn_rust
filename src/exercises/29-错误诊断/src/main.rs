// 练习 29: 错误诊断
// 章节：第 006 章 阅读编译器错误与常见编译错误
// 目标：验证对编译器错误诊断的理解

fn main() {
    // 任务 1: 不可变变量错误
    let x = 5;
    // x = 6; // 错误：不能给不可变变量赋值
    // 修复：let mut x = 5;

    // 任务 2: 移动后使用错误
    let s1 = String::from("hello");
    let s2 = s1;
    // println!("{}", s1); // 错误：s1 已被移动
    // 修复：使用 s2 或 s1.clone()

    // 任务 3: 借用冲突错误
    let mut s3 = String::from("hello");
    let r1 = &s3;
    // s3.push_str(" world"); // 错误：不可变借用期间不能可变借用
    // 修复：先使用 r1，再修改 s3

    println!("s2 = {}", s2);
    println!("r1 = {}", r1);

    println!("
=== 练习 29 验收 ===");
    println!("OK 编译通过");
    println!("OK 运行正确");
    println!("OK 能解释: 常见编译器错误、修复方法");
}
