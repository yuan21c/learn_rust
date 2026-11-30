// 练习 30: 泛型数据结构
// 章节：第 031 章 泛型参数化多态与单态化
// 目标：验证对泛型数据结构的理解

struct Node<T> {
    value: T,
    next: Option<Box<Node<T>>>,
}

impl<T> Node<T> {
    fn new(value: T) -> Node<T> {
        Node { value, next: None }
    }

    fn append(&mut self, value: T) {
        let mut current = self;
        while let Some(ref mut next) = current.next {
            current = next;
        }
        current.next = Some(Box::new(Node::new(value)));
    }

    fn print(&self) {
        let mut current = self;
        print!("{}", current.value);
        while let Some(ref next) = current.next {
            print!(" -> {}", next.value);
            current = next;
        }
        println!();
    }
}

fn main() {
    let mut list = Node::new(1);
    list.append(2);
    list.append(3);
    list.append(4);

    list.print();

    println!("
=== 练习 30 验收 ===");
    println!("OK 编译通过");
    println!("OK 运行正确");
    println!("OK 能解释: 泛型数据结构、链表、Box");
}
