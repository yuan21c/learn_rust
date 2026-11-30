// 练习 02: 所有权转移
// 章节：第 003 章 所有权与移动语义
// 目标：验证对 Move 语义、所有权转移、克隆的理解

fn main() {
    // 任务 1: 所有权移动
    let s1 = String::from("hello");
    let s2 = s1; // 所有权移动到 s2
    
    // println!("{}", s1); // 错误：s1 已被移动，不能再使用
    println!("s2 = {}", s2);
    
    // 任务 2: 克隆
    let s3 = String::from("world");
    let s4 = s3.clone(); // 深拷贝，s3 和 s4 都可用
    println!("s3 = {}, s4 = {}", s3, s4);
    
    // 任务 3: Copy 类型
    let x = 5;
    let y = x; // i32 实现 Copy，x 仍可用
    println!("x = {}, y = {}", x, y);
    
    // 任务 4: 函数参数所有权
    let s5 = String::from("rust");
    takes_ownership(s5);
    // println!("{}", s5); // 错误：s5 已被移动
    
    let x2 = 5;
    makes_copy(x2); // i32 是 Copy 类型，x2 仍可用
    println!("x2 = {}", x2);
    
    // 验收
    println!("
=== 练习 02 验收 ===");
    println!("✓ 编译通过");
    println!("✓ 运行正确");
    println!("✓ 能解释: 所有权移动后原变量失效，Clone 可深拷贝，Copy 类型可重复使用");
}

fn takes_ownership(s: String) {
    println!("takes_ownership: {}", s);
}

fn makes_copy(some_integer: i32) {
    println!("makes_copy: {}", some_integer);
}
