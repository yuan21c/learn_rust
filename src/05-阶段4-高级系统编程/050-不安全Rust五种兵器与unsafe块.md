# 第 050 章：Unsafe Rust——能力边界与安全不变量

## 学习目标

- 说明 unsafe 允许执行哪些操作，以及它不会关闭哪些安全检查。
- 理解裸指针解引用所要求的有效性、对齐、初始化、别名和生命周期条件。
- 正确使用 unsafe 函数、unsafe trait、可变静态变量和 union。
- 区分未定义行为、资源泄漏和普通逻辑错误。
- 为不安全抽象定义可审查的安全不变量，并使用测试和 Miri 辅助验证。

## 1. 为什么需要 Unsafe Rust

Rust 的安全抽象依赖类型系统和借用检查器。它们能够验证大量内存安全规则，但某些底层操作无法仅靠普通类型检查表达，例如：
- 与 C ABI 交互；
- 实现自定义分配器或容器；
- 操作原始指针；
- 实现需要调用方遵守额外契约的底层接口；
- 与操作系统或硬件接口交互。

Unsafe Rust 为这些场景提供受控的能力边界。**unsafe 不是“关闭 Rust 安全检查”的开关，而是允许执行少数需要程序员额外证明安全性的操作。**

即使在 unsafe 块中，借用检查、类型检查和普通安全规则仍然生效。unsafe 代码的作者必须维护编译器无法验证的安全不变量。

## 2. unsafe 允许的五类操作

unsafe 主要允许执行以下五类操作：

1. 解引用裸指针。
2. 调用 unsafe 函数或方法。
3. 访问或修改可变静态变量。
4. 实现 unsafe trait。
5. 读取 union 的字段。

声明 unsafe 函数或 unsafe trait 本身也涉及安全契约，但它们不是“unsafe 块会关闭所有检查”的意思。

## 3. 裸指针：创建与解引用

裸指针类型包括 `*const T` 和 `*mut T`。它们与引用不同：
- 可以为空或悬垂；仅创建和传递裸指针通常不要求它始终有效。
- 不携带借用检查器验证的生命周期。
- 不自动保证对齐、初始化或别名合法性。
- 解引用裸指针需要 unsafe。

### 3.1 一个受控的解引用示例

```rust
fn main() {
    let number = 42;
    let pointer: *const i32 = &number;

    // Safety:
    // - pointer 来自仍然存活的 number；
    // - pointer 对齐且指向已初始化的 i32；
    // - 本作用域中没有通过冲突的可变访问修改 number。
    let value = unsafe { *pointer };

    println!("{value}");
}
```

这个例子安全的关键不是“指针来自引用”这一句本身，而是解引用发生时：
- 指针仍指向有效分配；
- 地址满足 i32 的对齐要求；
- 目标内存已经初始化为有效的 i32；
- 访问没有违反别名规则或数据竞争规则。

### 3.2 从裸指针创建引用的要求更严格

把裸指针转换成引用，不只是“指针非空”即可。创建 `&T` 或 `&mut T` 时，必须满足引用的全部有效性要求。

对于 `&mut T`，还必须保证该引用在其有效期间具有所要求的独占访问权限；不能同时通过其他指针或引用进行冲突访问。

不要把“裸指针可以别名”误解成“通过这些指针创建的引用也可以随意别名”。

## 4. unsafe 函数与调用方契约

unsafe 函数表示调用它需要满足额外的安全前提。契约应写在 `# Safety` 文档中：

```rust
/// 返回 ptr 指向的整数。
///
/// # Safety
///
/// ptr 必须非空、正确对齐，并指向一个在本次调用期间有效且已初始化的 i32。
unsafe fn read_i32(ptr: *const i32) -> i32 {
    // Safety: 由调用者保证 read_i32 的契约。
    unsafe { *ptr }
}

fn main() {
    let value = 7;
    let ptr = &value as *const i32;

    // Safety: ptr 指向仍然存活、对齐且已初始化的 value。
    let copied = unsafe { read_i32(ptr) };
    println!("{copied}");
}
```

安全契约应具体描述：
- **前置条件**：调用前必须满足什么。
- **不变量**：调用期间或对象生命周期内必须持续成立什么。
- **后置条件**：函数返回后保证什么。
- **调用者责任**：哪些条件由调用方维护。
- **违反后果**：违反条件可能导致什么不安全行为。

