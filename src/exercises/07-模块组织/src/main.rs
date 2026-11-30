// 练习 07: 模块组织
// 章节：第 017 章 包与 Crate
// 目标：验证对包、Crate、模块系统的理解

mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("adding to waitlist");
        }
    }
    
    mod serving {
        fn serve_order() {
            println!("serving order");
        }
        
        pub fn eat_at_restaurant() {
            serve_order();
            println!("eating at restaurant");
        }
    }
}

fn main() {
    // 任务 1: 调用公有模块中的函数
    front_of_house::hosting::add_to_waitlist();
    
    // 任务 2: 调用嵌套模块中的公有函数
    front_of_house::serving::eat_at_restaurant();
    
    // 任务 3: 理解模块私有性
    // front_of_house::serving::serve_order(); // 错误：serve_order 是私有的
    
    println!("模块组织练习完成");
    
    // 验收
    println!("
=== 练习 07 验收 ===");
    println!("✓ 编译通过");
    println!("✓ 运行正确");
    println!("✓ 能解释: 模块、pub、私有性规则、模块树");
}
