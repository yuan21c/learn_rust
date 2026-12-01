# 第 040 章：Cell<T> 与 RefCell<T>——内部可变性

## 学习目标

- 解释内部可变性为何存在，以及它与普通可变借用的区别。
- 正确区分 Cell<T> 与 RefCell<T> 的能力和约束。
- 说明 Cell<T> 本身不要求 T: Copy，只有 get() 等复制读取操作要求 T: Copy。
- 理解 RefCell<T> 如何在运行时检查共享借用与可变借用。
- 识别 RefCell 借用冲突及其 panic 风险。

## 1. 为什么需要内部可变性

通常，想修改一个值，需要通过可变引用访问它：

```rust
fn increment(value: &mut i32) {
    *value += 1;
}
```

但有些设计需要从一个共享引用内部修改某个字段。例如，一个只读接口背后的缓存或统计计数器。Rust 不会因此放弃别名规则；它提供内部可变性类型，把特定的可变性检查交给类型自身负责。

内部可变性不是“关闭借用检查”，而是通过受控 API 实现可变访问。标准库的 Cell<T> 和 RefCell<T> 都建立在 UnsafeCell<T> 这一底层原语之上。普通代码不应直接用 UnsafeCell<T> 取代它们。

## 2. Cell<T>：通过替换值实现内部可变性

Cell<T> 允许通过 &Cell<T> 替换内部值，且**Cell<T> 对 T 没有 Copy 约束**。

```rust
use std::cell::Cell;

fn main() {
    let value = Cell::new(String::from("first"));
    let shared = &value;

    let old = shared.replace(String::from("second"));
    println!("旧值：{old}");
    println!("新值：{}", shared.take());
}
```

replace 接收一个新值并返回旧值；take 将内部值替换为 T::default() 并返回原值，因此 take 要求 T: Default。示例中的 String 满足 Default。

### 2.1 Cell 的常用方法

| 方法 | 作用 | 额外约束 |
|---|---|---|
| new(value) | 创建 Cell<T> | 无 |
| set(value) | 替换内部值，丢弃旧值 | 无 |
| replace(value) | 替换并返回旧值 | 无 |
| take() | 取出旧值并放入默认值 | T: Default |
| into_inner(self) | 消耗 Cell 并取出值 | 无 |
| get() | 按值复制内部值 | T: Copy |

get() 要求 T: Copy，是因为它要在不移动 Cell 内部值的前提下返回一个值副本。这个约束属于 get()，不是 Cell<T> 本身。

### 2.2 Cell 不提供内部引用

Cell 的安全接口不提供指向内部值的普通引用。它通过 set、replace、take 等操作整体替换或取出值，避免产生与后续替换相冲突的内部引用。

因此：
- 对 Copy 标量，get/set 很方便。
- 对 String、Vec<T> 等非 Copy 类型，可以使用 replace、take 或 into_inner。
- 若需要借用内部内容并在借用期间访问它，应考虑 RefCell<T>。

## 3. RefCell<T>：运行时借用检查

RefCell<T> 允许通过共享引用调用 borrow() 和 borrow_mut()。它在运行时跟踪借用状态：

- 可以同时存在多个不可变借用。
- 存在任意不可变借用时，不能再创建可变借用。
- 存在可变借用时，不能再创建其他借用。
- 违反规则时，borrow()/borrow_mut() 会 panic；try_borrow()/try_borrow_mut() 则返回错误。

```rust
use std::cell::RefCell;

fn main() {
    let value = RefCell::new(vec![1, 2, 3]);

    {
        let first = value.borrow();
        let second = value.borrow();
        println!("{:?} {:?}", *first, *second);
    } // 两个 Ref 在这里销毁，运行时共享借用结束

    {
        let mut items = value.borrow_mut();
        items.push(4);
    } // RefMut 在这里销毁

    println!("{:?}", value.borrow());
}
```

borrow() 返回 Ref<T>，borrow_mut() 返回 RefMut<T>。它们是带有析构行为的守卫对象：守卫存活期间，对应借用状态就保持有效；守卫销毁后，RefCell 才能允许与之兼容的新借用。

### 常见错误：借用仍然存活时再次可变借用

```rust,compile_fail
use std::cell::RefCell;

fn main() {
    let value = RefCell::new(10);
    let shared = value.borrow();
    let mut exclusive = value.borrow_mut(); // 运行时 panic
    *exclusive += 1;
    println!("{shared}");
}
```

