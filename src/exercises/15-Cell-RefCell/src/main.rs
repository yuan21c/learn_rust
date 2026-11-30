// 练习 15: Cell-RefCell
// 章节：第 040 章 CellT 与 RefCellT 内部可变性
// 目标：验证对 Cell、RefCell 的理解

use std::cell::RefCell;

fn main() {
    let value = RefCell::new(5);

    *value.borrow_mut() = 10;
    println!("value = {}", value.borrow());

    let immut_value = RefCell::new(20);
    *immut_value.borrow_mut() = 30;
    println!("immut_value = {}", immut_value.borrow());

    let mut_num = RefCell::new(100);
    {
        let borrow1 = mut_num.borrow();
        let borrow2 = mut_num.borrow();
        println!("borrow1 = {}, borrow2 = {}", borrow1, borrow2);
    }

    *mut_num.borrow_mut() = 200;
    println!("mut_num = {}", mut_num.borrow());

    println!("
=== 练习 15 验收 ===");
    println!("OK 编译通过");
    println!("OK 运行正确");
    println!("OK 能解释: 内部可变性、RefCell 运行时借用检查");
}