unsafe 函数的调用点需要 unsafe 块；函数体内部的每个 unsafe 操作也应有明确、局部的安全理由。不要把整个函数体放进一个巨大 unsafe 块来掩盖具体风险。

## 5. 可变静态变量与全局可变状态

`static mut` 声明可变静态变量。对它进行读写属于 unsafe 操作，因为编译器无法自动证明所有线程和所有访问路径都满足无数据竞争、无别名冲突等要求。

在多线程程序中，若一个线程写入普通静态变量，同时另一个线程无同步地读取或写入，就可能产生数据竞争，属于未定义行为。

即使只有一个线程，也必须确保访问路径不会重入或与其他执行上下文并发冲突。现代 Rust 代码通常应优先选择：
- Atomic 类型表示简单共享状态；
- Mutex/RwLock 保护复杂共享状态；
- OnceLock 等一次性初始化抽象管理全局初始化。

例如：

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

static REQUESTS: AtomicUsize = AtomicUsize::new(0);

fn main() {
    REQUESTS.fetch_add(1, Ordering::Relaxed);
    println!("{}", REQUESTS.load(Ordering::Relaxed));
}
```

这个示例不需要 unsafe。对于简单计数器，原子类型比 static mut 更合适。

## 6. unsafe trait 与 unsafe impl

unsafe trait 表示实现者必须满足一组普通类型签名无法完整表达的安全契约。调用者或其他安全抽象会依赖该契约。

```rust
/// 实现者保证：对该类型的共享引用可以在多个线程间安全使用。
unsafe trait Shareable: Send + Sync {}

struct ImmutableValue(u32);

// Safety: ImmutableValue 只包含 u32；通过共享引用无法修改内部状态。
unsafe impl Shareable for ImmutableValue {}
```

上例只展示语法。真实 unsafe trait 必须写清楚实现者承诺什么，以及违反承诺会怎样。unsafe impl 的安全性由实现者负责，不能因为字段当前“看起来简单”就忽略未来维护时可能加入的新状态。

Send 和 Sync 本身就是 unsafe trait。手动实现它们前，应先阅读对应安全契约，并证明移动、共享访问和析构路径都满足要求。

## 7. union：读取字段时验证有效性

union 的多个字段共享同一段存储。写入某个字段会覆盖这段存储；读取字段是 unsafe 操作，因为编译器无法仅从 union 值推断当前字节是否构成所读字段类型的有效值。

**读取字段不要求机械地与最后写入的字段名称相同。** 真正的要求是：被读取字段对应的字节必须已初始化，并且满足该字段类型的有效性要求；还必须满足该类型可能要求的其他不变量。

```rust
#[repr(C)]
union Word {
    number: u32,
    bytes: [u8; 4],
}

fn main() {
    let word = Word { number: 0x0102_0304 };

    // Safety:
    // - 写入 number 初始化了 union 的 4 个字节；
    // - [u8; 4] 的每一种字节组合都是有效值；
    // - 本例只读取这些已初始化字节。
    let bytes = unsafe { word.bytes };

    println!("{bytes:?}");
}
```

相反，如果 union 字节未初始化，或读取的字段类型对当前位模式有额外有效性要求（例如 bool 只能表示有效的布尔值），就不能直接读取。读取无效值可能导致未定义行为。

union 常用于 FFI 和底层布局操作。普通业务代码通常优先使用 enum，因为 enum 能显式记录当前有效变体。

## 8. MaybeUninit：明确处理未初始化存储

`MaybeUninit<T>` 用于表达一段可能尚未初始化为 T 的存储。它允许先分配存储、再逐步初始化，但只有在确实完成初始化并满足 T 的有效性要求后，才能调用 assume_init()。

```rust
use std::mem::MaybeUninit;

fn main() {
    let mut slot = MaybeUninit::<u32>::uninit();

    slot.write(42);

    // Safety: 前一行已将一个有效的 u32 写入 slot。
    let value = unsafe { slot.assume_init() };
    assert_eq!(value, 42);
}
```

不能仅因为内存“看起来有字节”就认为它已初始化为任意 T。初始化必须符合类型有效性要求；对包含引用、bool、enum 或其他受约束字段的类型尤其要谨慎。

## 9. mem::forget：不运行析构不等于未定义行为

`std::mem::forget(value)` 会消耗 value，但不运行它的析构函数。它可能造成资源泄漏，但调用 forget 本身是安全操作。

```rust
use std::mem;

