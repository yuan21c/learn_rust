// 练习 03: 借用与 NLL
// 章节：第 004 章 借用与引用规则
// 目标：验证对借用规则、不可变/可变引用、NLL 的理解

fn main() {
    // 任务 1: 不可变引用可以共存
    let s = String::from("hello");
    let r1 = &s;
    let r2 = &s;
    println!("r1 = {}, r2 = {}", r1, r2);
    
    // 任务 2: NLL - 不可变引用使用完后可创建可变引用
    let mut s2 = String::from("hello");
    let r3 = &s2;
    println!("r3 = {}", r3); // r3 最后一次使用
    
    // NLL 允许：r3 的借用在此结束
    let r4 = &mut s2;
    r4.push_str(" world");
    println!("r4 = {}", r4);
    
    // 任务 3: 不可变引用和可变引用不能同时存在
    let mut s3 = String::from("hello");
    let r5 = &s3;
    // let r6 = &mut s3; // 错误：不可变借用期间不能可变借用
    println!("r5 = {}", r5);
    
    // 验收
    println!("
=== 练习 03 验收 ===");
    println!("✓ 编译通过");
    println!("✓ 运行正确");
    println!("✓ 能解释: 借用规则、NLL 允许的借用模式、不可变/可变引用互斥");
}
