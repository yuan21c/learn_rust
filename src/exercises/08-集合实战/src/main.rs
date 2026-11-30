// 练习 08: 集合实战
// 章节：第 022 章 集合实战
// 目标：验证对 Vec、String、HashMap 的理解

use std::collections::HashMap;

fn main() {
    // 任务 1: Vec 操作
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    println!("vec = {:?}", v);
    
    // 任务 2: 访问元素
    let third = &v[2];
    println!("third = {}", third);
    
    // 任务 3: 遍历
    for i in &v {
        println!("{}", i);
    }
    
    // 任务 4: HashMap 操作
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    
    println!("Blue score: {:?}", scores.get("Blue"));
    
    // 任务 5: Entry API
    scores.entry(String::from("Yellow")).or_insert(100);
    scores.entry(String::from("Green")).or_insert(30);
    println!("scores = {:?}", scores);
    
    // 验收
    println!("
=== 练习 08 验收 ===");
    println!("✓ 编译通过");
    println!("✓ 运行正确");
    println!("✓ 能解释: Vec、HashMap、Entry API");
}
