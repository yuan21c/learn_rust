# 第 97 章 章：深入 async

&gt; **本章目标**：深入理解 `async`/`await` 的编译期转换机制，理解状态机的生成过程，理解 `Future` 的 `pin` 要求，掌握 `async` 块与 `async fn` 的区别，能理解异步代码的底层运行原理。

`async`/`await` 是 Rust 异步编程的核心语法，但其背后的编译期转换机制对理解异步程序的行为至关重要。本章深入讲解 `async`/`await` 的工作原理。

## 97.1 async fn 的编译期转换

当你定义一个 `async fn` 时，编译器会将其转换为一个返回 `impl Future<Output = T>` 的普通函数。函数体被转换为一个状态机（状态机结构体），每个 `.await` 点都是一个状态。

### 转换示例

原始代码：

```rust
async fn my_async() -> i32 {
    let a = task_a().await;
    let b = task_b().await;
    a + b
}
```

编译器大致转换为：

```rust
fn my_async() -> impl Future<Output = i32> {
    MyAsyncFuture { state: State::Start, a: None }
}

enum State {
    Start,
    AwaitA(future_a::FutureType),
    AwaitB(future_b::FutureType),
    Done,
}

struct MyAsyncFuture {
    state: State,
    a: Option<i32>,
}

impl Future for MyAsyncFuture {
    type Output = i32;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
        loop {
            match self.state {
                State::Start => {
                    let future_a = task_a();
                    self.state = State::AwaitA(future_a);
                }
                State::AwaitA(ref mut f) => {
                    match Pin::new(f).poll(cx) {
                        Poll::Ready(val) => {
                            self.a = Some(val);
                            self.state = State::AwaitB(task_b());
                        }
                        Poll::Pending => return Poll::Pending,
                    }
                }
                State::AwaitB(ref mut f) => {
                    match Pin::new(f).poll(cx) {
                        Poll::Ready(val) => {
                            self.state = State::Done;
                            return Poll::Ready(self.a.unwrap() + val);
                        }
                        Poll::Pending => return Poll::Pending,
                    }
                }
                State::Done => unreachable!(),
            }
        }
    }
}
```

### 关键点

1. 每个 `.await` 点对应一个状态
2. 跨 `.await` 点的局部变量被存储在状态机结构体中
3. 状态机必须实现 `Future` trait
4. 状态机通常是 `!Unpin` 的（因为包含自引用），必须用 `Pin` 固定

## 97.2 async 块 vs async fn

### async fn

```rust
async fn foo() -> i32 {
    42
}

// 等价于
fn foo() -> impl Future<Output = i32> {
    async { 42 }
}
```

### async 块

```rust
let future = async {
    let x = 1;
    x + 1
};
```

`async` 块是一个表达式，返回一个匿名的 `Future` 类型，可以存储在变量中，稍后 `.await` 或传递给 `tokio::spawn`。

### 区别

| 特性 | async fn | async 块 |
|------|---------|---------|
| 形式 | 函数定义 | 表达式 |
| 返回类型 | `impl Future<Output = T>` | 匿名 Future 类型 |
| 可命名 | 是（函数名） | 否（需类型推断） |
| 适用场景 | 定义可复用的异步函数 | 内联异步代码块 |

## 97.3 Pin 与自引用状态机

当 `async fn` 中有变量跨越 `.await` 点时，编译器生成的状态机会包含指向自身字段的引用（自引用）。例如：

```rust
async fn example() {
    let x = String::from("hello");
    let y = async { x.len() }.await; // x 跨越 .await 点
    println!("{}", y);
}
```

编译器生成的状态机中，`x` 存储在一个字段，`y` 的 Future 可能持有对 `x` 的引用。当状态机被移动时，`x` 的地址会变，引用会失效。

因此，异步状态机必须被 `Pin` 固定，防止移动。这就是为什么 `Future::poll` 接收 `Pin<&mut Self>`，以及为什么 `tokio::spawn` 要求 `Send`（跨线程移动时需要保证自引用仍然有效）。

## 97.4 Send 约束与跨 await 点

`tokio::spawn` 要求 `Future: Send`，因为任务可能在不同线程间移动。如果 Future 跨 `.await` 点持有非 `Send` 类型（如 `Rc<T>`、`std::sync::MutexGuard`），则该 Future 不是 `Send`，不能被 `spawn`。

```rust
use std::rc::Rc;

async fn bad() {
    let data = Rc::new(5);
    tokio::time::sleep(...).await; // data 跨越 await 点
    println!("{}", data); // 错误：Rc 不是 Send
}
```

解决办法：
1. 将非 Send 类型的作用域限制在 `.await` 之外
2. 使用 `Arc<T>` 替代 `Rc<T>`
3. 避免在 `.await` 之前创建非 Send 类型

## 97.5 练习

### 练习 1：状态机思考

编写一个 `async fn`，包含两个 `.await` 点和一个跨越两个 await 点的局部变量，思考编译器生成的状态机有多少个状态。

### 练习 2：async 块存储

创建一个 `async` 块，将其存储在变量中，稍后 `.await` 获取结果，确认 async 块是惰性的。

### 练习 3：Send 约束验证

编写一个使用 `Rc<T>` 跨 `.await` 点的 `async fn`，尝试用 `tokio::spawn` 启动，观察编译错误；改用 `Arc<T>`，确认正常工作。

### 练习 4：Pin 的必要性

思考：如果异步状态机没有被 `Pin` 固定，在 `poll()` 期间被移动会发生什么？（提示：自引用会指向旧地址，产生悬垂引用）

## 小结

- `async fn` 被编译器转换为返回 `impl Future` 的函数，函数体变为状态机
- 每个 `.await` 点对应状态机的一个状态
- 跨 `.await` 点的局部变量存储在状态机中
- 异步状态机通常是 `!Unpin` 的，必须用 `Pin` 固定防止移动
- `tokio::spawn` 要求 `Future: Send`，避免跨 `.await` 持有非 Send 类型

## 参考

- [The Rust Asynchronous Programming Book - async/await](https://rust-lang.github.io/async-book/)
- [Tokio 教程 - Tasks](https://tokio.rs/tokio/tutorial/tasks)
- [Rust 标准库文档 - Future](https://doc.rust-lang.org/std/future/trait.Future.html)
- [Rust 标准库文档 - Pin](https://doc.rust-lang.org/std/pin/struct.Pin.html)