fn main() {
    let text = String::from("this allocation will not be freed here");
    mem::forget(text);
}
```

这段程序会泄漏 String 所持有的分配，但不会仅因为泄漏而产生未定义行为。

unsafe 抽象不能假设某个值的 Drop 一定会执行。安全抽象必须在调用者使用 mem::forget、进程提前退出或其他析构未运行的情况下，仍然维持内存安全。资源泄漏可能是正确性或可用性问题，但它与内存安全意义上的 UB 不同。

## 10. 别名模型与 Miri

Rust 对引用和指针的别名行为有严格要求。研究中提出过 Stacked Borrows、Tree Borrows 等模型；Miri 可以在解释执行时检测许多未定义行为风险。

但要注意：
- 这些模型的具体规则会演进，不应把某一模型的每个细节写成稳定语言规范。
- Miri 只能检测它实际执行到的路径和它能够建模的行为。
- Miri 通过不代表程序已被数学证明正确，也不能替代安全契约审查。
- 测试覆盖不到的路径仍可能存在问题。

## 11. Miri 辅助验证

Miri 通常需要 nightly 工具链。可以单独安装 nightly 并添加组件，不需要把项目默认工具链改成 nightly：

```bash
rustup toolchain install nightly --component miri
cargo +nightly miri test
```

若项目使用 workspace 或特定 package，应根据仓库实际布局选择对应的 cargo 参数。Miri 不支持所有平台、外部库或系统交互；遇到不支持项时应记录限制，而不是把未执行当作通过。

## 12. 编写与审查 unsafe 代码的检查清单

在每个 unsafe 操作附近回答：

1. 指针或引用指向的分配是否仍然有效？
2. 地址是否满足目标类型的对齐要求？
3. 读取的内存是否已经初始化为有效的目标类型？
4. 是否违反共享引用、可变引用或原始指针访问的别名要求？
5. 是否存在跨线程数据竞争？
6. 所有权转移和析构责任是否明确？
7. 若涉及布局、偏移或长度，计算是否溢出，是否超出分配边界？
8. 安全封装的公开 API 是否能保证调用者无法破坏内部不变量？

unsafe 块越小，安全理由越容易审查。优先把不安全细节封装在少数函数中，并向外提供安全接口。

## 13. 练习

### 练习 1：裸指针读取
创建一个局部整数，取得裸指针并在 unsafe 块中读取。为解引用写出有效性、对齐、初始化和生命周期理由。

### 练习 2：unsafe 函数
实现一个读取裸指针的 unsafe 函数，为函数写 # Safety 契约，并在调用点逐项说明前置条件为何成立。

### 练习 3：union 字节视图
定义由 u32 和 [u8; 4] 构成的 union。写入 u32 后读取字节数组，解释为什么本例有效；再讨论读取未初始化字节或无效 bool 位模式的问题。

### 练习 4：析构与 forget
创建一个在 Drop 中打印信息的类型，比较正常离开作用域与 mem::forget 的行为。解释资源泄漏为什么不等同于 UB。

### 练习 5：安全抽象审查
阅读一个包含裸指针的简单容器，列出它的初始化、访问、移动、析构和释放不变量。说明哪些条件由类型系统保证，哪些需要 unsafe 实现者保证。

## 小结

- unsafe 允许执行五类需要额外安全证明的操作，不会关闭普通借用和类型检查。
- 裸指针解引用要求指针有效、对齐、已初始化，并满足别名和线程安全规则。
- unsafe 函数、unsafe trait 和 unsafe impl 都必须有明确、可审查的安全契约。
- union 字段读取要求字节已初始化且满足所读字段类型的有效性，不是简单地要求字段名与最后写入字段一致。
- MaybeUninit 用于显式管理尚未初始化的存储。
- mem::forget 可能泄漏资源，但调用本身是安全的；unsafe 抽象不能依赖 Drop 必然执行。
- Miri 能发现部分 UB 风险，但不能证明程序完全正确。

## 参考

- [The Rust Programming Language：Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html)
- [The Rust Reference：行为与安全](https://doc.rust-lang.org/reference/behavior-considered-undefined.html)
- [The Rust Reference：Union types](https://doc.rust-lang.org/reference/items/unions.html)
- [Rust 标准库：MaybeUninit<T>](https://doc.rust-lang.org/std/mem/union.MaybeUninit.html)
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/)
- [Miri](https://github.com/rust-lang/miri)
