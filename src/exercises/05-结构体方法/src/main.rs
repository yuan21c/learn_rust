// 练习 05: 结构体与方法
// 章节：第 007 章 结构体与方法
// 目标：验证对结构体定义、实例化、方法语法的理解

struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
    
    fn perimeter(&self) -> u32 {
        2 * (self.width + self.height)
    }
    
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
    
    fn square(size: u32) -> Self {
        Self { width: size, height: size }
    }
}

fn main() {
    // 任务 1: 创建结构体实例
    let rect1 = Rectangle { width: 30, height: 50 };
    println!("rect1: {}x{}, area = {}", rect1.width, rect1.height, rect1.area());
    
    // 任务 2: 使用方法
    println!("perimeter = {}", rect1.perimeter());
    
    // 任务 3: 关联函数
    let sq = Rectangle::square(10);
    println!("square: {}x{}, area = {}", sq.width, sq.height, sq.area());
    
    // 任务 4: 比较
    let rect2 = Rectangle { width: 10, height: 20 };
    let rect3 = Rectangle { width: 60, height: 45 };
    println!("rect1 can hold rect2? {}", rect1.can_hold(&rect2));
    println!("rect1 can hold rect3? {}", rect1.can_hold(&rect3));
    
    // 验收
    println!("
=== 练习 05 验收 ===");
    println!("✓ 编译通过");
    println!("✓ 运行正确");
    println!("✓ 能解释: 结构体、方法(&self)、关联函数(Self)、构造函数模式");
}
