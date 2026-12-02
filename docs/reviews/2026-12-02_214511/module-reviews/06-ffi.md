# 知识模块审查：FFI 与 C 互操作（074–083）

- 批次：2026-12-02_214511
- 基线：2388a40339d5f390c3219a2096821a7770d43d90
- 审查状态：Completed（静态内容审查）
- 运行验证：未执行；不编译 C/C++，不运行 bindgen、Miri 或 Valgrind。

## 1. 模块结构

074–078 由基本 ABI、类型映射、unsafe 边界和内存所有权开始；079–081 介绍 bindgen、cc 和 build.rs；082–083 进入复杂数据结构、回调和安全 Rust 封装。整体由简单函数调用到工程化绑定再到安全抽象，顺序合理。

## 2. 逐章审查要点

- **074–075 FFI 与 extern C：** 基础调用约定和 unsafe 边界说明总体正确；跨平台 C 数值类型应使用 std::ffi::c_* 类型，而不是假定 i32 永远等于 C int。
- **076 基本类型映射：** 把 Rust char 映射到 C char 是错误的。Rust char 是 Unicode scalar value，宽度为 32 位；C char 是平台 C ABI 字符类型，通常为 8 位。应使用明确的协议类型或平台 C 类型，不能直接互换。i32/int 的映射也应使用 c_int 保证目标平台 ABI 对应。登记 FR-034。
- **077 unsafe 与 extern 函数：** safe wrapper 对 C abs 的 INT_MIN 前置条件做检查，方向合理；但把安全要求写在 safe 函数的 # Safety 文档中容易误导，调用者并没有需要履行的 unsafe 前置条件。
- **078 跨语言内存管理：** 对谁分配、谁释放的基本原则有价值，但示例对输入 String 调用 mem::forget 后 C 端又声明不释放输入，导致 Rust 分配的缓冲区永久泄漏；返回指针释放时又硬编码长度 10，而接口没有返回对应长度。登记 FR-035。
- **079 bindgen：** 将生成的 bindings.rs 写入 src/，会在构建过程中修改源码树；构建脚本通常应把生成文件写入 OUT_DIR，并通过 include! 引入。登记 FR-036。
- **080 cc crate：** 用 cc::Build 在 build.rs 编译 C 源码的方向正确。
- **081 build.rs：** 对 rerun-if-changed、环境变量和 link 指令有覆盖；需要核对 cc::Build::compile 已经发出的链接指令，避免重复维护。
- **082 复杂数据结构和回调：** repr(C) 和回调函数示例有教学价值；但把 Rust panic 穿过 extern C 边界直接描述为 UB 不准确。Rust panic 试图穿过不允许 unwind 的 ABI 边界时会导致进程 abort；外部异常穿过不允许 unwind 的边界进入 Rust 才涉及 UB。登记 FR-037。
- **083 安全 Rust API：** MyString 封装思路有价值，但 to_string_lossy 实际调用 CStr::to_str().ok()，这是严格 UTF-8 校验，遇到无效 UTF-8 返回 None，并非 lossy 转换。登记 FR-038。safe wrapper 还应把 C 分配器、NUL 终止、指针有效期和线程并发修改等前置条件写成明确的外部 API 契约。

## 3. 本模块 Findings

- FR-034：Rust char 与 C char 的 ABI 映射错误，C int 映射也缺少平台类型约束（P1）。
- FR-035：FFI 内存示例泄漏输入缓冲区并硬编码释放长度（P1）。
- FR-036：bindgen 输出写入 src 源码目录（P2）。
- FR-037：panic 穿越 extern C 的行为被错误描述为 UB（P2）。
- FR-038：to_string_lossy 实际是严格 UTF-8 转换（P2）。

## 4. 模块结论

FFI 的章节顺序合理，但安全抽象的核心质量取决于 C ABI 类型、内存所有权、释放长度、异常边界和外部 API 契约。当前 076、078、082、083 的错误处于安全边界核心位置，应优先修正。由于本轮没有运行 C/C++ 编译、Miri 或 Valgrind，不能把示例标记为运行安全已验证。
