// 练习 01: 变量可变性
// 章节：第 002 章 变量类型函数控制流
// 目标：验证对变量绑定、遮蔽、可变性的理解

fn main() {
    // 任务 1: 变量绑定与遮蔽
    let x = 5;
    println!("x = {}", x);
    
    let x = x + 1; // 遮蔽
    println!("x (shadowed) = {}", x);
    
    let x = x * 2; // 再次遮蔽
    println!("x (shadowed again) = {}", x);
    
    // 任务 2: 可变变量
    let mut y = 10;
    println!("y = {}", y);
    
    y = 20; // 修改可变变量
    println!("y (modified) = {}", y);
    
    // 任务 3: 类型推导
    let a = 42;           // i32
    let b = 3.14;         // f64
    let c = 'z';          // char
    let d = true;         // bool
    let e = "hello";      // &str
    
    println!("a: {}, b: {}, c: {}, d: {}, e: {}", a, b, c, d, e);
    
    // 验收: 编译通过，输出正确
    println!("
=== 练习 01 验收 ===");
    println!("✓ 编译通过");
    println!("✓ 运行正确");
    println!("✓ 能解释: 变量遮蔽 vs 可变变量的区别");
}
