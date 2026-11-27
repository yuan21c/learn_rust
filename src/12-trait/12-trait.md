# 第 12 章：Trait：共享行为与动态分发

> **本章深度**：L2 核心机制
> **前置要求**：第 11 章 泛型
> **require**：Rust 1.0+ (Trait 稳定)
> **后续关联**：第 13 章 生命周期、第 17 章 Pin/Unpin、第 25 章 宏编程、专题库/高级 Trait 模式

---

## Problem：为什么需要 Trait？

### 核心痛点：继承 vs 组合的两难

| 方案 | 优势 | 致命缺陷 |
|------|------|----------|
| 单继承 | 代码复用、多态 | 单一继承链、菱形问题、脆弱基类 |
| 多重继承 | 灵活组合 | 菱形问题、命名冲突、复杂性爆炸 |
| 接口/抽象类 | 契约导向 | 无实现复用、运行时开销 |

### 如果没有 Trait 会怎样？

- 无法在编译期约束"某类型必须实现某行为"
- 无法实现零成本的动态分发（`dyn Trait`）
- 无法在编译期约束泛型类型必须实现特定行为
- 无法实现零成本的运算符重载（`Add`、`Deref` 等）

---

## Motivation：Trait 的设计动机

### 设计目标

1. **零成本抽象**：静态分发零开销，动态分发仅 vtable 指针
2. **类型安全的多态**：编译期保证行为契约
3. **可组合性**：Trait 可组合（`T: Send + Sync + Clone`）
4. **零成本运算符重载**：`Add`、`Deref`、`Index` 等零开销

### 核心洞察

**Trait = 编译期行为契约**。编译器在编译期验证类型是否满足契约，生成专门代码（静态分发）或 vtable（动态分发），运行时零开销。

---

## Mechanism：Trait 的核心机制

### Trait 定义与实现

```rust
// 定义 Trait
pub trait Summary {
    fn summarize(&self) -> String;
    fn word_count(&self) -> usize { self.summarize().split_whitespace().count() } // 默认方法
}

// 为类型实现 Trait
impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}
```

### Trait 作为参数：静态 vs 动态分发

```rust
// 静态分发（单态化，零开销，代码膨胀）
fn notify_static<T: Summary>(item: &T) {
    println!("{}", item.summarize());
}

// 动态分发（vtable，运行时确定，代码紧凑）
fn notify_dynamic(item: &dyn Summary) {
    println!("{}", item.summarize());
}
```

| 维度 | 静态分发 (`impl Trait`/`T: Trait`) | 动态分发 (`dyn Trait`) |
|------|-----------------------------------|------------------------|
| 运行时开销 | 无 | vtable 间接调用 |
| 代码体积 | 单态化膨胀 | 紧凑 |
| 灵活性 | 编译期确定类型 | 运行时多态 |
| 适用场景 | 性能敏感、类型已知 | 插件系统、异构集合 |

### Trait Bound 与 Where 子句

```rust
// 泛型约束
fn notify<T: Summary + Display>(item: &T) { ... }

// where 子句（复杂约束更清晰）
fn notify<T, U>(item: &T, other: &U)
where
    T: Summary + Display,
    U: Debug + Clone,
{ ... }
```

### 关联类型 vs 泛型参数

```rust
// 关联类型：一类型对应一种关联类型
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}

// 泛型参数：一类型可对应多种泛型
trait Add<Rhs = Self> {
    type Output;
    fn add(self, rhs: Rhs) -> Self::Output;
}
```

| 特性 | 关联类型 | 泛型参数 |
|------|----------|----------|
| 语法 | `type Item` | `<T>` |
| 适用场景 | 一类型对应一种 | 同一类型可对应多种 |
| 类型推断 | 更容易 | 需显式指定 |

### Trait 对象安全性

```rust
// 安全：方法不返回 Self、无泛型参数、无 Self: Sized 约束
trait SafeTrait {
    fn method(&self) -> i32;
}

// 不安全：返回 Self
trait UnsafeTrait {
    fn clone(&self) -> Self; // 错误：返回 Self
}
```

**对象安全条件**：
1. 方法不返回 `Self`
2. 方法无泛型参数
3. 无 `Self: Sized` 超 trait 约束

---

## Usage：Trait 常见模式

### 基础语法

```rust
// 定义
trait Summary {
    fn summarize(&self) -> String;
    fn word_count(&self) -> usize { self.summarize().split_whitespace().count() } // 默认方法
}

// 实现
impl Summary for NewsArticle { ... }

// 作为参数
fn notify(item: &impl Summary) { ... }
fn notify2<T: Summary>(item: &T) { ... }

// 返回类型
fn make_summary() -> impl Summary { ... }
fn make_summary_boxed() -> Box<dyn Summary> { ... }
```

### 常见陷阱

| 陷阱 | 错误代码 | 正确代码 | 原因 |
|------|----------|----------|------|
| 对象不安全 | `trait Bad { fn foo(&self) -> Self; }` | 返回具体类型 | 返回 `Self` 破坏对象安全 |
| 孤儿规则 | `impl MyTrait for Vec<i32> {}` | 在自己的 crate 中定义 | 外部类型无法实现外部 trait |
| 默认方法无法访问 Self | `fn foo(&self) { Self::bar() }` | 使用 `Self::bar()` | 需要 `Self: Sized` 或具体类型 |
| dyn Trait 不能直接作返回值 | `fn foo() -> dyn Trait` | `fn foo() -> Box<dyn Trait>` | 需要指针包裹 |

---

## Trade-offs：Trait 的代价与边界

| 维度 | 优势 | 代价/限制 |
|------|------|-----------|
| 静态分发 | 零开销、内联优化 | 代码膨胀、编译慢 |
| 动态分发 | 运行时多态、代码紧凑 | vtable 开销、无法内联 |
| 关联类型 | 类型推断友好 | 一类型一关联类型 |
| 孤儿规则 | 连贯性保证 | 限制外部 trait 实现 |

### 适用 vs 避免

- **适用**：抽象行为契约、泛型约束、运算符重载、插件系统
- **避免**：简单场景过度抽象、热路径动态分发、过度 Trait 拆分

---

## Practice：实践验证

### 知识点练习（L1）：可扩展数据处理接口

**目标**：定义可扩展的数据处理 Trait 接口

**任务**：
1. 定义 `Processor<I, O>` trait：`fn process(&self, input: I) -> O`
2. 实现 `ParseInt`、`Double`、`ToString` 具体 Processor
3. 实现 `Pipeline<I, O>` 支持 `.add(processor)` 链式调用

**验收**：
- [ ] 编译通过
- [ ] 运行正确：`Pipeline::new("1").add(ParseInt).add(Double).run() == 2`
- [ ] 能解释静态分发 vs 动态分发的选择

### 进阶挑战（L2）：Trait 对象安全性实战

**目标**：设计一个插件系统，支持动态加载 `dyn Plugin`

```rust
trait Plugin {
    fn name(&self) -> &str;
    fn execute(&self, input: &str) -> String;
}

struct PluginManager {
    plugins: Vec<Box<dyn Plugin>>,
}
```

**验收**：
- [ ] 编译通过
- [ ] 能动态注册/卸载插件
- [ ] 能解释为什么 `Plugin` 必须是对象安全的

### 常见错误诊断

```rust,compile_fail
trait Bad {
    fn clone(&self) -> Self; // 错误：返回 Self，对象不安全
}
```