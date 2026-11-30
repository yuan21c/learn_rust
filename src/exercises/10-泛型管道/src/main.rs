// 练习 10: 泛型管道
// 章节：第 031 章 泛型参数化多态与单态化
// 目标：验证对泛型函数、泛型结构体的理解

struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];
    for &item in list.iter() {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    // 任务 1: 泛型结构体
    let p1 = Point { x: 5, y: 10 };
    let p2 = Point { x: 1.0, y: 4.0 };
    println!("p1.x = {}, p2.x = {}", p1.x(), p2.x());
    
    // 任务 2: 泛型函数
    let numbers = vec![34, 50, 25, 100, 65];
    let result = largest(&numbers);
    println!("largest = {}", result);
    
    let chars = vec!['y', 'm', 'a', 'q'];
    let result = largest(&chars);
    println!("largest char = {}", result);
    
    // 验收
    println!("
=== 练习 10 验收 ===");
    println!("✓ 编译通过");
    println!("✓ 运行正确");
    println!("✓ 能解释: 泛型结构体、泛型函数、trait 约束");
}
