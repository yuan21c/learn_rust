# 第四章：结构体

结构体（struct）允许你创建自定义数据类型，将相关的数据组织在一起。如果你熟悉其他语言的类或对象，结构体是 Rust 中最类似的概念，但 Rust 的结构体没有继承，也没有内置的方法（方法通过 `impl` 块单独定义）。

## 4.1 定义与实例化

### 定义结构体

使用 `struct` 关键字定义结构体，并为每个字段指定名字和类型：

```rust,playable
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}
```

### 实例化

创建结构体实例时，需要为每个字段赋值：

```rust,playable
let user1 = User {
    active: true,
    username: String::from("alice"),
    email: String::from("alice@example.com"),
    sign_in_count: 1,
};
```

如果要修改字段，实例必须声明为可变（`mut`）：

```rust,playable
let mut user1 = User {
    active: true,
    username: String::from("alice"),
    email: String::from("alice@example.com"),
    sign_in_count: 1,
};
user1.email = String::from("alice_new@example.com");
```

### 使用函数创建实例

通常会写一个函数来返回结构体实例：

```rust,playable
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username,
        email,
        sign_in_count: 1,
    }
}
```

注意：当函数参数名和结构体字段名相同时，可以使用**字段初始化简写**（如 `username` 而不是 `username: username`）。

### 结构体更新语法

如果要基于一个已有实例创建新实例，可以使用 `..` 语法，只指定不同的字段，其余字段从旧实例复制或移动：

```rust,playable
let user2 = User {
    email: String::from("charlie@example.com"),
    ..user1  // 其余字段来自 user1
};
```

> 注意：`..user1` 会移动 `user1` 中的所有权（对于 `String` 等类型），之后不能再使用 `user1`。

## 4.2 方法语法

方法（method）是定义在结构体上的函数，第一个参数是 `self`。使用 `impl` 块定义方法。

### 不可变方法

```rust,playable
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

fn main() {
    let rect1 = Rectangle { width: 30, height: 50 };
    println!("矩形面积：{}", rect1.area());
    println!("rect1 是：{:?}", rect1);
}
```

`&self` 表示方法借用结构体，不会获取所有权。如果方法需要修改结构体，使用 `&mut self`。

### 带多个参数的方法

```rust,playable
impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}
```

## 4.3 关联函数

关联函数（associated function）是定义在 `impl` 块中但**不带 `self` 参数**的函数。它通过结构体名调用，常用于构造函数（类似其他语言的静态方法）：

```rust,playable
impl Rectangle {
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}

fn main() {
    let sq = Rectangle::square(3);
    println!("正方形：{:?}，面积：{}", sq, sq.area());
}
```

`Self` 是当前结构体类型的别名。`Rectangle::square(3)` 创建一个 3×3 的正方形。

一个结构体可以有多个 `impl` 块，这在代码组织时很有用，例如将不同功能的方法分到不同的 `impl` 块中。

## 4.4 打印结构体调试信息

默认情况下，结构体不能直接用 `{}` 打印。要使用 `{:?}` 调试格式，需要为结构体派生 `Debug` trait：

```rust,playable
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}
```

`#[derive(Debug)]` 告诉编译器自动为 `Rectangle` 实现 `Debug` trait，然后就可以用 `{:?}` 打印了。对于更整洁的输出，可以使用 `{:#?}`（美化打印）。

## 4.5 练习题

### 练习 1：矩形面积和周长

为 `Rectangle` 结构体添加一个 `perimeter` 方法，计算矩形的周长。

### 练习 2：点与距离

定义一个 `Point` 结构体，包含 `x` 和 `y` 两个字段（类型为 `f64`）。编写一个关联函数 `new(x: f64, y: f64) -> Point` 和一个方法 `distance(&self, other: &Point) -> f64`，计算两点之间的欧氏距离。

**提示**：欧氏距离公式为 √((x₂-x₁)² + (y₂-y₁)²)，使用 `(x*x).sqrt()` 计算平方根。

### 练习 3：用户管理系统

扩展 `User` 结构体，添加以下功能：
- 一个方法 `change_email(&mut self, new_email: String)` 修改邮箱
- 一个方法 `increment_sign_in(&mut self)` 将登录次数加 1
- 一个关联函数 `anonymous() -> User` 创建一个匿名用户（`active: false`，`username: "anonymous"`，`email: String::new()`，`sign_in_count: 0`）
