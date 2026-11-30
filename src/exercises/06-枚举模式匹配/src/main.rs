// 练习 06: 枚举模式匹配
// 章节：第 010 章 枚举模式匹配
// 目标：验证对枚举定义、match 模式匹配、Option 的理解

#[derive(Debug)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}

fn main() {
    // 任务 1: 枚举定义与实例化
    let coin = Coin::Quarter;
    println!("coin = {:?}", coin);
    
    // 任务 2: match 模式匹配
    println!("value = {} cents", value_in_cents(coin));
    
    // 任务 3: Option 处理
    let some_number = Some(5);
    let some_string = Some("a string");
    let absent_number: Option<i32> = None;
    
    match some_number {
        Some(i) => println!("some_number = {}", i),
        None => println!("no number"),
    }
    
    // 任务 4: if let 简化
    if let Some(5) = some_number {
        println!("found 5!");
    }
    
    // 验收
    println!("
=== 练习 06 验收 ===");
    println!("✓ 编译通过");
    println!("✓ 运行正确");
    println!("✓ 能解释: 枚举、match 穷举性、Option<T>、if let 简化");
}
