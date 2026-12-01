# 第 Q 章：别名模型与Miri实战

> **专题深度**：L3 安全模型与工具实战

---

## 阅读时机

- **建议阅读时机**：阶段4 第050章 Unsafe Rust 之后
- **前置知识**：第050章 不安全 Rust
- **阅读建议**：在完成上述章节后，返回本专题深入理解相关知识点。

## 质量等级

- **等级**：中等
- **评估说明**：基于内容深度和代码示例完整性评估


---


---

# 别名模型与 Miri 实战

## 核心别名规则

Rust 的根本安全假设：**任意时刻，要么唯一可变访问，要么共享不可变访问。**

```rust
// 允许
let x = &mut v;  // 唯一可变
let y = &v;      // 共享不可变（但不能同时存在）

// 禁止
let x = &mut v;
let y = &mut v;  // 同时两个可变引用 → UB
let x = &mut v;
let y = &v;      // 可变与不可变共存 → UB
```

## Stacked Borrows 模型

### 核心概念

| 概念 | 说明 |
|------|------|
| **标签** | 每个指针创建时分配唯一标签 |
| **栈** | 每个内存位置维护标签栈，记录借用历史 |
| **权限** | 栈顶标签决定当前访问权限 |

### 栈操作规则

1. **创建 `&mut`**：推入独占标签，移除所有共享标签
2. **创建 `&`**：推入共享标签（需栈顶兼容）
3. **通过 `&mut` 访问**：栈顶必须是该标签的独占权限
4. **通过 `&` 访问**：栈顶必须包含该共享标签
5. **标签过期**：引用离开作用域，标签从栈移除

### Tree Borrows（演进）

- 更精确的别名追踪
- 区分"读"和"写"权限
- 兼容更多合法模式（如内部可变性）

## 典型违规模式与 Miri 检测

| 违规模式 | 代码示例 | Miri 报告 |
|----------|----------|-----------|
| 同时可变/不可变 | `let x = &mut v; let y = &v;` | `Mutable aliasing` |
| 释放后使用 | `drop(v); let _ = *ptr;` | `Use after free` |
| 双重释放 | `drop(v); drop(v);` | `Double free` |
| 未初始化读取 | `let x: i32; let _ = x;` | `Uninitialized memory` |
| 栈上 Pin 移动 | `let mut x = ...; let p = Pin::new_unchecked(&mut x); move x;` | `Pin moved` |

### Miri 检测命令

```bash
# 运行测试
cargo miri test

# 运行示例
cargo miri run --example <name>

# 启用栈借用追踪（默认开启）
MIRIFLAGS="-Zmiri-tag-raw-pointers" cargo miri test
```

## 自定义 Miri 脚本

```bash
# 仅检测特定 UB 类型
cargo miri test -- -Zmiri-disable-isolation

# 生成报告
cargo miri test 2>&1 | tee miri-report.txt
```

## CI 集成

```yaml
# .github/workflows/miri.yml
- name: Miri check
  run: cargo miri test --workspace
```

## 栈借用违规典型修复

### 违规 1：同时可变/不可变引用
```rust
// 错误
let x = &mut v;
let y = &v;

// 修复：缩短借用作用域
{
    let y = &v;
    println!("{}", y);
} // y 生命周期结束
let x = &mut v;
```

### 违规 2：释放后使用
```rust
// 错误
let v = Box::new(5);
let ptr = &*v;
drop(v);
let _ = *ptr; // Use after free

// 修复：延长生命周期
let v = Box::new(5);
let ptr = &*v;
println!("{}", *ptr);
drop(v);
```

### 违规 3：Pin 移动
```rust
// 错误
let mut x = String::from("hello");
let p = Pin::new_unchecked(&mut x);
let y = x; // 移动了被 Pin 固定的数据

// 修复：不移动被 Pin 的数据
let mut x = String::from("hello");
let p = Pin::new_unchecked(&mut x);
// 只通过 p 访问，不移动 x
```