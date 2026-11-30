// 练习 22: 宏编写
// 章节：第 064-070 章 宏编程
// 目标：验证对声明式宏、过程宏的理解

macro_rules! say_hello {
    () => {
        println!("Hello!");
    };
}

macro_rules! create_function {
    ($func_name:ident) => {
        fn $func_name() {
            println!("You called {:?}()", stringify!($func_name));
        }
    };
}

macro_rules! print_result {
    ($expression:expr) => {
        println!("{} = {:?}", stringify!($expression), $expression);
    };
}

create_function!(foo);
create_function!(bar);

fn main() {
    say_hello!();
    foo();
    bar();

    print_result!(1u32 + 2);
    print_result!("hello".len());

    println!("
=== 练习 22 验收 ===");
    println!("OK 编译通过");
    println!("OK 运行正确");
    println!("OK 能解释: 声明式宏、macro_rules!、元变量");
}
