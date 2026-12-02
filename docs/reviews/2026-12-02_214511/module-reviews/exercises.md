# 练习体系审查：独立练习工程

- 批次：2026-12-02_214511
- 基线：2388a40339d5f390c3219a2096821a7770d43d90
- 审查对象：src/exercises/ 下 30 个编号练习、一个额外的 17-练习目录及集合级文件，共 97 个文件
- 审查状态：Completed（静态内容审查）
- 运行验证：未执行 Cargo、测试或示例运行。

## 1. 练习体系结构

每个编号练习通常由 README.md（任务说明）、Cargo.toml 和 src/main.rs（参考实现）组成；集合级文件包括 README、Cargo workspace、Cargo.lock 和 template.md。

README 提供了具体任务，main.rs 作为参考答案，因此“源文件已经有完整实现”本身不是缺陷。主要问题是：部分参考实现存在编译错误或 Unsafe 语义错误；目录 README 的课程章节编号与实际章节不一致；总览中若干练习承诺的知识点没有在实现中体现；模板构建命令与工程结构不匹配。

## 2. 练习内容与章节映射

### 2.1 章节编号一致性

- 单个练习 README 普遍把练习序号直接写成课程章节号，例如练习 01 写“第 01 章”，而实际对应章节为 002。
- 总览 README 的阶段映射也使用旧编号。例如结构体、枚举、模块、集合、错误处理、Trait、生命周期、Box/Rc/Pin、异步、宏、FFI 和性能练习的映射与当前 SUMMARY 中章节号不一致。
- main.rs 注释中的实际章节号与 README 不一致，造成三处信息来源冲突。
- 统一纳入 FR-006。

### 2.2 练习目标与实现不匹配

总览 README 对练习的承诺与部分参考实现不一致：

| 练习 | 总览承诺 | 实际实现 |
|---|---|---|
| 14 Rc/Arc/Weak | Rc、Arc、Weak | 未实际练习 Weak，且 Rc::strong_count 参数类型错误 |
| 15 Cell/RefCell | Cell 与 RefCell | 主要展示 RefCell，缺少 Cell 对比 |
| 22 宏编写 | 声明式宏与过程宏 | 仅有 macro_rules! 示例 |
| 23 FFI 绑定 | C 互操作/绑定 | 只有 extern 声明，没有 C 实现或 build.rs |
| 24 性能基准 | Criterion/perf | 主要是手工 Instant 计时 |
| 26 配置解析 | TOML/JSON/Serde | 实际是简单 key=value 解析 |
| 27 并发计数器 | Mutex 与 Atomic 对比 | 只实现 Arc<Mutex<usize>> |
| 28 异步下载 | reqwest、并发限制/semaphore | 使用 sleep 模拟下载和 join_all，没有实际 HTTP 下载或 semaphore |
| 29 错误诊断 | 编译错误/compile_fail 诊断 | 多个错误代码被注释，没有形成可执行诊断任务 |
| 30 泛型数据结构 | Vec<T> 与 Box<dyn Trait> | 实际是泛型链表，且存在 Display bound 编译错误 |

这些练习的任务描述可能仍有教学价值，但当前实现不足以兑现总览中承诺的目标。统一登记为 FR-059。

## 3. 逐项静态代码审查

### FR-050：练习 07 模块可见性错误

src/exercises/07-模块组织/src/main.rs 从 crate 根访问 front_of_house::serving::eat_at_restaurant，但 serving 模块声明为私有。父模块的私有子模块不能从 crate 根通过该路径访问，示例不能编译。

### FR-051：练习 09 read_to_string 调用参数错误

src/exercises/09-错误处理链/src/main.rs 导入 std::io::read_to_string，并以 reader 与可变 String 两个参数调用。std::io::read_to_string 是接收一个 Read 参数并返回 String 的函数；双参数形式属于 Read trait 的 read_to_string 方法，需要通过 reader.read_to_string(&mut buf) 调用并导入 Read trait。

### FR-052：练习 14 Rc::strong_count 参数类型错误

src/exercises/14-Rc-Arc-Weak/src/main.rs 的 b、c 是 List 枚举值，不是 Rc<List>；将 &b、&c 传给 Rc::strong_count 与函数签名不匹配。该练习还没有实际使用 Weak，和目录名/总览目标不符。

### FR-053：练习 16 自引用指针在构造函数返回时悬垂

