# 补充知识体系审查：专题库与附录

- 批次：2026-12-02_214511
- 基线：2388a40339d5f390c3219a2096821a7770d43d90
- 审查对象：专题库 A–S 共 19 份 Markdown，附录 A–E 共 5 份 Markdown
- 审查状态：Completed（静态内容审查）
- 运行验证：未执行代码运行、Miri 或 mdBook 构建。

## 1. 专题库总体评价

专题库覆盖内联汇编、String/str、切片、常见陷阱、生命周期诊断、编译错误、类型错误、借用错误、高级类型、Trait、闭包、Move、NLL、Eq/PartialEq、指针、Pin 投影、别名模型、变体与方差、Drop Check 等主题。

作为按需深入阅读的补充材料，主题范围较完整；部分专题对主线概念提供了更深入的诊断和模型解释。但目前存在三类问题：

1. **与主线内容重复：** Move/Copy/Clone、String/str、Slice、NLL、指针、Pin、Miri、性能和 FFI 等主题与正文多章重叠。
2. **引用和编号陈旧：** 专题内部仍保留旧章节号和旧小节编号，部分阅读时机指向当前章节不对应的编号。
3. **专题示例准确性不均衡：** 部分诊断示例本身存在编译错误或错误解释，容易让学习者记住错误的编译器规则。

## 2. 专题逐项审查

### A 内联汇编

- 覆盖 asm! 操作数、寄存器、选项和 CPUID 等场景。
- options(pure) 示例没有输出操作数；Rust inline asm 的 pure 约束要求至少一个输出，并且需要 nomem 或 readonly 条件，当前示例不符合约束。
- add {0}, {1}, {2} 是特定架构的指令形式，但章节没有明确目标架构或条件编译，不能作为通用示例。
- 登记 FR-063。

### B String 与 str

- String、str、&str、UTF-8 和切片关系解释总体清楚。
- 将 &str 的存储位置直接标为“栈（引用）”会使学习者误以为引用类型固定存放在栈上；引用值本身可存在于局部变量、结构体字段、堆分配对象或其他存储位置。应区分引用值与被引用数据的存储位置。
- Clone/Move 描述需要与专题 L 和正文 003、090、091 统一。

### C 切片深度解析

- 覆盖切片胖指针、边界、字符串切片和数组切片，整体合理。
- 同样应避免把引用或切片引用的存储位置固定描述为栈。
- &[T] 的指针和长度模型有教学价值，但应区分语言层面的宽指针语义与具体 ABI 布局。

### D 常见陷阱速查表

- 覆盖所有权、借用、生命周期、Rc 循环、阻塞异步、Send/Sync 等常见误区。
- String 到 &str 示例把 String 直接传给接收 &str 的函数并称会自动转换；函数参数不会自动替调用者借用 String，应传 &s。
- Tokio 示例使用 tokio::spawn(move || { ... })，但 tokio::spawn 接收 Future，不接收普通闭包；当前示例无法演示其注释所声称的 Send 问题。
- 登记 FR-064。

### E 生命周期错误诊断

- 覆盖返回局部引用、结构体生命周期参数和可变借用冲突，诊断方向总体准确。
- 需检查错误代码、修正代码与错误原因是否在同一上下文，避免片段缺少类型定义。

### F 编译错误诊断

- 将函数返回类型写为 i32 的 fn parse_number(s: &str) -> i32 { s.parse().unwrap() } 说成无法推导 parse 目标类型，是错误的。函数返回类型的预期类型可以反向约束尾表达式，从而推导 parse::<i32>()。
- 登记 FR-065。

### G 类型错误诊断

- 覆盖 parse、collect、Default 等泛型推导问题。
- f64::from_str 示例需确保导入 FromStr trait；当前展示的片段若没有导入，不能直接作为可编译示例。

### H 借用错误诊断

- 覆盖共享/可变借用、NLL、结构体字段和 RefCell。
- 将借用规则说成“恰好一个可变引用”不准确，应是“任意数量共享引用，或最多一个可变引用”。
- 某些 NLL 例子应确保旧引用在新借用期间仍被使用，否则编译器可能在最后一次使用后结束借用，不能稳定展示冲突。

### I 高级类型系统

- 覆盖 DST、Never、Newtype 等主题。
- Newtype 的零成本抽象不代表 ABI 布局自动与内部类型相同；需要跨 FFI 或要求相同布局时，应明确 repr(transparent) 的作用。

### J 高级 Trait 模式

- 覆盖 Iterator、Debug、Add 和默认泛型参数。
- Counter 示例将 Option<u32> 直接用 {} 输出；Option<u32> 不实现 Display，应使用 Debug 格式 {:?} 或解包后输出。
- 登记 FR-066。

### K 高级函数与闭包

- 覆盖函数指针、闭包捕获、Fn/FnMut/FnOnce 和高阶函数，整体教学方向合理。

