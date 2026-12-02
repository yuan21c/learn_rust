# Findings（本轮全量审查）

- 批次：`2026-12-02_214511`
- 基线：`2388a40339d5f390c3219a2096821a7770d43d90`
- 统计：77 项（P1 43、P2 33、P3 1、P0 0）
- 当前状态：Completed；77 项 Findings 均以本轮基线重新核实，状态均为 Open。

## FR-001：根 Cargo Workspace 成员路径与仓库实际布局不一致

- **优先级：** P1
- **状态：** Open
- **类别：** 工程配置 / 项目组织 / 文档入口
- **验证依据：** 静态审查确认（Git Tree 路径核对）；未执行 Cargo 或 CI。

### 证据

1. 根目录 `Cargo.toml` 的 `[workspace].members` 声明 15 个成员，全部位于根目录 `examples/` 或 `projects/` 路径下。
2. 对基线提交的完整 Git Tree 进行路径核对，15 个成员路径均不存在；仓库也不存在根目录 `examples/` 和 `projects/`。
3. 当前实践工程实际位于 `src/exercises/` 和 `src/projects/`。
4. 根目录 `README.md` 的项目结构及运行示例使用 `examples/unsafe_queue`、`projects/cli-args-parser` 等不存在的根目录路径，并提及当前 Git Tree 中不存在的根目录 `tests/`。
5. `.github/workflows/ci.yml` 在仓库根目录执行 `cargo fmt --all`、`cargo clippy --workspace`、`cargo test --doc`、`cargo test --workspace` 和 `cargo miri test --workspace`。

### 问题说明

Workspace 清单引用了当前仓库中不存在的成员目录，README 的项目入口也与实际目录结构不一致。依赖根 Workspace 的 Cargo 命令及 CI 工作流存在无法解析成员路径的前置配置问题；学习者按照 README 的示例路径也无法进入对应工程。

该问题不仅是目录命名差异，还影响根目录工程命令、CI 验证和项目入口的可信度。

### 建议调查方向（不是修订授权）

后续修订阶段应先确定唯一、稳定的项目组织方案：是将工程移回根目录，还是更新 Workspace、README、CI 和其他引用以适配当前 `src/` 布局。当前审查不实施任何迁移或修改。

### 验证限制

- 已通过 Git Tree 静态确认 15 个成员路径不存在。
- 未执行 `cargo metadata`、`cargo fmt`、`cargo test` 或 CI。
- 因此本 Finding 的目录不匹配已确认；Cargo 命令实际报错文本和 CI 运行结果未验证。

## FR-002：Move/Copy 的语言语义与 String 实现模型混淆

- **优先级：** P1
- **状态：** Open
- **类别：** 核心概念 / 技术准确性 / 心智模型
- **证据文件：** `src/01-阶段0-入门基础/003-所有权与移动语义.md`
- **验证依据：** 静态语义审查。

### 证据

- “Move 语义底层原理”以 String 的指针、长度、容量复制作为 Move 的一般机制。
- 正文把 Move 描述为“浅拷贝”并把源变量标记为已移动。
- Copy 章节称 Copy 类型“自动深拷贝”。
- 小结将 Move 概括为“浅拷贝 + 失效源”。

### 问题说明

Move 是 Rust 的值语义/所有权转移规则，不应定义为特定类型的浅拷贝实现。String 的典型表示可以用于说明为什么移动它不需要复制堆缓冲区，但不能推广为所有类型的 Move 机制或布局保证。

Copy 表示类型允许按值复制，不等于自动深拷贝；对于标量和普通 Copy 聚合值，“深拷贝”尤其不适用。该表述会让学习者混淆语言语义、编译器实现和资源复制成本。

### 补充证据

阶段 1 的第 022 章将 Vec 扩容时的元素转移概括为“复制”，第 024 章将 HashMap 插入后值的处理概括为“移动”，第 036 章把 Box 所有权转移概括为“复制栈上的指针”。这两处同样需要区分 Copy 类型的按值复制与非 Copy 类型的 Move 语义，已纳入本 Finding。

阶段 3 第 036 章也将 Box 所有权转移描述为复制栈上指针；该处与 String 示例一样，混淆 Move 的语言语义和典型实现模型。阶段 3 第 036 章也将 Box 所有权转移描述为复制栈上指针；阶段 4 第 090 章则没有进一步区分 Move 的语言语义与物理实现；专题 L 又把 Move 解释为只移动指针、Clone 定义为深拷贝，进一步强化了实现模型泛化。阶段 091 对 Copy/Clone 的定义另见 FR-041。

## FR-003：借用章节使用无法通过 Rust 规则成立的 String inherent impl 示例

- **优先级：** P1
- **状态：** Open
- **类别：** 教学示例 / Rust 语言规则
- **证据文件：** `src/01-阶段0-入门基础/004-借用与引用规则.md`
- **证据位置：** “方法语法中的借用”代码片段。

### 证据

代码示例直接写出：

```rust
impl String {
    fn len(&self) -> usize { ... }
    fn push_str(&mut self, s: &str) { ... }
}
```

### 问题说明

`String` 是标准库定义的外部类型。Rust 不允许当前 crate 为外部类型定义 inherent impl。示例即使补齐函数体，也不能作为有效的固有方法实现。若意图说明 `&self` 和 `&mut self` 的方法接收者语法，应使用本地定义的示例类型，或明确说明这是伪代码并给出有效上下文。

## FR-004：将 Rust 整体类型系统概括为 Hindley–Milner 类型系统

- **优先级：** P2
- **状态：** Open
- **类别：** 概念解释 / 技术准确性
- **证据文件：** `src/01-阶段0-入门基础/002-变量类型函数控制流.md`
- **证据位置：** “Motivation：设计动机”中的“核心洞察”。

### 问题说明

章节称 Rust 的类型系统“基于 Hindley-Milner 类型推导”。这把局部类型推断与完整类型系统混为一谈。Rust 的类型系统还包含 Trait 约束、生命周期、关联类型、子类型关系及其他语言特性，不能被整体等同为经典 Hindley–Milner 类型系统。应将描述限定为类型推断机制受到统一/局部类型推断思想影响，而不是把整个类型系统归类为 HM。

## FR-005：生命周期错误示例的诊断代码和修复说明不准确

- **优先级：** P2
- **状态：** Open
- **类别：** 编译器诊断教学 / 技术准确性
- **证据文件：** `src/01-阶段0-入门基础/006-阅读编译器错误与常见编译错误.md`
- **证据位置：** “生命周期不匹配（E0106、E0499 等）”。

### 证据

示例函数签名为：

```rust
fn dangling() -> &str {
    let s = String::from("hello");
    &s
}
```

该签名没有提供返回引用所需的生命周期关系，首先涉及缺少生命周期说明（E0106）；E0499 对应可变借用冲突，并非此处悬垂返回引用的诊断代码。

### 问题说明

