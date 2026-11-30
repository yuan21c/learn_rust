# 第 98 章：我们到底需不需要链表

**阶段**：阶段 5 - 毕业工程实战
**专精方向**：Unsafe
**前置知识**：全阶段知识
**规模**：~2000 行
**工期**：~1-2 周

## 核心需求
从栈实现演进到生产级 Unsafe 双向队列，完整演示 Rust 链表实现的演进路径。

## 演进路径

```
projects/28-链表实现/
├── v1-栈实现/           # 栈上链表、Box
├── v2-Box实现/          # Box<T> 单向
├── v3-Rc实现/           # Rc<RefCell> 共享
├── v4-Unsafe实现/       # 裸指针、Miri
├── v5-双向队列/         # 双向、Pin
└── v6-生产级/           # 完整 API、基准
```

每版本：独立 Cargo 项目、完整测试、Miri 通过

## v1 栈实现 - 栈上链表
- 使用 `Option<Box<Node>>` 实现单向链表
- 理解所有权和 Box 的基本用法

## v2 Box实现 - Box<T> 单向
- 改进 v1，使用 Box 管理堆内存
- 实现 push/pop/peek

## v3 Rc实现 - Rc<RefCell> 共享
- 使用 `Rc<RefCell<Node>>` 实现双向链表
- 理解 Rc/RefCell 组合

## v4 Unsafe实现 - 裸指针、Miri
- 使用 `*mut Node` 裸指针实现单向链表
- 完整安全契约、Miri 零 UB

## v5 双向队列
- 双向链表、Pin、自引用
- 实现前后插入/删除

## v6 生产级
- 完整 API、迭代器、Collect
- 基准测试、火焰图
- 完整文档、示例

## 验收标准
- [ ] 编译通过：`cargo build --release`
- [ ] 单元测试 ≥85% 覆盖：`cargo test`
- [ ] 集成测试：端到端场景
- [ ] 文档完整：`README.md`、`CHANGELOG.md`、文档注释
- [ ] 代码质量：`cargo clippy -D warnings`、`cargo fmt --check`
- [ ] Miri 通过 (含 unsafe)：`cargo miri test`
- [ ] 性能基准：`cargo bench` 有基准测试

## 评分细则 (总分 100)

| 维度 | 权重 | 关键指标 |
|------|------|----------|
| 架构演进 | 30% | 版本间清晰演进、设计决策记录 |
| 代码质量 | 25% | 零 warning、类型驱动设计、安全契约完整 |
| 测试覆盖 | 20% | ≥85%、边界全覆盖、Miri 零 UB |
| 文档 | 15% | README/注释/变更日志完整、架构决策记录 |
| 性能工程 | 10% | 基准测试、火焰图分析、瓶颈优化 |