这段代码通常能够通过静态编译，但运行到 borrow_mut() 时会因已有共享借用而 panic。它不是普通的编译期借用错误。

更稳妥的方式是缩短 Ref/RefMut 的作用域，或使用 try_borrow_mut() 显式处理冲突：

```rust
use std::cell::RefCell;

fn main() {
    let value = RefCell::new(10);
    let shared = value.borrow();

    match value.try_borrow_mut() {
        Ok(mut exclusive) => *exclusive += 1,
        Err(error) => println!("当前无法可变借用：{error}"),
    }

    println!("{shared}");
}
```

## 4. Cell<T> 与 RefCell<T> 如何选择

| 特性 | Cell<T> | RefCell<T> |
|---|---|---|
| T: Copy 是否必要 | 否；只有 get() 需要 | 否 |
| 修改方式 | 整体替换或取出值 | 通过 RefMut<T> 修改内部内容 |
| 借用检查 | 不暴露内部引用，不做动态借用跟踪 | 运行时跟踪借用状态 |
| 冲突行为 | API 设计避免内部引用冲突 | borrow 冲突会 panic，try_borrow 返回错误 |
| 常见用途 | 小型状态、替换值、非 Copy 值所有权交换 | 需要通过借用访问复杂内部数据 |

优先选择最简单、约束最明确的类型。若只需替换一个值，Cell 通常更直接；若确实需要借用内部数据，则考虑 RefCell，并认真控制守卫的作用域。

## 5. 与 Rc<T> 组合：单线程共享可变状态

Rc<T> 提供单线程引用计数共享，RefCell<T> 提供运行时可变借用检查。组合后可以让多个所有者共享同一份可变数据：

```rust
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let shared = Rc::new(RefCell::new(vec![1, 2]));
    let another_owner = Rc::clone(&shared);

    another_owner.borrow_mut().push(3);
    println!("{:?}", shared.borrow());
}
```

这是一种单线程模式。Rc 和 RefCell 都不是线程安全的；不要把 Rc<RefCell<T>> 直接当作跨线程共享状态的方案。跨线程场景通常考虑 Arc<Mutex<T>> 或 Arc<RwLock<T>>。

## 6. 边界与代价

- RefCell 把一部分错误从编译期推迟到运行期，程序可能因借用冲突 panic。
- RefCell 的动态借用状态维护有运行时成本。
- Cell 和 RefCell 本身都不提供线程安全共享；它们的 Send/Sync 属性还取决于各自类型规则，尤其 RefCell 不是 Sync。
- 内部可变性应封装在清晰的 API 后面，不应让调用者猜测隐藏的借用状态。

## 7. 练习

### 练习 1：非 Copy 的 Cell
使用 Cell<String>，通过 replace 交换两个字符串，并打印被替换出的旧值。解释为什么不需要 String: Copy。

### 练习 2：get 的约束
尝试对 Cell<String> 调用 get()，阅读编译器错误。再分别使用 replace() 和 into_inner() 完成取值。

### 练习 3：RefCell 借用作用域
创建 RefCell<Vec<i32>>，先持有两个共享借用，再结束它们的作用域，之后创建可变借用并追加元素。

### 练习 4：处理借用冲突
使用 try_borrow_mut() 在已有共享借用时尝试可变借用，正确处理 Err，而不是让程序 panic。

### 练习 5：Rc<RefCell<T>>
让两个 Rc 克隆共享一个 Vec，分别从两个所有者访问并修改数据。解释该方案为什么只适用于单线程。

## 小结

- 内部可变性允许通过共享引用调用受控的修改接口。
- Cell<T> 本身不要求 T: Copy；get() 因返回副本才要求 Copy。
- Cell 通过整体替换/取出值工作，不提供内部引用。
- RefCell 使用 Ref/RefMut 守卫在运行时跟踪借用状态。
- RefCell 借用冲突会 panic；try_borrow 系列方法可以显式处理冲突。
- Rc<RefCell<T>> 常用于单线程共享可变状态，不是跨线程同步方案。

## 参考

- [The Rust Programming Language：Interior Mutability](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html)
- [Rust 标准库：Cell<T>](https://doc.rust-lang.org/std/cell/struct.Cell.html)
- [Rust 标准库：RefCell<T>](https://doc.rust-lang.org/std/cell/struct.RefCell.html)
- [Rust 标准库：UnsafeCell<T>](https://doc.rust-lang.org/std/cell/struct.UnsafeCell.html)
