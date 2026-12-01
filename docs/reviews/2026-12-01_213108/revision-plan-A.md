# 修订计划 A：核心抽象与内存模型

- 对应问题：FR-003、FR-004、FR-007、FR-012
- 前置批次：无；后续批次：B
- 状态：**待用户批准执行**

## 1. 目标

补齐泛型、Trait 和生命周期的基础教学，并修正内部可变性、同步原语、Send/Sync、Atomic、PhantomData 与 Unsafe 的关键语义。统一相关章节中的所有权、借用、类型约束和内存模型表述。

## 2. 计划修改文件

| 文件 | 修改目标 |
|---|---|
| src/03-阶段2-核心抽象/031-泛型参数化多态与单态化.md | 从提纲补齐泛型动机、语法、类型/生命周期/const 参数、约束、单态化、常见错误和练习 |
| src/03-阶段2-核心抽象/032-Trait共享行为与动态分发.md | 系统讲解 Trait 定义/实现、trait bound、where、关联类型、默认方法、trait object、静态/动态分发及对象安全边界 |
| src/03-阶段2-核心抽象/033-生命周期借用检查器的时间维度.md | 补齐借用关系、生命周期标注、省略规则、泛型生命周期、'static 及常见编译错误 |
| src/04-阶段3-内存与并发/040-CellT与RefCellT内部可变性.md | 纠正 Cell 的 Copy 限制误解；解释 UnsafeCell、运行时借用检查及 RefCell 借用作用域 |
| src/04-阶段3-内存与并发/043-线程同步锁Condvar和信号量.md | 修正 Condvar 等待/通知与锁作用域；区分 Mutex、Condvar、Semaphore、WaitGroup 的语义和用途 |
| src/04-阶段3-内存与并发/044-Send与Sync与线程安全.md | 准确解释 Send/Sync 自动派生、共享引用和内部可变性约束，修正跨线程共享示例 |
| src/04-阶段3-内存与并发/048-Atomic原子操作与内存顺序.md | 区分原子性与同步；准确说明 Ordering 的保证和适用场景 |
| src/04-阶段3-内存与并发/049-PhantomData所有权标记.md | 解释 PhantomData 对型参、所有权、变异性和自动 trait 的影响；修复 MyVec Drop 示例和未定义的 pop |
| src/05-阶段4-高级系统编程/050-不安全Rust五种兵器与unsafe块.md | 按安全不变量讲解裸指针、初始化、引用有效性、union、析构、mem::forget 和 unsafe 操作边界 |

辅助核对：002、003、004、046、047 对应章节。只有发现直接矛盾或必要的先修/引用缺失时才修改。

## 3. 实施步骤

1. 读取目标文件及相邻前置/后续章节，确认问题仍存在。
2. 补齐 031–033：先讲问题与动机，再讲规则和机制；加入递进示例、常见编译错误和练习。
3. 修订 040：明确 Cell<T> 不要求 T: Copy；解释 get/set 与复制/移动差异；将 RefCell 冲突示例拆分作用域，展示 borrow/borrow_mut 的运行时规则。
4. 修订 043：以正确的 MutexGuard 和 Condvar wait 循环为基础；解释虚假唤醒、谓词循环、通知时机和锁保护；区分计数信号量与任务完成计数。
5. 修订 044：区分 Send（跨线程移动）和 Sync（跨线程共享引用）；检查 Arc、Mutex、裸指针及相关示例的 trait 约束。
6. 修订 048：用可推演示例解释 Relaxed、Acquire/Release、SeqCst 的保证；不将原子操作误写成自动保护普通数据。
7. 修订 049：核对 PhantomData 对拥有关系、drop check、variance 和 auto traits 的影响；修复容器析构逻辑。
8. 修订 050：逐项陈述 unsafe 操作要求的安全不变量；区分“编译器不检查”与“行为合法”；准确解释 union、mem::forget、裸指针和析构。
9. 回查辅助章节，检查术语、示例与新内容一致性。
10. 执行适用验证并更新问题状态。

## 4. 教学与代码约束

- 031–033 必须从基础概念讲起，不能假设读者已掌握尚未讲授的 Trait bound 或生命周期标注。
- 重要机制按需解释 Problem、Motivation、Mechanism、Usage、Trade-offs、Practice，不机械套用模板。
- 示例尽量短小、可编译，并明确预期结果；编译失败示例应说明原因。
- Unsafe 示例必须明确安全前提与调用方责任。
- 不将标准库实现细节误写成语言层面的稳定保证。

## 5. 验收标准

- 031、032、033 具备完整、连贯、可支撑后续章节的核心教学内容。
- Cell 不再被描述为只能容纳 Copy 类型；RefCell 示例不存在借用作用域错误。
- Condvar 使用谓词循环并正确处理锁与等待；Mutex/Condvar/Semaphore/WaitGroup 语义不混淆。
- Send 与 Sync 的定义及示例满足 Rust trait 约束。
- Atomic 准确区分原子操作、内存顺序和普通内存访问。
- PhantomData 和 MyVec 示例定义完整，所有权/析构逻辑自洽。
- Unsafe 章节的安全不变量、union、裸指针和 mem::forget 解释准确。
- 可执行示例通过适当编译/测试；适用的 Miri、链接检查和 mdBook 构建结果有记录。

## 6. 验证

按仓库现有结构选择可运行命令，不修改配置迁就验证。记录示例编译/测试、适用的 Miri 检查及限制、Markdown 链接和章节引用检查、mdBook 构建结果。工具缺失或无法运行时标记 Unverified 并说明原因。
