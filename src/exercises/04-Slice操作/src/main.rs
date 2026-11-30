// 练习 04: Slice 操作
// 章节：第 005 章 Slice 与字符串视图
// 目标：验证对字符串切片、数组切片、胖指针的理解

fn main() {
    // 任务 1: 字符串切片
    let s = String::from("hello world");
    let hello = &s[0..5];
    let world = &s[6..11];
    println!("hello = {}, world = {}", hello, world);
    
    // 任务 2: 字符串字面量切片
    let s2 = "hello world";
    let s3 = &s2[0..5];
    println!("s3 = {}", s3);
    
    // 任务 3: 数组切片
    let a = [1, 2, 3, 4, 5];
    let slice = &a[1..3];
    println!("slice = [{}, {}]", slice[0], slice[1]);
    
    // 任务 4: 切片作为函数参数
    let word = first_word(&s);
    println!("first word = {}", word);
    
    // 验收
    println!("
=== 练习 04 验收 ===");
    println!("✓ 编译通过");
    println!("✓ 运行正确");
    println!("✓ 能解释: 切片是胖指针（指针 + 长度），不拥有数据");
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}
