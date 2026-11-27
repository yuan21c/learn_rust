# 项目：Redis 简化版

**阶段**：阶段 5 - 毕业工程实战
**专精方向**：异步
**前置知识**：全阶段知识（特别是异步编程、FFI）
**规模**：~2000 行
**工期**：~1-2 周

## 核心需求
实现一个简化版 Redis 服务器，支持基本的 Redis 命令。

## 核心功能

```
projects/30-redis简化版/
├── src/
│   ├── frame.rs          # RESP 帧解析/序列化
│   ├── cmd.rs            # 命令处理
│   ├── db.rs             # 内存存储、过期
│   ├── pubsub.rs         # 发布/订阅
│   ├── replication.rs    # 主从复制
│   └── cluster.rs        # 集群模式 (可选)
├── benches/              # 基准测试
└── tests/                # 集成测试
```

## 核心功能要求

### RESP 协议解析
- 简单字符串、错误、整数、批量字符串、数组
- 流式解析、错误处理

### 命令实现
- **键值操作**：SET、GET、DEL、EXISTS、EXPIRE、TTL
- **列表操作**：LPUSH、RPUSH、LPOP、RPOP、LRANGE
- **集合操作**：SADD、SREM、SMEMBERS、SISMEMBER
- **哈希操作**：HSET、HGET、HGETALL、HDEL
- **排序集合**：ZADD、ZRANGE、ZREM

### 进阶功能
- **发布/订阅**：SUBSCRIBE、PUBLISH、UNSUBSCRIBE
- **事务**：MULTI、EXEC、DISCARD、WATCH
- **Lua 脚本**：EVAL、EVALSHA
- **持久化**：RDB 快照、AOF 重写
- **主从复制**：REPLICAOF、全量/增量同步
- **集群模式**：槽分配、MOVED/ASK 重定向

## 验收标准
- [ ] 编译通过：`cargo build --release`
- [ ] 单元测试 ≥85% 覆盖：`cargo test`
- [ ] 集成测试：端到端场景
- [ ] 文档完整：`README.md`、`CHANGELOG.md`、架构决策记录（ADR）
- [ ] 代码质量：`cargo clippy -D warnings`、`cargo fmt --check`
- [ ] Miri 通过 (含 unsafe)：`cargo miri test`
- [ ] 性能基准：`cargo bench` 有基准测试

## 评分细则 (总分 100)

| 维度 | 权重 | 关键指标 |
|------|------|----------|
| 协议实现正确性 | 30% | RESP 解析、命令语义正确 |
| 并发处理 | 25% | 多客户端、事务、锁 |
| 性能工程 | 20% | 基准测试、火焰图分析、瓶颈优化 |
| 协议完整性 | 15% | 核心命令、事务、Pub/Sub |
| 文档交付 | 10% | 架构决策记录、API 文档 |