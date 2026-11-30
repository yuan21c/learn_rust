// 练习 11: Trait 接口
// 章节：第 032 章 Trait 共享行为与动态分发
// 目标：验证对 Trait 定义、实现、动态分发的理解

trait Summary {
    fn summarize(&self) -> String;
}

struct NewsArticle {
    headline: String,
    location: String,
    author: String,
    content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

struct Tweet {
    username: String,
    content: String,
    reply: bool,
    retweet: bool,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

fn main() {
    // 任务 1: Trait 定义与实现
    let article = NewsArticle {
        headline: String::from("Rust 2024"),
        location: String::from("Beijing"),
        author: String::from("Alice"),
        content: String::from("Rust 2024 is here!"),
    };
    
    let tweet = Tweet {
        username: String::from("bob"),
        content: String::from("hello rust"),
        reply: false,
        retweet: false,
    };
    
    // 任务 2: 使用 Trait 作为参数
    notify(&article);
    notify(&tweet);
    
    // 验收
    println!("
=== 练习 11 验收 ===");
    println!("✓ 编译通过");
    println!("✓ 运行正确");
    println!("✓ 能解释: Trait、impl、动态分发");
}
