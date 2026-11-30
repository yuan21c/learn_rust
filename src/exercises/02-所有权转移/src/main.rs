// 练习：所有权转移
// 章节：第 3 章
// 目标：验证对 Move 语义、Clone、借用的理解

fn main() {
    // 任务 1: 基本所有权转移
    let s1 = String::from("hello");
    let s2 = s1; // 所有权转移给 s2
    
    // println!("{}", s1); // 编译错误：s1 的值已被移动
    println!("s2 = {}", s2); // 正确
    
    // 任务 2: 使用 clone 深拷贝
    let s3 = String::from("world");
    let s4 = s3.clone(); // 深拷贝
    
    println!("s3 = {}, s4 = {}", s3, s4); // 都可以使用
    
    // 任务 3: 函数所有权转移
    let s5 = String::from("ownership");
    takes_ownership(s5); // s5 的所有权转移给函数
    // println!("{}", s5); // 编译错误
    
    let x = 5; // 栈上数据，实现 Copy
    makes_copy(x);
    println!("x = {}", x); // 仍然可以使用
    
    // 验收
    println!("\n=== 练习 02 验收 ===");
    println!("✓ 编译通过");
    println!("✓ 运行正确");
    println!("✓ 能解释：为什么 s1 移动后不能使用，但 x 还能使用？");
}

fn takes_ownership(some_string: String) {
    println!("函数获得所有权: {}", some_string);
} // some_string 离开作用域，自动 drop

fn makes_copy(some_integer: i32) {
    println!("函数获得拷贝: {}", some_integer);
}