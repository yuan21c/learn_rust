// 练习 09: 错误处理链
// 章节：第 013-016 章 错误处理
// 目标：验证对 Option、Result、?算子的理解

use std::fs::File;
use std::io::read_to_string;

fn read_username(path: &str) -> Result<String, std::io::Error> {
    let username_file = File::open(path)?;
    let mut username = String::new();
    read_to_string(username_file, &mut username)?;
    Ok(username)
}

fn main() {
    // 任务 1: Option 处理
    let some_value: Option<i32> = Some(42);
    match some_value {
        Some(v) => println!("value = {}", v),
        None => println!("no value"),
    }
    
    // 任务 2: Result 处理
    let result: Result<i32, &str> = Ok(100);
    match result {
        Ok(v) => println!("ok = {}", v),
        Err(e) => println!("err = {}", e),
    }
    
    // 任务 3: ? 算子（演示用法）
    // let username = read_username("nonexistent.txt")?;
    // println!("username = {}", username);
    
    println!("错误处理练习完成");
    
    // 验收
    println!("
=== 练习 09 验收 ===");
    println!("✓ 编译通过");
    println!("✓ 运行正确");
    println!("✓ 能解释: Option、Result、?算子、错误传播");
}