src/exercises/16-Pin自引用/src/main.rs 在局部 SelfRef 值 s 尚未返回时取得 &s.text 的地址，将其存入 raw pointer 后再按值返回 s。返回过程允许移动 s，指针仍指向旧栈位置。代码在 pin 之前就解引用该指针；随后 Box::pin 也不能修复已经失效的地址。类型没有 PhantomPinned，因此即使获得 Pin<Box<SelfRef>>，SelfRef 仍为 Unpin，Pin 不会提供预期的不可移动保证。

这是 Unsafe/Pin 教学中的实质性安全错误。

### FR-054：练习 18 AtomicUsize 被第一次 move closure 消耗

src/exercises/18-原子操作/src/main.rs 在循环内使用 move closure 捕获 AtomicUsize 本身。AtomicUsize 不实现 Copy，第一次 spawn 就把 counter 移入闭包，后续循环迭代和最终读取都会使用已移动值。应共享 Arc<AtomicUsize> 并为每个线程 clone Arc。

### FR-055：练习 21 Future poll 调用错误且缺少 futures 依赖

src/exercises/21-Future手写/src/main.rs 使用 futures::task::noop_waker，但 Cargo.toml 没有 futures 依赖；同时把 Pin::new(...) 作为 Future::poll 的普通参数，而 poll 的接收者本身必须是 Pin<&mut Self>，唯一参数应是 &mut Context。当前调用形态不符合 Future API，且没有真实执行器驱动 Pending → wake → Ready。

### FR-056：练习 23 FFI 外部函数没有实现或链接来源

src/exercises/23-FFI绑定/src/main.rs 声明并调用自定义 C 函数 c_add，但项目没有 C 源文件、build.rs、链接库声明或其他提供该符号的库。即使 Rust 源码语法通过，链接阶段也无法解析该符号。

### FR-057：练习 28 使用的 Tokio/Futures 依赖没有声明

src/exercises/28-异步下载/src/main.rs 使用 Tokio 和 futures API，但 Cargo.toml 没有对应 dependencies。README 还承诺 reqwest 和 semaphore，而当前代码使用 sleep 模拟下载，没有真实 HTTP 请求和并发限流。

### FR-058：练习 30 泛型链表缺少 Display 约束

src/exercises/30-泛型数据结构/src/main.rs 在 impl<T> 中使用 println!("{}", self.elem)，要求 T: Display，但 impl 或 print 方法没有该约束。泛型实现无法通过类型检查。

### FR-059：练习总览承诺与参考实现不匹配

证据：src/exercises/README.md 及练习 14、15、22–30 的 README/Cargo.toml/main.rs。

除第 2.2 节列出的目标差异外，练习 26 没有 TOML/JSON/Serde，练习 27 没有 Atomic 对比，练习 28 没有 reqwest/semaphore，练习 29 没有可执行 compile_fail 案例，练习 30 没有 Vec 与 Box<dyn Trait> 对比。课程总览因此无法准确说明学生实际会练到什么。

## 4. 集合级文件与模板

### 4.1 额外的 17-练习目录

src/exercises/ 下存在 01–30 编号练习之外的 17-练习目录，含 README、Cargo.toml 和 main.rs，但它未列入 root exercise README，也未列入 src/exercises/Cargo.toml 的 workspace members。需要确认它是学生 starter、旧版副本还是临时模板。当前按纳入范围审查，登记为待澄清对象。

### 4.2 模板构建命令

template.md 建议使用 cargo build --example exercise-xx，但每个练习工程采用标准 src/main.rs 二进制目标，并没有 examples/exercise-xx.rs。该命令与模板工程结构不匹配。模板还指向 docs/exercise-solutions 下的参考解路径，而仓库不存在该目录。登记为 FR-060。

### 4.3 验收方式

多数练习有任务清单和参考实现，这是合理的教学结构；但参考实现末尾的“编译通过/运行通过”打印只是固定输出，不构成断言或自动验收。建议未来对关键行为补充单元测试或可验证断言，并让 README 的验收标准指向这些行为，而不只是要求程序运行。

## 5. 练习体系结论

练习库的分阶段覆盖面较广，任务说明与参考实现分离的形式有价值。但课程映射需要统一，练习目标和实现需要对齐，若干参考实现存在直接编译错误，Pin 自引用练习甚至包含无效指针解引用风险。

30 个练习大多是单文件、少依赖的短练习，符合“短小练习优先靠近章节正文”的评估原则；少数涉及 Tokio、FFI 或多文件工程的练习才更有理由保留独立 Cargo 工程。是否迁移应在架构建议阶段逐项判断，本阶段不实施迁移。
