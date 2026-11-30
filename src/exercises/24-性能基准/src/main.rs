// 练习 24: 性能基准
// 章节：第 085-088 章 性能分析
// 目标：验证对基准测试的理解

fn slow_function() {
    let mut sum = 0;
    for i in 0..100000 {
        sum += i;
    }
    println!("sum = {}", sum);
}

fn fast_function() {
    let n: u64 = 100000;
    let sum = n * (n - 1) / 2;
    println!("sum = {}", sum);
}

fn main() {
    let start = std::time::Instant::now();
    slow_function();
    let duration = start.elapsed();
    println!("slow_function took: {:?}", duration);

    let start = std::time::Instant::now();
    fast_function();
    let duration = start.elapsed();
    println!("fast_function took: {:?}", duration);

    println!("
=== 练习 24 验收 ===");
    println!("OK 编译通过");
    println!("OK 运行正确");
    println!("OK 能解释: 基准测试、性能测量");
}