### L Move 语义深度

- 再次把 Move 描述为“只移动指针”，并把 Clone 定义为显式深拷贝；这会把 String 的典型实现推广为通用语言语义。
- Copy 的范围又被限定为简单标量类型，与同章自定义 Point derive Copy 的示例矛盾。
- 合并更新 FR-002 和 FR-041。

### M NLL 深度解析

- 对最后一次使用、借用结束和两阶段借用有较深入讨论。
- 示例需明确区分语言保证与当前编译器接受的具体借用范围。

### N Eq 与 PartialEq

- 对 Eq 的自反性要求、浮点 NaN 和 PartialEq 的适用性解释总体准确。

### O 指针体系深度

- 覆盖引用、裸指针、NonNull、Box 和指针元数据。
- 应继续区分引用的有效性约束与裸指针的可空/未对齐能力，不将指针布局简化成所有类型都相同的单字宽值。

### P Pin 投影与异步状态机

- Pin 投影的概念和 pin-project 宏方向有价值。
- 手写投影示例通过 get_unchecked_mut 取得 &mut Self，再对字段调用 Pin::new_unchecked，但示例类型没有 PhantomPinned 或其他 !Unpin 约束。由于该类型仍为 Unpin，安全代码可以移动它，手写投影却对字段建立固定地址承诺，构成不安全抽象。
- 登记 FR-067。

### Q 别名模型与 Miri 实战

- 对 Miri、Stacked Borrows 和指针标签的介绍有助于理解 Unsafe。
- 应明确 Stacked Borrows 是 Miri 使用的实验性别名模型，不是完整、最终的 Rust 语言规范。
- Miri 参数示例把 -Zmiri-disable-isolation 放在 cargo miri test -- 后面，容易将参数传给测试二进制，而不是 Miri；Miri 参数应通过 MIRIFLAGS 或正确的 cargo-miri 参数入口传递。
- 更新 FR-048。

### R 变体与类型系统高级（方差）

- 方差矩阵存在关键错误：*const T 对 T 协变，*mut T 对 T 不变；章节却把 *mut T 列为逆变、把 *const T 列为不变。
- BadUnique<T> 使用 *mut T 作为字段，字段本身已使整体对 T 不变；不能仅凭 PhantomData<T> 的协变就称该结构体协变。
- 登记 FR-068。

### S 析构检查与 PinDrop

- Drop Check 与字段析构主题有价值。
- Outer 示例没有实现 Drop，却注释为先执行 outer.inner.drop 再执行 outer.drop；该描述不成立。若 Outer 实现 Drop，先调用 Outer::drop，再按声明顺序析构字段；若 Outer 没有 Drop 实现，则不存在 outer.drop()。
- 该问题与 FR-017 的析构顺序主题相关，补充其证据范围。

## 3. 附录审查

### A 关键字

- 作为快速参考表有价值，但声称覆盖所有 Rust 关键字时，当前列表遗漏了部分严格、保留或弱关键字，例如 Self、union 等。
- 需要按当前 Rust Reference 的分类完整校对，而不是把历史版本列表当作完整表。

### B 运算符和符号

- 作为速查表有用，但分类和覆盖并不完整。
- 将 ![] 单独列作宏调用形式不准确；宏调用需要宏名称，例如 vec![]。
- ?、范围运算符等常见语法应纳入完整索引。

### C 可推导的 Trait

- 将 Send 和 Sync 放入 derive 可推导 Trait 清单不准确。Send/Sync 是 auto traits，由编译器根据字段类型和负实现自动推导，不是通过普通 derive 宏生成。
- 登记 FR-069。

### D 实用开发工具

- 提供 Cargo、rustfmt、Clippy 和 CI 建议，具有实践价值。
- rustfmt.toml 中的 imports_granularity、group_imports 属于 nightly-only rustfmt 配置；若教程要求 stable 工具链，必须说明这些设置在 stable 下不生效或需要 nightly。
- 示例使用 actions-rs/toolchain@v1，已不是当前推荐的 Rust GitHub Actions 设置方式；建议更新到仍维护的 action。

### E 版本

- 文档把 Rust 1.99.1 标为当前稳定版本，但官方 Rust Blog 在 2026-11-27 已发布 1.100.1。当前版本表至少落后一个稳定版本。
- 参考：https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/
- 登记 FR-072。

## 4. 补充知识体系结论

专题库的覆盖面较完整，但它不是一个与主线隔离的“附加百科”：多个专题会纠正、扩展或重复主线核心模型。当前专题与主线之间的编号和概念口径不统一，尤其 Move/Copy/Clone、Pin、Miri、方差和 Drop Check，需要在跨模块审查中统一。

附录适合做快速索引，但关键字、运算符和 Trait 分类必须准确；版本附录还需要明确更新日期，避免“当前稳定版”迅速过期。
