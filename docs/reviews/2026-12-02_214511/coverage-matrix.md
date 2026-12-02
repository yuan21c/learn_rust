# 审查覆盖矩阵

- 批次：`2026-12-02_214511`
- 固定基线：`2388a40339d5f390c3219a2096821a7770d43d90`
- 文件级纳入对象：281
- 内容级追踪对象：38
- 当前阶段：阶段五——综合评估与最终报告
- 状态说明：文件级和内容级对象均已完成静态审查；运行验证按用户要求跳过。

## 一、文件级覆盖清单

| 文件路径 | 分类 | 状态 | 结论/备注 |
|---|---|---|---|
| `.github/workflows/ci.yml` | CI 工作流配置 | Completed | 配置/导航/资源静态审查完成 |
| `book.toml` | mdBook 配置 | Completed | 配置/导航/资源静态审查完成 |
| `Cargo.lock` | Cargo Workspace 配置 | Completed | 配置/导航/资源静态审查完成 |
| `Cargo.toml` | Cargo Workspace 配置 | Completed | 配置/导航/资源静态审查完成 |
| `clippy.toml` | Rust 工具链/质量配置 | Completed | 配置/导航/资源静态审查完成 |
| `custom.css` | 图书展示样式 | Completed | 配置/导航/资源静态审查完成 |
| `README.md` | 项目与课程说明 | Completed | 配置/导航/资源静态审查完成 |
| `rust-toolchain.toml` | Rust 工具链/质量配置 | Completed | 配置/导航/资源静态审查完成 |
| `rustfmt.toml` | Rust 工具链/质量配置 | Completed | 配置/导航/资源静态审查完成 |
| `src/01-阶段0-入门基础/001-安装-rust与工具链.md` | 课程章节 | Completed | 阶段 0 静态内容审查完成 |
| `src/01-阶段0-入门基础/002-变量类型函数控制流.md` | 课程章节 | Completed | 阶段 0 静态内容审查完成 |
| `src/01-阶段0-入门基础/003-所有权与移动语义.md` | 课程章节 | Completed | 阶段 0 静态内容审查完成；FR-002 |
| `src/01-阶段0-入门基础/004-借用与引用规则.md` | 课程章节 | Completed | 阶段 0 静态内容审查完成；FR-003 |
| `src/01-阶段0-入门基础/005-Slice与字符串视图.md` | 课程章节 | Completed | 阶段 0 静态内容审查完成 |
| `src/01-阶段0-入门基础/006-阅读编译器错误与常见编译错误.md` | 课程章节 | Completed | 阶段 0 静态内容审查完成；FR-005、FR-006 |
| `src/02-阶段1-核心建模/007-结构体与方法.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/008-方法语法.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/009-关联函数.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/010-枚举模式匹配.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/011-match控制流.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/012-if-let与while-let.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/013-OptionT与ResultT-E.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/014-panic与不可恢复错误.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/015-Result与可恢复错误.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/016-算子与错误传播.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/017-包与Crate.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/018-定义模块控制作用域与私有性.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/019-路径用于引用模块树中的项.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/020-use关键字将名称引入作用域.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/021-将模块分割成多个文件.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/022-集合实战.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/023-用字符串存储utf-8编码文本.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/024-在HashMap中存储键值对.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/025-闭包与迭代器.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/026-迭代器与惰性求值.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/027-工作区.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/02-阶段1-核心建模/030-cargo进阶与发布.md` | 课程章节 | Completed | 阶段 1 静态内容审查完成 |
| `src/03-阶段2-核心抽象/031-泛型参数化多态与单态化.md` | 课程章节 | Completed | 阶段 2 静态内容审查完成 |
| `src/03-阶段2-核心抽象/032-Trait共享行为与动态分发.md` | 课程章节 | Completed | 阶段 2 静态内容审查完成 |
| `src/03-阶段2-核心抽象/033-生命周期借用检查器的时间维度.md` | 课程章节 | Completed | 阶段 2 静态内容审查完成 |
| `src/03-阶段2-核心抽象/034-编写测试.md` | 课程章节 | Completed | 阶段 2 静态内容审查完成 |
| `src/03-阶段2-核心抽象/035-测试的组织.md` | 课程章节 | Completed | 阶段 2 静态内容审查完成 |
| `src/04-阶段3-内存与并发/036-BoxT指向堆上数据.md` | 课程章节 | Completed | 阶段 3 静态内容审查完成 |
| `src/04-阶段3-内存与并发/037-通过DerefTrait将智能指针当作常规引用处理.md` | 课程章节 | Completed | 阶段 3 静态内容审查完成 |
| `src/04-阶段3-内存与并发/038-DropTrait运行清理代码.md` | 课程章节 | Completed | 阶段 3 静态内容审查完成 |
| `src/04-阶段3-内存与并发/039-RcTArcT实现1vN所有权机制.md` | 课程章节 | Completed | 阶段 3 静态内容审查完成 |
| `src/04-阶段3-内存与并发/040-CellT与RefCellT内部可变性.md` | 课程章节 | Completed | 阶段 3 静态内容审查完成 |
| `src/04-阶段3-内存与并发/041-线程与并行.md` | 课程章节 | Completed | 阶段 3 静态内容审查完成 |
| `src/04-阶段3-内存与并发/042-消息传递通道.md` | 课程章节 | Completed | 阶段 3 静态内容审查完成 |
| `src/04-阶段3-内存与并发/043-线程同步锁Condvar和信号量.md` | 课程章节 | Completed | 阶段 3 静态内容审查完成 |
| `src/04-阶段3-内存与并发/044-Send与Sync与线程安全.md` | 课程章节 | Completed | 阶段 3 静态内容审查完成 |
| `src/04-阶段3-内存与并发/045-全局变量.md` | 课程章节 | Completed | 阶段 3 静态内容审查完成 |
| `src/04-阶段3-内存与并发/046-Pin与Unpin固定内存与自引用类型.md` | 课程章节 | Completed | 阶段 3 静态内容审查完成 |
| `src/04-阶段3-内存与并发/047-结构体中的自引用.md` | 课程章节 | Completed | 阶段 3 静态内容审查完成 |
| `src/04-阶段3-内存与并发/048-Atomic原子操作与内存顺序.md` | 课程章节 | Completed | 阶段 3 静态内容审查完成 |
| `src/04-阶段3-内存与并发/049-PhantomData所有权标记.md` | 课程章节 | Completed | 阶段 3 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/050-不安全Rust五种兵器与unsafe块.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/051-FutureWaker执行器.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/052-asyncawait入门.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/053-异步编程简介为何需要异步.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/054-深入async.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/055-异步IO.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/056-创建异步任务.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/057-共享状态.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/058-消息传递.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/059-异步与同步共存.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/060-优雅的关闭.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/061-解析数据帧.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/062-select多路复用.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/063-Tokio概览.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/064-声明式宏基础macro_rules!.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/065-声明式宏进阶.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/066-过程宏简介与proc-macro-crate.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/067-TokenStream基础.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/068-自定义derive宏.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/069-派生宏的输入输出与返回值.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/070-类属性宏Attribute-like-macro.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/071-类函数宏Function-like-macro.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/072-过程宏内部原理与调试.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/073-过程宏的crate组织与发布.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/074-FFI简介为何需要与CC互操作.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/075-extern-C与基本函数调用.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/076-基本类型互操作整数浮点数布尔值指针.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/077-不安全代码与FFIunsafe块与extern函数.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/078-跨语言内存管理基础所有权转移与释放.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/079-bindgen自动生成Rust绑定.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/080-cc-crate在build-rs中编译C-C++代码.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/081-build-rs构建脚本基础.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/082-复杂数据结构互操作结构体枚举回调函数.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/083-FFI安全抽象封装为安全的RustAPI.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/084-性能分析简介为何需要性能分析.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/085-基准测试与criterion编写第一个基准测试.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/086-性能分析工具perf与火焰图.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/087-常见性能陷阱不必要的克隆装箱锁竞争.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/088-内存布局与数据局部性结构体排列缓存行.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/089-字符串操作性能.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/090-move语义深入.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/091-Clone与Copy.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/092-CPU缓存性能优化.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/093-堆与栈.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/094-内存分配器.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/095-编译优化LLVM-LTO-PGO.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/096-编译速度提升.md` | 课程章节 | Completed | 阶段 4 静态内容审查完成 |
| `src/05-阶段4-高级系统编程/51-unsafe-rust/unsafe_queue_test.rs` | 课程章节 | Completed | 阶段 4 独立 Rust 源码静态审查完成 |
| `src/05-阶段4-高级系统编程/52-future-waker执行器/timer_future_test.rs` | 课程章节 | Completed | 阶段 4 独立 Rust 源码静态审查完成 |
| `src/06-阶段5-毕业工程实战/097-我们到底需不需要链表.md` | 课程章节 | Completed | 阶段 5 静态内容审查完成 |
| `src/06-阶段5-毕业工程实战/098-构建单线程Web服务器.md` | 课程章节 | Completed | 阶段 5 静态内容审查完成 |
| `src/06-阶段5-毕业工程实战/099-不太优秀的单向链表栈.md` | 课程章节 | Completed | 阶段 5 静态内容审查完成 |
| `src/06-阶段5-毕业工程实战/100-还可以的单向链表.md` | 课程章节 | Completed | 阶段 5 静态内容审查完成 |
| `src/06-阶段5-毕业工程实战/101-持久化单向链表.md` | 课程章节 | Completed | 阶段 5 静态内容审查完成 |
| `src/06-阶段5-毕业工程实战/102-不咋样的双端队列.md` | 课程章节 | Completed | 阶段 5 静态内容审查完成 |
| `src/06-阶段5-毕业工程实战/103-不错的unsafe队列.md` | 课程章节 | Completed | 阶段 5 静态内容审查完成 |
| `src/06-阶段5-毕业工程实战/104-Miri与栈借用.md` | 课程章节 | Completed | 阶段 5 静态内容审查完成 |
| `src/06-阶段5-毕业工程实战/105-生产级的双向unsafe队列.md` | 课程章节 | Completed | 阶段 5 静态内容审查完成 |
| `src/06-阶段5-毕业工程实战/106-将单线程服务器变为多线程服务器.md` | 课程章节 | Completed | 阶段 5 静态内容审查完成 |
| `src/06-阶段5-毕业工程实战/107-异步Web服务器对比Tokio版本实现.md` | 课程章节 | Completed | 阶段 5 静态内容审查完成 |
| `src/06-阶段5-毕业工程实战/108-优雅关闭与清理.md` | 课程章节 | Completed | 阶段 5 静态内容审查完成 |
| `src/06-阶段5-毕业工程实战/109-毕业验收.md` | 课程章节 | Completed | 阶段 5 静态内容审查完成 |
| `src/附录/A-关键字.md` | 附录 | Completed | 专题/附录静态审查完成 |
| `src/附录/B-运算符和符号.md` | 附录 | Completed | 专题/附录静态审查完成 |
| `src/附录/C-可推导的Trait.md` | 附录 | Completed | 专题/附录静态审查完成 |
| `src/附录/D-实用开发工具.md` | 附录 | Completed | 专题/附录静态审查完成 |
| `src/附录/E-版本.md` | 附录 | Completed | 专题/附录静态审查完成 |
| `src/专题库/A-内联汇编.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/B-String与Str.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/C-切片深度解析.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/D-常见陷阱速查表.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/E-生命周期错误诊断.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/F-编译错误诊断指南.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/G-类型错误诊断.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/H-借用错误诊断.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/I-高级类型系统.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/J-高级Trait模式.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/K-高级函数与闭包.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/L-Move语义深度.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/M-NLL深度解析.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/N-Eq与PartialEq.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/O-指针体系深度.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/P-Pin投影与异步状态机.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/Q-别名模型与Miri实战.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/R-变体与类型系统高级.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/专题库/S-析构检查与PinDrop.md` | 深度专题 | Completed | 专题/附录静态审查完成 |
| `src/exercises/01-变量可变性/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/01-变量可变性/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/01-变量可变性/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/02-所有权转移/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/02-所有权转移/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/02-所有权转移/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/03-借用与NLL/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/03-借用与NLL/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/03-借用与NLL/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/04-Slice操作/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/04-Slice操作/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/04-Slice操作/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/05-结构体方法/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/05-结构体方法/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/05-结构体方法/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/06-枚举模式匹配/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/06-枚举模式匹配/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/06-枚举模式匹配/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/07-模块组织/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/07-模块组织/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/07-模块组织/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/08-集合实战/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/08-集合实战/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/08-集合实战/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/09-错误处理链/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/09-错误处理链/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/09-错误处理链/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/10-泛型管道/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/10-泛型管道/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/10-泛型管道/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/11-Trait接口/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/11-Trait接口/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/11-Trait接口/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/12-生命周期标注/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/12-生命周期标注/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/12-生命周期标注/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/13-Box-Deref-Drop/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/13-Box-Deref-Drop/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/13-Box-Deref-Drop/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/14-Rc-Arc-Weak/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/14-Rc-Arc-Weak/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/14-Rc-Arc-Weak/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/15-Cell-RefCell/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/15-Cell-RefCell/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/15-Cell-RefCell/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/16-Pin自引用/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/16-Pin自引用/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/16-Pin自引用/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/17-练习/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/17-练习/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/17-练习/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/17-线程通道/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/17-线程通道/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/17-线程通道/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/18-原子操作/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/18-原子操作/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/18-原子操作/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/19-Send-Sync判断/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/19-Send-Sync判断/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/19-Send-Sync判断/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/20-Unsafe契约/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/20-Unsafe契约/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/20-Unsafe契约/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/21-Future手写/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/21-Future手写/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/21-Future手写/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/22-宏编写/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/22-宏编写/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/22-宏编写/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/23-FFI绑定/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/23-FFI绑定/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/23-FFI绑定/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/24-性能基准/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/24-性能基准/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/24-性能基准/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/25-字符串处理/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/25-字符串处理/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/25-字符串处理/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/26-配置解析/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/26-配置解析/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/26-配置解析/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/27-并发计数器/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/27-并发计数器/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/27-并发计数器/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/28-异步下载/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/28-异步下载/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/28-异步下载/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/29-错误诊断/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/29-错误诊断/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/29-错误诊断/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/30-泛型数据结构/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/30-泛型数据结构/README.md` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/30-泛型数据结构/src/main.rs` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/Cargo.lock` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/Cargo.toml` | 练习工程与说明 | Completed | 练习工程静态审查完成 |
| `src/exercises/README.md` | 练习工程与说明 | Completed | 配置/导航/资源静态审查完成 |
| `src/exercises/template.md` | 练习工程与说明 | Completed | 配置/导航/资源静态审查完成 |
| `src/fonts/FZSSK.TTF` | 图书字体资源 | Limited | 仅核对文件存在和引用路径；未检查字形覆盖、授权及实际渲染 |
| `src/fonts/FZXBS_GBK.ttf` | 图书字体资源 | Limited | 仅核对文件存在和引用路径；未检查字形覆盖、授权及实际渲染 |
| `src/fonts/MesloLGS NF Regular.ttf` | 图书字体资源 | Limited | 仅核对文件存在和引用路径；未检查字形覆盖、授权及实际渲染 |
| `src/fonts/MesloLGS-LXGW-WenKai-Regular.ttf` | 图书字体资源 | Limited | 仅核对文件存在和引用路径；未检查字形覆盖、授权及实际渲染 |
| `src/projects/专精项目组.md` | 项目工程与说明 | Completed | 项目说明、Cargo 配置和源码已审查 |
| `src/projects/cli-args-parser.md` | 项目工程与说明 | Completed | 项目说明、Cargo 配置和源码已审查 |
| `src/projects/cli-args-parser/Cargo.toml` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/cli-args-parser/src/main.rs` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/config-parser.md` | 项目工程与说明 | Completed | 项目说明、Cargo 配置和源码已审查 |
| `src/projects/config-parser/Cargo.toml` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/config-parser/src/lib.rs` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/data-pipeline.md` | 项目工程与说明 | Completed | 项目说明、Cargo 配置和源码已审查 |
| `src/projects/data-pipeline/Cargo.toml` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/data-pipeline/src/lib.rs` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/ffi-redis-simplified/Cargo.toml` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/ffi-redis-simplified/src/main.rs` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/future-waker-executor/Cargo.toml` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/future-waker-executor/src/main.rs` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/linked-list.md` | 项目工程与说明 | Completed | 项目说明、Cargo 配置和源码已审查 |
| `src/projects/linked-list/v1-stack/Cargo.toml` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/linked-list/v1-stack/src/main.rs` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/linked-list/v2-box/Cargo.toml` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/linked-list/v2-box/src/main.rs` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/linked-list/v3-rc/Cargo.toml` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/linked-list/v3-rc/src/main.rs` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/linked-list/v4-unsafe/Cargo.toml` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/linked-list/v4-unsafe/src/main.rs` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/linked-list/v5-double-ended/Cargo.toml` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/linked-list/v5-double-ended/src/main.rs` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/linked-list/v6-production/Cargo.toml` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/linked-list/v6-production/src/main.rs` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/multi-threaded-file-processor.md` | 项目工程与说明 | Completed | 项目说明、Cargo 配置和源码已审查 |
| `src/projects/multi-threaded-file-processor/Cargo.toml` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/multi-threaded-file-processor/src/main.rs` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/pin-selfref/Cargo.toml` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/pin-selfref/src/main.rs` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/production-web-server.md` | 项目工程与说明 | Completed | 项目说明、Cargo 配置和源码已审查 |
| `src/projects/production-web-server/Cargo.toml` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/production-web-server/src/main.rs` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/unsafe-queue/Cargo.toml` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/projects/unsafe-queue/src/main.rs` | 项目工程与说明 | Completed | 独立项目工程静态审查完成 |
| `src/SUMMARY.md` | 课程导航 | Completed | 配置/导航/资源静态审查完成 |

## 二、内容级覆盖清单

| 内容对象 | 覆盖范围 | 状态 | 结论/备注 |
|---|---|---|---|
| 整体课程架构 | `README.md`、`book.toml`、`src/SUMMARY.md` | Completed | 已完成六阶段架构、知识地图、难度分布和跨模块评价；见 course-architecture.md、cross-module-review.md |
| 阶段 0：入门基础 | `src/01-阶段0-入门基础/`（6 个章节） | Completed | 六章已逐章静态审查；见 module-reviews/00-foundations.md |
| 阶段 1：核心建模 | `src/02-阶段1-核心建模/`（22 个章节） | Completed | 22 章已逐章静态审查；见 module-reviews/01-core-modeling.md |
| 结构体、方法与关联函数 | `src/02-阶段1-核心建模/007-009` | Completed | 逐章静态审查完成 |
| 枚举、模式匹配与 Option/Result | `src/02-阶段1-核心建模/010-016` | Completed | 逐章静态审查完成；FR-007、FR-013 |
| Package、Crate 与模块系统 | `src/02-阶段1-核心建模/017-021` | Completed | 逐章静态审查完成；FR-008 |
| 集合、字符串与 HashMap | `src/02-阶段1-核心建模/022-024` | Completed | 逐章静态审查完成；FR-002、FR-010 |
| 闭包与迭代器 | `src/02-阶段1-核心建模/025-026` | Completed | 逐章静态审查完成；FR-009 |
| Cargo Workspace 与发布 | `src/02-阶段1-核心建模/027、030` | Completed | 逐章静态审查完成；FR-011、FR-012 |
| 阶段 2：核心抽象 | `src/03-阶段2-核心抽象/`（5 个章节） | Completed | 五章已逐章静态审查；见 module-reviews/02-core-abstractions.md |
| 泛型与单态化 | `src/03-阶段2-核心抽象/031` | Completed | 静态内容审查完成 |
| Trait 与动态分发 | `src/03-阶段2-核心抽象/032` | Completed | 静态内容审查完成 |
| 生命周期与借用检查 | `src/03-阶段2-核心抽象/033` | Completed | 静态内容审查完成 |
| 测试体系 | `src/03-阶段2-核心抽象/034-035` | Completed | 静态内容审查完成；FR-015、FR-016 |
| 阶段 3：内存与并发 | `src/04-阶段3-内存与并发/`（14 个章节） | Completed | 14 章已逐章静态审查；见 module-reviews/03-memory-concurrency.md |
| 智能指针与内部可变性 | `src/04-阶段3-内存与并发/036-040` | Completed | 静态内容审查完成；FR-002、FR-017、FR-022、FR-024 |
| 线程、消息传递与同步 | `src/04-阶段3-内存与并发/041-044` | Completed | 静态内容审查完成；FR-021、FR-026 |
| 全局状态 | `src/04-阶段3-内存与并发/045` | Completed | 静态内容审查完成；FR-023 |
| Pin 与自引用 | `src/04-阶段3-内存与并发/046-047` | Completed | 静态内容审查完成；FR-019、FR-020、FR-025 |
| Atomic 与 PhantomData | `src/04-阶段3-内存与并发/048-049` | Completed | 静态内容审查完成；Atomic/PhantomData 已审查 |
| 阶段 4：高级系统编程 | `src/05-阶段4-高级系统编程/`（47 个章节） | Completed | 47 章已逐章静态审查；见 module-reviews/04–07 |
| Unsafe 与异步编程 | `src/05-阶段4-高级系统编程/050-063` | Completed | 静态内容审查完成；FR-021、FR-042、FR-043 |
| 宏系统 | `src/05-阶段4-高级系统编程/064-073` | Completed | 静态内容审查完成；FR-028–FR-033 |
| FFI 与 C 互操作 | `src/05-阶段4-高级系统编程/074-083` | Completed | 静态内容审查完成；FR-034–FR-038 |
| 性能工程与内存模型 | `src/05-阶段4-高级系统编程/084-096` | Completed | 静态内容审查完成；FR-039–FR-041 |
| 阶段 5：毕业工程实战 | `src/06-阶段5-毕业工程实战/`（13 个章节） | Completed | 13 章已逐章静态审查；见 module-reviews/08-graduation-projects.md |
| 链表与双端队列演进 | `src/06-阶段5-毕业工程实战/097、099-105` | Completed | 静态内容审查完成；FR-046–FR-048 |
| Web 服务器演进 | `src/06-阶段5-毕业工程实战/098、106-108` | Completed | 静态内容审查完成；FR-043、FR-049 |
| 毕业验收 | `src/06-阶段5-毕业工程实战/109` | Completed | 静态内容审查完成 |
| 深度专题 | `src/专题库/`（19 个 Markdown 文件） | Completed | 19 份专题已审查；FR-063–FR-068，并关联 FR-002、FR-041、FR-048 |
| 附录 | `src/附录/`（5 个 Markdown 文件） | Completed | 5 份附录已审查；FR-069–FR-072 |
| 练习体系 | `src/exercises/`（31 个练习目录及集合级文件） | Completed | 练习、项目和阶段实践已交叉审查；FR-077 记录额外 17-练习目录未被索引；见 practice-system.md、cross-module-review.md |
| 编号练习工程 | `src/exercises/01–30/` 及集合级文件 | Completed | 97 个文件已静态审查；FR-050–FR-060 |
| 项目体系 | `src/projects/`（15 个 Cargo 工程、7 个项目说明文件） | Completed | 37 个文件已静态审查；见 module-reviews/projects.md；FR-061、FR-062 |
| 独立 Rust 源码 | 阶段 4 下 2 个独立测试源码文件 | Completed | 已审查 unsafe_queue_test.rs 与 timer_future_test.rs；FR-044、FR-045 |
| 图书与工程配置 | 根 Cargo、mdBook、工具链、格式/静态分析、CI、CSS | Completed | 根配置、README、SUMMARY、CI 和字体资源已静态审查；FR-073–FR-076，并关联 FR-001、FR-002、FR-071 |


| 跨模块交叉审查 | 全部知识模块、练习、项目、专题、附录和配置 | Completed | 已完成概念一致性、先修关系、难度和实践迁移交叉审查；见 cross-module-review.md |
| 综合评估与最终报告 | findings.md、design-recommendations.md、final-report.md | Completed | 77 项 Findings、12 项架构建议及最终报告已完成 |

## 三、状态统计

- 文件级纳入对象：281
- In Progress：0
- Not Started：0
- Completed：277
- Limited：4
- Not Applicable：0
- 内容级对象：38
- 内容级 In Progress：0
- 内容级 Not Started：0
- 内容级 Completed：38

## 四、更新规则

1. 每次完成一个文件或内容对象的审查后，更新对应状态。
2. `Completed` 必须有实际审查证据，不得由目录盘点自动推定。
3. `Limited` 必须记录限制原因及尚未完成的部分。
4. `Not Applicable` 必须说明不适用理由。
5. 每项 Finding 和 Design Recommendation 应回链到对应文件/内容对象。
6. 同一文件包含多个独立重要知识点时，增加内容级记录。
7. 归档时检查状态统计与清单实际行数一致。
