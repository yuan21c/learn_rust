# A 批修订总结：核心抽象与内存模型

- 修订批次：A
- 所属全量审查批次：2026-12-01_213108
- 来源报告：[full-review.md](./full-review.md)
- 来源问题：[findings.md](./findings.md)
- 执行计划：[revision-plan-A.md](./revision-plan-A.md)
- 修订前 master HEAD：`d82af308af2aec0deb52923b63e302cbc1614f40`
- 修订时间：2026-12-01_230002（Asia/Shanghai）

## 1. 用户批准

用户已批准 A–D 分批修订计划，并明确批准本轮通过 GitHub API 创建提交、更新 `master`，作为 revision Skill 中 Git 只读限制的特例。

本批严格遵循 A 批文件范围；没有把 FR-001、FR-002 或 B/C/D 批任务并入本次修改。

## 2. 实际修改

### 031 泛型

从提纲补齐泛型函数、类型推导、结构体/枚举/方法、Trait bound、where、const 泛型、单态化及其权衡，并增加练习。

### 032 Trait

补齐 Trait 定义与实现、默认方法、Trait bound、impl Trait、关联类型、supertrait、静态/动态分发和 dyn compatibility 的基础边界。

### 033 生命周期

补齐生命周期动机、函数与结构体引用关系、省略规则、NLL、'static、类型生命周期约束和 HRTB 入门，强调标注不会延长数据存活时间。

### 040 Cell 与 RefCell

纠正 Cell<T> 需要 Copy 的错误说法；明确只有 get() 需要 T: Copy。补充非 Copy 类型替换/取出、Ref/RefMut 守卫作用域及 try_borrow 系列 API。

### 043 线程同步

修订 MutexGuard 生命周期和 Condvar 示例；使用谓词循环处理虚假唤醒；解释锁释放、通知和 join 的正确作用域；区分 Semaphore 与 WaitGroup。

### 044 Send 与 Sync

准确区分所有权跨线程移动与共享引用跨线程传递；修正 Cell/RefCell 的 Send 条件；解释 Arc 的原子引用计数不等于内部 T 自动线程安全。

### 048 Atomic

区分原子性与跨线程同步；解释 Relaxed、Acquire、Release、AcqRel、SeqCst；补充 compare_exchange 的成功/失败顺序约束。

### 049 PhantomData

补充逻辑拥有/借用标记、drop check、变异性和 auto trait 影响；将未定义 pop 的旧示例替换为有明确容量和安全不变量的教学容器示例。

### 050 Unsafe Rust

按五类 unsafe 操作组织内容；修正 union 字段读取的过度绝对化描述；补充 MaybeUninit、mem::forget、unsafe trait/impl、安全契约和 Miri 的能力边界。

## 3. 问题状态

| 问题 | 本批结果 | 当前状态 |
|---|---|---|
| FR-003 | 031–033 的基础教学内容已补齐 | Fixed（尚待编译和后续审查确认） |
| FR-004 | Cell/RefCell、Mutex/Condvar、Semaphore/WaitGroup 关键语义已修订 | Fixed（尚待编译和后续审查确认） |
| FR-007 | PhantomData、容器析构和 Unsafe 关键语义已修订 | Fixed（尚待编译、Miri 和后续审查确认） |
| FR-012 | 已处理 Atomic 内存序表述；Move/Copy、数组布局、Future/Pin 等仍需其他批次处理 | Open（部分处理） |

Fixed 表示修订已写入，不代表已获得完整验证；在编译、测试及后续审查确认前，不将这些问题标记为 Resolved。

## 4. 验证结果

静态检查及未执行项详见 [2026-12-01_230002-verification.md](./2026-12-01_230002-verification.md)。

当前环境缺少 rustc、cargo 和 mdbook，因此没有执行代码编译、测试、Miri、链接检查或 mdBook 构建。不得将静态复核表述为这些验证已通过。

## 5. 范围与剩余事项

- 本批未修改计划外教程文件。
- 本批未修改 Cargo 配置、工具链配置、README、项目文件、Agent 配置或 Skill。
- 046/047 仅作辅助核对，没有修改；其中 Miri 工具链说明与 FR-001 的关系留在原计划范围之外，不在 A 批扩展处理。
- FR-012 仍需后续批次继续处理。
- 后续 B 批按已批准计划处理异步、过程宏与性能示例；C、D 批仍保持原顺序和范围。