章节把不同类别的生命周期/借用诊断混在一起，削弱了“阅读错误代码并定位根因”的教学目标。此外，“返回拥有的值，或使用 'static 生命周期”作为修复方向需要更严格限定：局部 String 不能仅靠标注 `'static` 变成静态数据；只有引用真实静态存储期数据时才成立。当前字符串字面量示例本身正确，但文字说明过宽。

## FR-006：多个章节的小节编号和跨章引用仍残留旧课程编号

- **优先级：** P2
- **状态：** Open
- **类别：** 章节结构 / 导航一致性 / 维护性
- **验证依据：** 静态文件名、SUMMARY 和正文引用核对。

### 证据

- 第 006 章使用 05.5.1–05.5.5。
- 第 007 章使用 11.x；第 010–012 章使用 14.x–16.x。
- 第 017–024 章使用 18.x–25.x；第 025–027 章使用 37.x、38.x、40.x；第 030 章却使用 39.x。
- 第 019 章重复使用 20.4。
- 第 014 章仍将可恢复错误指向第 27 章；第 017 章提到当前章节体系中不存在的第 2 章 Hello World；第 022 章引用第 28、60 章，其中 028 没有对应文件且 060 实际为优雅关闭；第 025 章把线程章节指向第 52 章，而当前第 052 章是 async/await；第 039 章把 Weak 详细内容指向第 49 章，而当前第 049 章是 PhantomData；第 106 章仍把线程池基础指向第 88 章（当前为内存布局），第 107 章把异步 I/O 指向第 83 章（当前为 FFI），第 108 章把优雅关闭指向第 86 章（当前为 perf）；练习 README 又把练习序号直接当课程章节号，例如练习 01 写第 01 章，而实际对应第 002 章；总览映射也使用旧编号；linked-list.md 和 production-web-server.md 等项目说明仍引用旧工程路径；专题库和附录多章仍使用旧小节编号。

### 问题说明

这些编号和引用与当前章节文件名及 SUMMARY 不一致，显示部分章节正文仍沿用旧课程编号体系。它会让读者无法可靠地按编号定位后续知识，也会使项目先修条件、练习映射和跨章节导航失去可信度。需在全书范围统一核对，而不是只替换个别章节的数字。


## FR-007：枚举与模式匹配章节的可运行代码示例存在编译问题

- **优先级：** P1
- **状态：** Open
- **类别：** 教学示例 / 示例可验证性
- **验证依据：** 静态代码语义分析；未执行编译。

### 证据

1. 第 010 章“枚举实例化”标记为 playable 的代码块中，主动保留了未限定的 KeyPress('q')；该变体不在当前作用域中，后续正确写法不能抵消前一条语句的编译错误。
2. 第 011 章“绑定变量”代码块使用 println!("{:?}", state)，但 UsState 没有派生或实现 Debug。
3. 第 012 章先通过按值 match coin 消费非 Copy 枚举值，之后又在同一代码块中用 if let ... = coin 再次使用。
4. 第 012 章的 if let/else 代码块使用 Coin::Penny，但该代码块未定义 Coin。

### 问题说明

这些片段被标记为可运行示例，但静态检查可确认存在未解析名称、缺少 trait 实现或 use-after-move 等问题。它们直接位于枚举和模式匹配的基础教学中，会让学习者难以区分语言规则错误与示例自身缺陷。

## FR-008：模块路径、可见性和格式化宏示例违反 Rust 规则

- **优先级：** P1
- **状态：** Open
- **类别：** 教学示例 / 模块系统 / 语言规则
- **验证依据：** 静态语义审查。

### 证据

1. 第 019 章在 front_of_house::hosting 的嵌套函数中使用 super::serve_order()，但 serve_order 定义在 crate root；从 hosting 至 crate root 需要跨越两层父模块，当前路径少一层。
2. 第 020 章使用 fmt::format!("hello")，把 format! 宏写成 std::fmt 模块下的宏。标准库提供 std::fmt::format 函数，接收 fmt::Arguments；format! 是独立宏，二者不能按当前写法混用。
3. 第 021 章声称父模块中的函数可以访问 hosting/serving 子模块的私有项；Rust 的私有项可由定义模块及其后代访问，父模块不能反向访问子模块私有项。

### 问题说明

这些内容涉及 Rust 模块路径和可见性规则本身，而不是单纯的示例上下文缺失。若不修正，会使学习者形成相反的模块访问模型。

## FR-009：Fn 系列调用 trait 与 move 捕获语义解释错误

- **优先级：** P1
- **状态：** Open
- **类别：** Trait 系统 / 闭包 / 所有权语义
- **证据文件：** src/02-阶段1-核心建模/025-闭包与迭代器.md

### 证据

- 将 Fn、FnMut、FnOnce 称为“自动 trait（auto trait）”。
- 声称使用 move 后编译器强制所有权移动，即使闭包本身不需要所有权，并将其直接归类为 FnOnce。
- 将捕获方式与调用 trait 直接一一对应。

### 问题说明

Fn、FnMut、FnOnce 是闭包调用 trait，不是 Rust 术语中的 auto trait。它们表达闭包调用时对捕获环境的访问/消费方式。move 影响捕获变量如何进入闭包环境，但闭包实现哪个调用 trait 仍取决于闭包体如何使用这些捕获值；move 闭包并不必然是 FnOnce。当前解释混淆了捕获方式与调用语义。

## FR-010：String 与 &str 的存储位置模型不准确

- **优先级：** P2
- **状态：** Open
- **类别：** 内存模型 / 字符串 / 技术准确性
- **证据文件：** src/02-阶段1-核心建模/023-用字符串存储utf-8编码文本.md
- **证据位置：** “字符串类型概览”表格。

### 问题说明

表格将 String 的存储位置直接标为“堆”，将 &str 标为“栈或数据段”。这混淆了类型值本身和它引用的数据：String 值本身包含指针、长度和容量，存放在该值实际所在的位置；其 UTF-8 缓冲区通常在堆上。&str 是指针与长度的引用值，引用本身也可位于栈或其他位置，指向的数据位置取决于实际借用来源。该模型容易让学习者误以为 String 变量本身就存储在堆上。

## FR-011：Cargo 撤回恢复命令写成不存在的 cargo unyank

- **优先级：** P2
- **状态：** Open
- **类别：** Cargo 工具 / 命令准确性
- **证据文件：** src/02-阶段1-核心建模/030-cargo进阶与发布.md
- **证据位置：** “撤回发布（yank）”代码块。

### 问题说明

示例将恢复被撤回版本的命令写成 cargo unyank --vers 1.0.1。Cargo 使用 cargo yank --undo --vers <version> 撤销 yank；当前命令形式不正确，会使学习者无法按文档操作。

## FR-012：Cargo Workspace 依赖共享行为描述过于绝对

- **优先级：** P2
- **状态：** Open
- **类别：** Cargo / 依赖解析 / 工程模型
- **证据文件：** src/02-阶段1-核心建模/027-工作区.md
- **证据位置：** “在工作区中共享依赖”。

### 问题说明

章节称只需在各成员 Cargo.toml 中声明同一个第三方依赖，Cargo 就会下载并编译一次，所有成员共享。Workspace 共享 Cargo.lock 和目标目录，但并不保证不同成员的版本要求总能统一；依赖要求不兼容时，解析结果可能包含同一 crate 的多个版本。需要区分共享锁文件、依赖版本统一和 workspace.dependencies 集中声明。

## FR-013：let chains 的版本说明与示例不匹配

- **优先级：** P2
- **状态：** Open
- **类别：** 语言版本 / 控制流 / 技术准确性
- **证据文件：** src/02-阶段1-核心建模/012-if-let与while-let.md
- **证据位置：** “let 链（Rust 2021+）”。

### 问题说明

章节将 let chains 描述为 Rust 2021 引入、允许使用逻辑运算符组合多个 let 条件的语法，但给出的示例只是普通的 if/else if let 分支，没有演示逻辑运算符组合。版本/Edition 说明也未与仓库声明的 Rust 1.75.0 工具链约束建立关系。需要按实际稳定版本和 edition 规则重新说明，并提供真正的 let-chain 示例或移除该标题。

## FR-014：mdBook Playground 配置、安装说明与 CI 不一致

- **优先级：** P1
- **状态：** Open
- **类别：** mdBook 配置 / 代码展示 / CI
- **证据文件：** book.toml、README.md、.github/workflows/ci.yml
- **验证依据：** 静态配置审查；未运行 mdBook。

### 证据

1. book.toml 使用 [preprocessor.playground]。
2. README 安装说明写的是 cargo install mdbook-playbook。
3. CI 直接执行 mdbook build，但工作流没有显式安装 mdBook，也没有安装 README 所述的 mdbook-playbook。
4. mdBook 官方配置说明指出，[preprocessor.foo] 会调用名为 mdbook-foo 的外部预处理器；HTML Playground 的显示/运行选项属于 [output.html.playground] 配置。

### 问题说明

当前配置把外部预处理器声明与 HTML Playground 输出设置混用，且 README 安装名称与配置表对应的默认可执行文件名称不一致。CI 也没有显式安装 mdBook 和所需预处理器。若没有额外环境提供这些可执行文件，构建流程无法按文档声明的方式可靠运行。

### 验证限制

本 Finding 依据仓库配置和 mdBook 官方配置语义静态确认；本轮未执行 mdBook 构建，未确认实际运行时缺失命令的报错文本。


## FR-015：should_panic 测试预期文本与实际 panic 消息不一致

- **优先级：** P2
- **状态：** Open
- **类别：** 测试示例 / 示例正确性
- **证据文件：** src/03-阶段2-核心抽象/034-编写测试.md
- **验证依据：** 静态代码和字符串比较；未运行测试。

### 证据

第 034 章第一个 should_panic 示例要求 expected 文本为“Guess value must be less than or equal to 100”。后续 Guess::new 实现实际 panic 文本为“Guess value must be between 1 and 100, got ...”。

### 问题说明

should_panic(expected = "...") 会检查 panic 消息是否包含指定文本。当前预期字符串与实现中的 panic 消息不匹配，因此按该实现执行时测试会失败。示例需要统一预期文本或实际 panic 消息。

## FR-016：use super::* 的可见性范围解释不准确

- **优先级：** P2
- **状态：** Open
- **类别：** 模块可见性 / 测试组织
- **证据文件：** src/03-阶段2-核心抽象/034-编写测试.md、src/03-阶段2-核心抽象/035-测试的组织.md

### 证据

两章均将 use super::* 解释为导入父模块的“所有公有项”。

### 问题说明

子模块可以访问父模块中的私有项；use super::* 导入的是当前子模块从父模块路径可见的名称，并不局限于 pub 项。测试模块正是利用这一规则访问同一 crate 中的私有实现。当前解释会让学习者误以为单元测试无法访问父模块私有项。


## FR-017：结构体字段 Drop 顺序描述错误

- **优先级：** P1
- **状态：** Open
- **类别：** 内存管理 / 析构语义
- **证据文件：** src/04-阶段3-内存与并发/038-DropTrait运行清理代码.md
- **证据位置：** 45.4 Drop 顺序、结构体字段 Drop 顺序和小结。

### 证据

章节声称结构体字段按定义顺序的逆序释放，并以 MyStruct { a: A, b: B } 为例，声称先释放 b，再释放 a。

### 问题说明

Rust Reference 规定结构体字段按声明顺序析构；局部变量才按声明逆序析构。专题 S 的 Outer 示例又把字段 Drop 与外层 Drop 的顺序描述错误：若 Outer 实现 Drop，应先调用 Outer::drop 再析构字段；若未实现 Drop，则不存在 outer.drop()。章节把局部变量的逆序规则错误推广到结构体字段，导致示例输出顺序也相反。该错误会影响学习者对析构依赖和资源清理顺序的理解。

参考：Rust Reference - Destructors：https://doc.rust-lang.org/reference/destructors.html

## FR-018：Arc 引用计数内存顺序描述错误

- **优先级：** P1
- **状态：** Open
- **类别：** 并发 / 原子操作 / 内存模型
- **证据文件：** src/04-阶段3-内存与并发/039-RcTArcT实现1vN所有权机制.md
- **证据位置：** Arc 的原子计数与内存序。

### 证据

章节称 Arc 引用计数的 fetch_add/fetch_sub 默认使用 SeqCst。

### 问题说明

标准库 Arc 的引用计数实现并非默认 SeqCst。典型实现对强引用计数增加使用 Relaxed；减少引用计数使用 Release，并在最后释放时使用 Acquire fence 协调析构。将其描述为 SeqCst 会使学习者误解 Arc 的同步成本和内存序职责。

参考：
- Rust 标准库 Arc 实现：https://github.com/rust-lang/rust/blob/master/library/alloc/src/sync.rs
- Rustonomicon - Arc：https://doc.rust-lang.org/nomicon/arc-mutex/arc.html

## FR-019：Pin::get_mut 示例把 &mut T 错误地当作 Option

- **优先级：** P1
- **状态：** Open
- **类别：** 教学示例 / Pin API
- **证据文件：** src/04-阶段3-内存与并发/046-Pin与Unpin固定内存与自引用类型.md
- **证据位置：** Box::pin() 示例。

### 证据

示例写成 if let Some(mut inner) = x.as_mut().get_mut()。

### 问题说明

Pin::get_mut() 在 T: Unpin 时返回 &mut T，不返回 Option<T> 或 Option<&mut T>。当前模式匹配无法与 API 返回类型匹配，示例不能按当前写法编译。应直接使用返回的可变引用，并清楚说明该方法只适用于 Unpin 类型。

此外，本章把 Unpin 的定义简写为普通 trait 声明，遗漏其 auto trait 属性；需要确保教学定义与标准库概念一致。

## FR-020：Pin 与 Future 的移动保证概括过度

- **优先级：** P2
- **状态：** Open
- **类别：** Pin / Future / 语言语义
- **证据文件：** src/04-阶段3-内存与并发/046-Pin与Unpin固定内存与自引用类型.md

### 问题说明

章节多处把 Future 需要 Pin 表述成所有 Future 都必须固定后不可移动。Future::poll 的接口确实接收 Pin<&mut Self>，但 Unpin Future 可以通过 Pin::get_mut 获得可移动的 &mut Self；只有 !Unpin 类型才需要 Pin 提供不可移动保证。需要区分“poll API 使用 Pin”与“具体 Future 必然是 !Unpin、自引用且不可移动”。

## FR-021：mpsc 多生产者示例因原始 Sender 未释放而无法结束

- **优先级：** P1
- **状态：** Open
- **类别：** 并发示例 / 控制流
- **证据文件：** src/04-阶段3-内存与并发/042-消息传递通道.md、src/05-阶段4-高级系统编程/058-消息传递.md
- **证据位置：** 两章的多生产者接收循环代码块。

### 证据

代码克隆 tx1、tx2 并启动两个线程，随后执行 for received in rx；但主线程持有的原始 tx 没有在接收循环前 drop。

### 问题说明

Receiver 的迭代器会在通道关闭前持续等待。两个工作线程发送完成后，主线程的 tx 仍然存活，通道不会关闭，接收循环会继续等待而不能正常结束。阶段 4 第 058 章的第一个多发送者示例存在同样问题：原始 tx 保留在接收循环作用域中。正文说明“循环结束后主线程 tx 会丢弃”形成循环依赖：循环必须等 tx 丢弃才结束，但 tx 只有循环结束后才会离开作用域。

## FR-022：RefCell 运行时 panic 示例误标 compile_fail

- **优先级：** P2
- **状态：** Open
- **类别：** 文档代码块属性 / 运行时行为
- **证据文件：** src/04-阶段3-内存与并发/040-CellT与RefCellT内部可变性.md
- **证据位置：** “常见错误：借用仍然存活时再次可变借用”。

### 问题说明

代码块标记为 compile_fail，但正文明确说明该代码通常通过静态编译，运行到 borrow_mut() 时才因动态借用冲突 panic。compile_fail 表示预期编译失败，与此处的运行时错误模型不一致。应采用与实际验证目标匹配的代码块属性，并明确区分编译失败与运行时 panic。

## FR-023：static 初始化和线程安全条件说明错误

- **优先级：** P2
- **状态：** Open
- **类别：** 全局状态 / const evaluation / Send-Sync
- **证据文件：** src/04-阶段3-内存与并发/045-全局变量.md

### 证据

1. 章节称 static 的值可以是运行时计算结果，并将 Rust 1.79 的 const fn 扩展作为依据。
2. 章节称不可变 static 因为不可修改，所以可以安全地在多个线程间共享。

### 问题说明

static initializer 必须满足常量求值要求；const fn 扩展的是可在编译期求值的表达式能力，不是运行时初始化。需要运行时初始化时应使用相应的惰性初始化机制。

此外，static 项的类型必须满足 Sync。不可变绑定并不能使非 Sync 类型自动线程安全；内部可变性类型仍受 Send/Sync 规则约束。

## FR-024：Rc/Arc 章节的 Markdown 代码围栏包裹了正文标题

- **优先级：** P2
- **状态：** Open
- **类别：** Markdown 结构 / mdBook 呈现
- **证据文件：** src/04-阶段3-内存与并发/039-RcTArcT实现1vN所有权机制.md
- **证据位置：** 第 40–66 行附近。

### 证据

Arc 示例代码块从第 40 行开始，代码围栏直到第 66 行才关闭；中间第 61 行的“Arc 的原子计数与内存序”标题及其说明被包含在 rust,playable 代码块中。

### 问题说明

Markdown 解析器会把标题和说明当作代码块文本，而不是正常章节结构。Arc 原子计数说明因此不能按预期渲染，且代码块包含非 Rust 文本。需要在 Arc 示例结束处提前关闭代码围栏。

## FR-025：Pin 章节内部链接目标不存在

- **优先级：** P2
- **状态：** Open
- **类别：** 章节引用 / 导航
- **证据文件：** src/04-阶段3-内存与并发/046-Pin与Unpin固定内存与自引用类型.md

### 证据

以下相对链接按当前文件目录解析后均不存在：
- ../04-高级系统编程/24-async-await入门.md
- 专题库/Pin投影与异步状态机.md
- ../docs/unsafe-safety-contract-template.md

### 问题说明

这些链接仍使用旧目录结构或缺少正确的相对路径层级。读者无法通过章节中的相关阅读和安全契约链接到目标内容。需在全书交叉引用审查中统一修正。

## FR-026：thread::spawn 约束说明遗漏 Send

- **优先级：** P2
- **状态：** Open
- **类别：** 并发 / Trait bound / 教学完整性
- **证据文件：** src/04-阶段3-内存与并发/041-线程与并行.md

### 问题说明

章节只说明 spawn 闭包捕获值必须满足 'static，却没有说明闭包和返回值还需要满足 Send。'static 解决跨线程任务可能晚于当前栈帧结束的问题；Send 解决闭包环境和返回值跨线程转移的安全性。虽然第 044 章之后解释 Send，但第 041 章在讲解 spawn 基本约束时应明确完整边界，至少给出前向提示。

## FR-027：Deref coercion 的适用条件描述过宽且示例上下文缺失

- **优先级：** P2
- **状态：** Open
- **类别：** Deref / 类型转换 / 示例完整性
- **证据文件：** src/04-阶段3-内存与并发/037-通过DerefTrait将智能指针当作常规引用处理.md

### 证据

1. 章节将 Deref coercion 的适用场景列为函数/方法参数、赋值语句和 let 绑定，没有说明这些位置必须存在可确定的目标类型/强制转换点。
2. Rc<String> 示例调用 hello(&s)，但当前代码块没有定义 hello 函数。

### 问题说明

Deref coercion 不是在任意赋值或 let 绑定中无条件发生；它只在 Rust 定义的 coercion sites 且目标类型明确时发生。当前列表过于宽泛。标记为 playable 的 Rc 示例缺少 hello 定义，无法作为独立代码示例理解或执行。


## FR-028：macro_rules! 多表达式匹配器与卫生示例错误

- **优先级：** P1
- **状态：** Open
- **类别：** 声明式宏 / 语法匹配 / 宏卫生
- **证据文件：** src/05-阶段4-高级系统编程/064-声明式宏基础macro_rules!.md、src/05-阶段4-高级系统编程/065-声明式宏进阶.md

### 证据

1. 第 064 章 calculate! 的 matcher 使用逗号后接分号和表达式的重复模式，但调用形式使用逗号和 eval 前缀，二者不匹配。
2. 两章均使用 define_var!(x, 20) 说明宏卫生，声称宏内部绑定不会影响调用方 x，因此输出仍为 10。

### 问题说明

calculate! 的匹配器与调用形式不一致，无法匹配展示的调用。卫生示例中的标识符 x 来自调用方传入的 metavariable，保留调用方语法上下文；展开后 let x = 20 会在调用位置遮蔽原变量，后续输出应为 20，而不是 10。当前解释混淆了宏定义内部标识符与调用方传入标识符的卫生规则。

## FR-029：getter 声明式宏把字段标识符错误用作返回类型

- **优先级：** P1
- **状态：** Open
- **类别：** 宏展开 / Rust 类型系统
- **证据文件：** src/05-阶段4-高级系统编程/065-声明式宏进阶.md

### 证据

impl_getter! 接收 struct 和 field 两个 ident，却生成返回类型 &$field；例如 name 字段会生成 fn name(&self) -> &name。

### 问题说明

字段标识符不是字段类型。宏需要接收类型参数或从结构体语法树中解析字段类型；当前展开结果无法形成有效 Rust 类型。

## FR-030：属性宏使用与 Syn 2 不兼容的 Syn 1 API

- **优先级：** P1
- **状态：** Open
- **类别：** 过程宏 / 第三方 API / 编译正确性
- **证据文件：** src/05-阶段4-高级系统编程/070-类属性宏Attribute-like-macro.md

### 证据

代码导入 syn::AttributeArgs、syn::NestedMeta，并访问 MetaNameValue.lit。

### 问题说明

这些是 Syn 1 风格 API；Syn 2 移除了 AttributeArgs 和 NestedMeta，MetaNameValue 的值字段也由 lit 变为 value（Expr）。章节声明采用 Syn 2 的项目不能使用当前代码。需要统一到 Syn 2 的 Meta/Expr 解析方式。

## FR-031：derive helper attribute 的 skip 解析逻辑无法匹配示例语法

- **优先级：** P1
- **状态：** Open
- **类别：** 过程宏 / 属性解析 / 逻辑正确性
- **证据文件：** src/05-阶段4-高级系统编程/069-派生宏的输入输出与返回值.md

### 证据

宏声明 helper attribute 为 serialize_lite，字段示例使用 #[serialize_lite(skip)]；has_skip_attr 却只匹配 Meta::Path(path) 且 path.is_ident("skip")。

### 问题说明

实际字段属性是 Meta::List，其 path 为 serialize_lite，内部嵌套 skip。当前解析逻辑不会识别它，因而标记为 skip 的字段仍会被生成序列化代码。宏实现和文档展示的属性语法不一致。

## FR-032：parse_macro_input! 被错误地当成 Result 使用

- **优先级：** P1
- **状态：** Open
- **类别：** 过程宏 / Syn API / 错误处理
- **证据文件：** src/05-阶段4-高级系统编程/072-过程宏内部原理与调试.md

### 证据

章节使用 match parse_macro_input!(input as DeriveInput)，并尝试匹配 Ok(input) 和 Err(e)。

### 问题说明

parse_macro_input! 成功时直接返回解析后的节点；解析失败时会生成编译错误 TokenStream 并提前返回，不会返回 Result。当前示例与 066、068 章节对同一宏的正确说明矛盾，且不能按当前形式编译。

## FR-033：函数式过程宏对字符串字面量的 TokenStream 转换保留引号

- **优先级：** P2
- **状态：** Open
- **类别：** 过程宏 / TokenStream 解析
- **证据文件：** src/05-阶段4-高级系统编程/071-类函数宏Function-like-macro.md

### 问题说明

示例把 input TokenStream 直接 to_string()，再把所得 String 插入 quote!。当输入是字符串字面量时，TokenStream 的字符串表示包含语法引号；直接把它作为 String 插入会把这些引号作为内容保留，生成的 query 字符串与原字面量值不同。应解析 LitStr 并取其 value()。

## FR-034：Rust char 与 C char 的 ABI 映射错误

- **优先级：** P1
- **状态：** Open
- **类别：** FFI / ABI / 类型布局
- **证据文件：** src/05-阶段4-高级系统编程/076-基本类型互操作整数浮点数布尔值指针.md

### 问题说明

章节把 Rust char 直接映射为 C char。Rust char 表示 Unicode scalar value，宽度为 32 位；C char 是目标平台 C ABI 字符类型，通常为 8 位，二者不能直接按相同类型传递。i32 与 C int 也应优先通过 std::ffi::c_int 表达平台 ABI 对应关系，而不是假定所有目标平台的 int 都等于 Rust i32。

## FR-035：FFI 内存管理示例泄漏输入缓冲区并硬编码释放长度

- **优先级：** P1
- **状态：** Open
- **类别：** FFI / 内存所有权 / Unsafe
- **证据文件：** src/05-阶段4-高级系统编程/078-跨语言内存管理基础所有权转移与释放.md

### 证据

示例对 String 调用 mem::forget(input)，但文字说明 C 函数只读取输入且不负责释放；返回指针释放时又调用 free_string(result_ptr, 10)，长度 10 没有从 C API 返回或从结果中推导。

### 问题说明

如果 C 只在函数调用期间读取输入，Rust String 应保持存活至调用返回，之后由 Rust 正常释放，不需要 mem::forget。当前写法永久泄漏输入分配。返回指针释放时使用硬编码长度，则无法保证与 C 分配器实际分配长度/容量匹配，可能导致错误释放或内存破坏。FFI 所有权转移必须有明确长度、容量、allocator 和释放契约。

## FR-036：bindgen 将生成文件写入源码目录

- **优先级：** P2
- **状态：** Open
- **类别：** Cargo build script / 生成代码 / 可复现构建
- **证据文件：** src/05-阶段4-高级系统编程/079-bindgen自动生成Rust绑定.md

### 问题说明

示例把 bindgen 输出写入 src/bindings.rs。构建脚本应将生成产物写入 Cargo 提供的 OUT_DIR，并由源码通过 include! 引入；直接写入源码目录会使构建修改工作树、破坏只读源码包和并发构建隔离。

## FR-037：panic 穿越 extern C 边界被错误描述为 UB

- **优先级：** P2
- **状态：** Open
- **类别：** FFI / unwind ABI / 安全语义
- **证据文件：** src/05-阶段4-高级系统编程/082-复杂数据结构互操作结构体枚举回调函数.md

### 问题说明

章节把 Rust panic 穿过 extern C 边界直接描述为未定义行为。对于不允许 unwinding 的 ABI，Rust panic 试图向外展开时会导致进程 abort；外部异常穿过不允许 unwinding 的边界进入 Rust 才涉及 UB。教学应区分 Rust panic 和外部异常的方向及 ABI 行为。

参考：https://doc.rust-lang.org/nomicon/ffi.html#ffi-and-unwinding

## FR-038：to_string_lossy 实际执行严格 UTF-8 转换

- **优先级：** P2
- **状态：** Open
- **类别：** FFI / 字符串编码 / API 命名
- **证据文件：** src/05-阶段4-高级系统编程/083-FFI安全抽象封装为安全的RustAPI.md

### 证据

MyString::to_string_lossy 使用 CStr::to_str().ok()。

### 问题说明

to_str() 在内容不是有效 UTF-8 时返回错误；它不会进行 lossy 替换。方法名暗示返回带替换字符的 lossy 转换，实际行为却是严格校验并返回 Option。应改用真正的 lossy API，或将方法重命名为严格 UTF-8 转换。

## FR-039：repr(Rust) 字段重排被描述为稳定保证并虚构模块边界限制

- **优先级：** P1
- **状态：** Open
- **类别：** 内存布局 / 语言保证 / 性能
- **证据文件：** src/05-阶段4-高级系统编程/088-内存布局与数据局部性结构体排列缓存行.md

### 问题说明

章节称 Rust 编译器会自动重排 repr(Rust) 结构体字段以减少 padding，并称不能跨模块边界重排。repr(Rust) 的字段布局顺序不属于稳定语言保证；也不存在这里描述的模块边界限制。未使用 repr(C) 的 Bad/Good 示例不能保证按书中预期产生大小差异。应区分 repr(Rust) 未指定布局与 repr(C) 明确保证的 C 布局。

## FR-040：伪共享示例在同一代码块中重复定义 Counters

- **优先级：** P2
- **状态：** Open
- **类别：** 性能示例 / 代码正确性
- **证据文件：** src/05-阶段4-高级系统编程/088-内存布局与数据局部性结构体排列缓存行.md

### 证据

同一个 rust,playable 代码块先定义 struct Counters { count1, count2 }，随后再次定义同名 struct Counters { count1, _pad1, count2, _pad2 }。

### 问题说明

同一模块不能重复定义同名结构体。示例应拆成不同作用域/独立代码块，或为两种设计使用不同类型名。

## FR-041：Clone 被错误定义为深拷贝，Copy 被错误限定为简单标量类型

- **优先级：** P1
- **状态：** Open
- **类别：** 核心语义 / 性能 / Trait
- **证据文件：** src/05-阶段4-高级系统编程/091-Clone与Copy.md

### 证据

1. Clone 章节将 clone() 直接定义为深拷贝。
2. Clone/Copy 对比表将 Copy 适用类型限定为“仅简单标量类型”。
3. 同章前面却通过 derive(Copy, Clone) 为自定义 Point 结构体实现 Copy。

### 问题说明

Clone 的行为由具体类型实现决定，不保证深拷贝；Rc/Arc 的 Clone 就是增加引用计数并共享底层分配。Copy 也不限于简单标量，自定义结构体或枚举只要所有字段满足 Copy 规则且类型没有自定义 Drop，就可以实现 Copy。当前章节内部前后矛盾，并强化了错误的复制模型。

## FR-042：Tokio spawn 示例 Future 不满足 Send + 'static

- **优先级：** P1
- **状态：** Open
- **类别：** 异步 / Trait bound / 示例正确性
- **证据文件：** src/05-阶段4-高级系统编程/063-Tokio概览.md

### 证据

示例把借用局部 addr 和 cmd 的异步函数 Future 直接传入 tokio::spawn；函数返回 Result<String, Box<dyn Error>>。

### 问题说明

tokio::spawn 要求 Future 满足 Send + 'static，输出也必须 Send + 'static。当前 Future 捕获了局部借用，不能满足 'static；Box<dyn Error> 也不保证 Send。需要使用拥有所有权的数据（例如 String）并采用 Send 的错误类型（例如 Box<dyn Error + Send + Sync>），或避免将该 Future spawn 到多线程 runtime。

## FR-043：优雅关闭示例没有等待已启动的连接任务完成

- **优先级：** P2
- **状态：** Open
- **类别：** 异步工程 / 任务生命周期 / 关闭协议
- **证据文件：** src/05-阶段4-高级系统编程/060-优雅的关闭.md、src/06-阶段5-毕业工程实战/108-优雅关闭与清理.md

### 问题说明

完整服务器示例通过 tokio::spawn 启动连接任务，但没有保存 JoinHandle、使用 JoinSet 或其他任务跟踪机制；收到 shutdown 信号后仅 sleep 固定时长。固定延时不能证明所有连接任务已经完成，也不能保证任务中的资源已清理。虽然正文注明示例为简化实现，但“优雅关闭”目标需要明确指出真正的关闭协议必须停止接收、通知任务、等待任务完成并处理超时/强制终止。


## FR-044：TimerFuture 每次 poll 都创建新线程且没有测试唤醒行为

- **优先级：** P1
- **状态：** Open
- **类别：** Future 实现 / 并发资源管理 / 测试覆盖
- **证据文件：** src/05-阶段4-高级系统编程/52-future-waker执行器/timer_future_test.rs

### 证据

poll 在未到期时无条件 thread::spawn，线程 sleep 完整 duration 后 wake；结构体没有 started 标志或共享状态。唯一测试只断言 TimerFuture::new 保存了 duration。

### 问题说明

Future 可以在 Pending 后被多次 poll。当前实现每次 poll 都会创建一个新线程，造成重复线程和多次唤醒；若首次 poll 晚于创建时刻，线程仍睡完整 duration，导致唤醒延迟。测试没有覆盖 poll、Pending/Ready 转换或 Waker 行为，无法发现这些缺陷。该实现也与第 051 章更完整的 TimerFuture 设计不一致。

## FR-045：Unsafe Queue 的 test_drop 没有验证节点是否真正释放

- **优先级：** P2
- **状态：** Open
- **类别：** Unsafe 测试 / 资源释放 / 验收质量
- **证据文件：** src/05-阶段4-高级系统编程/51-unsafe-rust/unsafe_queue_test.rs

### 证据

test_drop 只创建 Queue、push 两个元素，然后在函数结束时让 Queue 离开作用域；没有断言、DropCounter 或其他资源释放观测机制。

### 问题说明

该测试即使 Queue::drop 未正确释放节点也可能通过，因此测试名称和注释所声称的“所有元素已释放”没有被验证。Unsafe Queue 示例还应明确记录 head/tail、节点唯一所有权和 Box::from_raw 接管次数等安全不变量。


## FR-046：Rc 持久化链表被描述为天然线程安全

- **优先级：** P1
- **状态：** Open
- **类别：** 并发 / Rc / Send-Sync
- **证据文件：** src/06-阶段5-毕业工程实战/101-持久化单向链表.md
- **证据位置：** 140.1 持久化数据结构的线程安全说明。

### 问题说明

章节称不可变数据天然线程安全，但本章实现使用 Rc<Node>。Rc 的引用计数不是原子的，Rc<T> 不实现 Send/Sync，不能跨线程共享。不可变性只说明数据不会通过普通可变引用修改，不会自动赋予类型 Send/Sync。需要区分单线程 Rc 结构共享与跨线程 Arc 结构共享。

## FR-047：自定义 Deque 泛型实现无法支持任意 T，且零容量会导致除零

- **优先级：** P1
- **状态：** Open
- **类别：** 数据结构 / 泛型约束 / 边界条件
- **证据文件：** src/06-阶段5-毕业工程实战/102-不咋样的双端队列.md

### 证据

1. new 和 resize 使用 vec![None; capacity] / vec![None; new_cap]，要求 Option<T>: Clone，但 impl<T> 没有 T: Clone 约束。
2. capacity=0 时 push 触发 resize，new_cap 仍为 0，之后索引计算对 buf.len() 取模，发生除零。
3. 概念表列出 peek_front/peek_back，但自定义实现没有实现这两个方法。

### 问题说明

当前泛型实现不能对任意 T 编译；即使增加 Clone 约束，零容量仍会触发运行时 panic。实现需要使用不要求 T: Clone 的初始化方式，并明确零容量扩容策略，同时补齐承诺的接口或修订教学目标。

## FR-048：Miri 安装、检测性质和验证结论说明不准确

- **优先级：** P1
- **状态：** Open
- **类别：** Unsafe 验证 / 工具使用 / 技术准确性
- **证据文件：** src/06-阶段5-毕业工程实战/104-Miri与栈借用.md、src/06-阶段5-毕业工程实战/105-生产级的双向unsafe队列.md

### 证据

1. 第 104 章称 Miri 在“编译期”检测 UB，但 Miri 是解释执行 MIR 的动态检测工具。
2. 安装示例 rustup component add miri 默认使用当前 toolchain；另一个 rustup nightly component add miri 也不是有效的 toolchain 选择语法。
3. 第 105 章称 Miri 没有报错就说明代码正确。

### 问题说明

Miri 不是静态证明器，也不是编译期 UB 分析器。它只能检查实际执行路径上被触发的操作，未报告错误不能证明未执行路径或所有可能输入均无 UB。安装命令应明确选择 nightly 工具链，并把 Miri 结果表述为动态检测证据，而不是正确性证明。仓库 rust-toolchain.toml 与 CI 也在 stable 1.75/stable 环境中请求 Miri，无法满足其 nightly 工具链要求。专题 Q 还把 -Zmiri-disable-isolation 放在 cargo miri test -- 后，未明确区分传给测试二进制的参数与 Miri 参数。

## FR-049：多线程 Web 服务器示例缺少 TcpStream 导入并遗漏 move 捕获

- **优先级：** P1
- **状态：** Open
- **类别：** 线程池 / 闭包捕获 / 示例编译正确性
- **证据文件：** src/06-阶段5-毕业工程实战/106-将单线程服务器变为多线程服务器.md

### 证据

1. 示例只导入 TcpListener，却在 handle_connection 参数中使用 TcpStream。
2. ThreadPool 的 Job 类型注释为 Box<dyn FnOnce() + Send + 'static>，但 pool.execute 使用 || 闭包捕获局部 stream，没有 move。

### 问题说明

当前代码缺少 TcpStream 导入。更重要的是，线程池任务要求 'static，普通闭包会借用局部 stream，不能满足 Job 的生命周期要求；应通过 move 将连接所有权转移给工作线程。当前示例无法按给出的线程池契约编译。


## FR-050：练习 07 模块可见性错误

- **优先级：** P1
- **状态：** Open
- **类别：** 模块系统 / 隐私规则 / 练习代码
- **证据文件：** src/exercises/07-模块组织/src/main.rs

### 问题说明

main 从 crate 根调用 front_of_house::serving::eat_at_restaurant，但 serving 模块是私有模块。crate 根不能通过该路径访问私有子模块，参考实现无法编译。

## FR-051：练习 09 read_to_string 调用参数错误

- **优先级：** P1
- **状态：** Open
- **类别：** 标准库 API / 错误处理 / 练习代码
- **证据文件：** src/exercises/09-错误处理链/src/main.rs

### 问题说明

代码导入 std::io::read_to_string，却以 reader 和 &mut String 两个参数调用。std::io::read_to_string 是单参数函数；双参数形式是 Read trait 的 read_to_string 方法，需导入 Read 并通过 reader.read_to_string(&mut buf) 调用。

## FR-052：练习 14 Rc::strong_count 参数类型错误

- **优先级：** P1
- **状态：** Open
- **类别：** 智能指针 / API 类型 / 练习代码
- **证据文件：** src/exercises/14-Rc-Arc-Weak/src/main.rs

### 问题说明

b、c 是 List 枚举值，不是 Rc<List>；把 &b、&c 传给 Rc::strong_count 与函数参数类型不匹配。该练习还没有实际使用 Weak，和练习名称及总览目标不一致。

## FR-053：练习 16 自引用指针在构造函数返回时悬垂

- **优先级：** P1
- **状态：** Open
- **类别：** Unsafe / Pin / 自引用安全
- **证据文件：** src/exercises/16-Pin自引用/src/main.rs

### 证据

构造函数在局部 SelfRef 值 s 上取得 &s.text 的地址，将其保存到 raw pointer 后按值返回 s；之后在 pin 之前就调用方法解引用该指针。

### 问题说明

返回 s 时允许移动其值，raw pointer 仍指向旧栈位置。之后再 Box::pin 不能修复已失效指针；类型也没有 PhantomPinned，因此仍为 Unpin，Pin 不会提供预期的不可移动保证。当前示例可能解引用悬垂指针，不能作为安全的 Pin 自引用练习。

## FR-054：练习 18 AtomicUsize 被第一次 move closure 消耗

- **优先级：** P1
- **状态：** Open
- **类别：** 并发 / 所有权转移 / 练习代码
- **证据文件：** src/exercises/18-原子操作/src/main.rs

### 问题说明

循环内的 move closure 捕获 AtomicUsize 本身。AtomicUsize 不实现 Copy，第一次 spawn 就把 counter 移入闭包，后续循环迭代和最终读取会使用已移动值。应通过 Arc<AtomicUsize> 共享原子计数器。

## FR-055：练习 21 Future poll 调用错误且缺少 futures 依赖

- **优先级：** P1
- **状态：** Open
- **类别：** Future API / Cargo 依赖 / 练习代码
- **证据文件：** src/exercises/21-Future手写/src/main.rs、src/exercises/21-Future手写/Cargo.toml

### 问题说明

代码使用 futures::task::noop_waker，但 Cargo.toml 没有 futures 依赖；同时把 Pin::new(...) 作为 Future::poll 的普通参数，而 poll 的接收者本身必须是 Pin<&mut Self>，唯一参数应是 &mut Context。当前调用形态不符合 Future API，且没有真实执行器驱动 Pending → wake → Ready。

## FR-056：练习 23 FFI 外部函数没有实现或链接来源

- **优先级：** P1
- **状态：** Open
- **类别：** FFI / 链接 / 练习工程
- **证据文件：** src/exercises/23-FFI绑定/src/main.rs、src/exercises/23-FFI绑定/Cargo.toml

### 问题说明

代码声明并调用自定义 C 函数 c_add，但工程没有 C 源文件、build.rs、链接库声明或其他提供该符号的库。即使 Rust 源码语法通过，链接阶段也无法解析该符号。

## FR-057：练习 28 使用的 Tokio/Futures 依赖没有声明

- **优先级：** P1
- **状态：** Open
- **类别：** 异步 / Cargo 依赖 / 练习工程
- **证据文件：** src/exercises/28-异步下载/src/main.rs、src/exercises/28-异步下载/Cargo.toml

### 问题说明

main.rs 使用 Tokio 和 futures API，但 Cargo.toml 没有对应 dependencies。README 还承诺 reqwest 和 semaphore，而当前代码使用 sleep 模拟下载和 join_all，没有真实 HTTP 请求或并发限流。

## FR-058：练习 30 泛型链表缺少 Display 约束

- **优先级：** P1
- **状态：** Open
- **类别：** 泛型 / Trait bound / 练习代码
- **证据文件：** src/exercises/30-泛型数据结构/src/main.rs

### 问题说明

代码在 impl<T> 中使用 println!("{}", self.elem)，要求 T: Display，但 impl 或 print 方法没有该约束。泛型实现无法通过类型检查。

## FR-059：练习总览承诺与参考实现不匹配

- **优先级：** P1
- **状态：** Open
- **类别：** 实践目标 / 练习设计 / 内容一致性
- **证据文件：** src/exercises/README.md 及练习 14、15、22–30 的 README/Cargo.toml/main.rs

### 证据与问题

- 练习 14 声称覆盖 Weak，代码没有使用 Weak。
- 练习 15 声称覆盖 Cell/RefCell，代码主要展示 RefCell。
- 练习 22 总览提到过程宏，代码只有 macro_rules!。
- 练习 23 声称 FFI 绑定，但没有 C 实现和 build.rs。
- 练习 24 声称 Criterion/perf，代码主要使用 Instant 手工计时。
- 练习 26 声称 TOML/JSON/Serde，实际是简单 key=value 解析。
- 练习 27 声称 Mutex 与 Atomic 对比，实际只实现 Arc<Mutex<usize>>。
- 练习 28 声称 reqwest 和 semaphore，实际使用 sleep 模拟下载，没有真实 HTTP 请求或并发限流。
- 练习 29 声称 compile_fail 诊断，错误代码被注释，没有可执行诊断任务。
- 练习 30 声称 Vec<T> 与 Box<dyn Trait> 对比，实际是泛型链表。

### 影响

练习总览无法准确说明学习者将练习的知识点，练习目标、README、依赖配置和参考实现之间缺乏一致性。

## FR-060：练习模板的构建命令与工程结构不匹配

- **优先级：** P2
- **状态：** Open
- **类别：** 练习模板 / 工程命令 / 导航
- **证据文件：** src/exercises/template.md

### 问题说明

模板建议执行 cargo build --example exercise-xx，但练习工程采用 src/main.rs 二进制目标，没有 examples/exercise-xx.rs。模板还链接到仓库不存在的 docs/exercise-solutions 目录。按模板创建或执行练习会得到错误的命令和失效的参考路径。


## FR-061：多份项目说明对应的 Cargo 工程仍是占位实现

- **优先级：** P1
- **状态：** Open
- **类别：** 项目实践 / 教学承接 / 工程完整性
- **证据文件：**
  - src/projects/config-parser/src/lib.rs
  - src/projects/data-pipeline/src/lib.rs
  - src/projects/ffi-redis-simplified/src/main.rs
  - src/projects/linked-list/v1-stack/src/main.rs
  - src/projects/linked-list/v2-box/src/main.rs
  - src/projects/linked-list/v3-rc/src/main.rs
  - src/projects/linked-list/v4-unsafe/src/main.rs
  - src/projects/linked-list/v5-double-ended/src/main.rs
  - src/projects/linked-list/v6-production/src/main.rs
  - src/projects/multi-threaded-file-processor/src/main.rs
  - src/projects/production-web-server/src/main.rs

### 证据

上述工程源码仍是 Cargo 模板 add 函数或 Hello World；对应项目说明却描述完整配置解析、数据管道、FFI Redis、六种链表、并发文件处理或生产级 Web 服务器。

### 问题说明

项目规格与工程源码严重脱节。学习者无法按说明完成项目，也无法从工程目录获得所承诺的参考实现或测试体系。项目状态必须明确区分规格文档、starter、阶段实现和完整参考实现。

## FR-062：CLI 项目实现与项目说明不一致且存在静态编译问题

- **优先级：** P1
- **状态：** Open
- **类别：** 项目目标 / Cargo 依赖 / 所有权
- **证据文件：** src/projects/cli-args-parser.md、src/projects/cli-args-parser/Cargo.toml、src/projects/cli-args-parser/src/main.rs

### 证据

1. README 要求手写参数解析、不使用 clap/serde、不做持久化；实际代码使用 Clap derive、Serde 和 todos.json 持久化。
2. main.rs 调用 serde_json，但 Cargo.toml 没有 serde_json 依赖。
3. 添加 Todo 时 description 被移动到 Todo 后又用于 println!。

### 问题说明

项目目标、依赖边界和实现不一致；缺失 serde_json 依赖及 use-after-move 还会导致代码无法编译。该项目目前不能作为阶段 0 手写参数解析器的可靠参考实现。



## FR-063：内联汇编专题的 pure 选项示例不满足 asm! 约束

- **优先级：** P1
- **状态：** Open
- **类别：** 内联汇编 / 示例正确性
- **证据文件：** src/专题库/A-内联汇编.md

### 证据

示例使用 asm!("nop", options(nostack, nomem, pure, preserves_flags))，没有任何输出操作数。

### 问题说明

asm! 的 pure 选项要求至少一个输出操作数，并且必须同时满足 nomem 或 readonly 的内存访问约束。当前示例没有输出操作数，不符合 asm! 的约束；此外三操作数 add 指令示例也应明确目标架构，不能作为跨架构通用汇编。

## FR-064：常见陷阱专题中的 Tokio spawn 与 String 借用示例错误

- **优先级：** P1
- **状态：** Open
- **类别：** 异步 API / Deref coercion / 示例诊断
- **证据文件：** src/专题库/D-常见陷阱速查表.md

### 证据

1. 示例将 tokio::spawn(move || { ... }) 写成普通闭包调用。
2. 示例把 String 直接传给 fn print(s: &str)，并声称会自动转换。

### 问题说明

tokio::spawn 接收 Future，不接收普通闭包；String 也不会在函数调用处自动借用成 &str，调用方应传递 &s。当前示例无法按注释所声称的原因展示错误，且“String 自动强制转换为 &str”的说明不准确。

## FR-065：编译错误专题错误否定函数返回类型对 parse 的类型推导

- **优先级：** P2
- **状态：** Open
- **类别：** 类型推导 / 教学解释
- **证据文件：** src/专题库/F-编译错误诊断指南.md

### 问题说明

专题称 fn parse_number(s: &str) -> i32 { s.parse().unwrap() } 无法推导 parse 目标类型。但函数返回类型 i32 会作为尾表达式的预期类型，约束 parse 的泛型返回类型，因此该代码可推导为 i32。专题把一个有效的推导场景误判为编译错误。

## FR-066：高级 Trait 专题把 Option<u32> 当作 Display 输出

- **优先级：** P2
- **状态：** Open
- **类别：** Trait / 格式化 / 示例正确性
- **证据文件：** src/专题库/J-高级Trait模式.md

### 问题说明

Counter::next() 返回 Option<u32>，示例使用 println!("{}", counter.next())。Option<u32> 实现 Debug，不实现 Display，应使用 {:?} 或显式处理 Some/None。

## FR-067：手写 Pin 投影在类型仍为 Unpin 时建立不安全固定保证

- **优先级：** P1
- **状态：** Open
- **类别：** Pin / Unsafe / 安全抽象
- **证据文件：** src/专题库/P-Pin投影与异步状态机.md

### 证据

手写投影通过 Pin::get_unchecked_mut 取得 &mut Self，再对字段调用 Pin::new_unchecked；示例结构体没有 PhantomPinned 或其他 !Unpin 成员。

### 问题说明

类型仍为 Unpin，安全代码可以通过 Pin::new 获得 Pin<&mut Self>，之后移动整个结构体。手写投影却对字段建立了固定地址承诺，导致安全方法可能制造无效 Pin。应使类型确实 !Unpin，并证明投影字段的固定不变量，或使用经过验证的 pin-project 宏。

## FR-068：高级方差专题把裸指针方差分类写错

- **优先级：** P1
- **状态：** Open
- **类别：** 类型系统 / Variance / Unsafe
- **证据文件：** src/专题库/R-变体与类型系统高级.md

### 问题说明

Rust 中 *const T 对 T 协变，*mut T 对 T 不变；专题表格却将 *mut T 标为逆变、将 *const T 标为不变。BadUnique<T> 的 *mut T 字段本身也使类型对 T 不变，不能用 PhantomData<T> 的协变性质推导整个结构体协变。

## FR-069：附录把 Send/Sync 错列为普通 derive Trait

- **优先级：** P2
- **状态：** Open
- **类别：** Trait 分类 / 参考资料
- **证据文件：** src/附录/C-可推导的Trait.md

### 问题说明

Send 和 Sync 是 auto traits，由编译器根据字段类型和负实现自动推导，不是通过普通 #[derive] 宏生成。将其列为可推导 derive Trait 会混淆 derive 与 auto trait 机制。

## FR-070：附录关键字和运算符清单不完整且存在语法误标

- **优先级：** P3
- **状态：** Open
- **类别：** 参考资料 / 语言索引
- **证据文件：** src/附录/A-关键字.md、src/附录/B-运算符和符号.md

### 问题说明

附录声称提供完整关键字清单，但遗漏部分严格/弱/保留关键字；运算符表也不是完整索引，并将 ![] 单独列作宏调用形式。宏调用需要宏名称，例如 vec![]。应按当前 Rust Reference 重新校对并标注 Rust edition。

## FR-071：附录开发工具配置混用 nightly-only rustfmt 选项与 stable 说明

- **优先级：** P2
- **状态：** Open
- **类别：** 工具链 / rustfmt / CI
- **证据文件：** src/附录/D-实用开发工具.md、rustfmt.toml

### 问题说明

rustfmt.toml 中 imports_granularity 和 group_imports 属于 nightly-only 配置；教程同时强调 stable 工具链，未说明这些选项在 stable 下不生效。附录 CI 示例仍使用已不再维护的 actions-rs/toolchain@v1，需更新为当前维护的 Rust toolchain action。

## FR-072：Rust 版本附录的“当前稳定版本”已经过时

- **优先级：** P2
- **状态：** Open
- **类别：** 版本信息 / 维护性
- **证据文件：** src/附录/E-版本.md

### 证据

附录将 Rust 1.99.1 标为当前稳定版本；Rust 官方在 2026-11-27 已发布 Rust 1.100.1。

### 问题说明

“当前稳定版本”是时间敏感信息，应标注更新时间并持续更新。当前版本表已落后于官方稳定版本。

参考：https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/


## FR-073：课程编号缺口、章节总数和 SUMMARY 导航重复不一致

- **优先级：** P2
- **状态：** Open
- **类别：** 课程导航 / 编号 / 信息架构
- **证据文件：** README.md、src/SUMMARY.md、src/projects/config-parser.md

### 证据

1. 当前编号章节文件共 107 个，编号范围 001–109，缺少 028 和 029；README 声称有 109 章。
2. config-parser 项目先修要求写为 027–030，包含不存在的 028、029。
3. SUMMARY 中 109 毕业验收重复出现两次。

### 问题说明

章节编号、实际文件数量、先修引用和导航结构不一致。若 028/029 是预留编号，应明确标注；否则应修复章节编号与引用。重复的毕业验收导航项应消除。

## FR-074：CI 调用 mdBook 构建但没有安装 mdBook 和 playground 预处理器

- **优先级：** P1
- **状态：** Open
- **类别：** CI / mdBook / 构建配置
- **证据文件：** .github/workflows/ci.yml、book.toml

### 问题说明

工作流直接调用 mdbook build，却没有安装 mdBook；book.toml 还声明 playground preprocessor，工作流也没有安装对应预处理器。当前 CI 没有完整构建依赖准备步骤，不能保证文档构建任务可执行。

## FR-075：根 CI 未覆盖独立练习 Cargo Workspace

- **优先级：** P2
- **状态：** Open
- **类别：** CI / 测试覆盖 / 练习工程
- **证据文件：** .github/workflows/ci.yml、src/exercises/Cargo.toml

### 问题说明

src/exercises/Cargo.toml 定义独立 workspace，但根 CI 只对根 workspace 执行 cargo test/clippy，没有单独调用练习 workspace。练习代码因此不在当前 CI 自动检查范围内。

## FR-076：练习库未进入 mdBook 导航，README 又指向不存在的 examples 目录

- **优先级：** P2
- **状态：** Open
- **类别：** 学习路径 / 可发现性 / 导航
- **证据文件：** src/SUMMARY.md、src/exercises/README.md、README.md

### 问题说明

src/exercises/README.md 未纳入 SUMMARY，mdBook 导航无法直接发现练习库；根 README 指向不存在的根目录 examples/，也没有提供 src/exercises 的正确入口。练习体系虽存在于仓库，但缺少可靠的课程导航入口。


## FR-077：额外的 17-练习目录未纳入练习索引或 Cargo Workspace

- **优先级：** P2
- **状态：** Open
- **类别：** 练习体系 / 目录组织 / 可发现性
- **证据文件：** src/exercises/17-练习/、src/exercises/README.md、src/exercises/Cargo.toml

### 问题说明

src/exercises 下除 01–30 编号练习外，还存在一个额外的 17-练习目录，包含 README、Cargo.toml 和源码；但它没有出现在练习总览，也没有列入练习 workspace members。当前仓库没有说明它是 starter 模板、旧版副本还是独立练习。

### 影响

学习者和维护者无法判断该目录是否属于正式练习体系，也无法从总览或 workspace 入口发现/执行它。应明确其定位，并同步目录、索引和 workspace 配置。
