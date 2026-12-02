# 仓库、课程导航与工程配置审查

- 批次：2026-12-02_214511
- 基线：2388a40339d5f390c3219a2096821a7770d43d90
- 审查对象：仓库根配置、README、mdBook 配置、课程导航、CI、格式化/静态分析配置、字体资源
- 审查状态：Completed（静态检查）
- 运行验证：未执行 Cargo、mdBook、Miri 或 CI。

## 1. 根目录说明与实际目录结构

README 的目录树和快速开始命令仍引用根目录 examples/、projects/、tests/ 等路径，例如 examples/unsafe_queue 和 projects/cli-args-parser。当前仓库没有这些根目录；实际工程位于 src/projects/，练习位于 src/exercises/。

因此 README 中的目录结构、快速开始路径和部分项目入口不能按原样执行。根 Cargo.toml 也使用相同的旧路径，形成文档和 workspace 配置的系统性路径偏差，关联 FR-048。

## 2. Cargo Workspace

根 Cargo.toml 的 workspace members 指向 examples/unsafe_queue、examples/timer_future、examples/pin_selfref，以及根目录 projects/ 下的多个项目；当前实际工程位于 src/projects/，目录名称也有差异，例如 ffi-redis-simplified 与 redis-simplified。

多个 src/projects Cargo.toml 使用 workspace.package 和 workspace.dependencies 继承配置。由于它们不在根 workspace 声明的实际路径下，不能按当前成员配置可靠地继承 workspace 设置。

src/exercises/Cargo.toml 另建独立 workspace，包含 30 个编号练习。它不属于根 Cargo workspace，需要独立通过 --manifest-path 进入。根 CI 没有单独测试这个 workspace，见 FR-075。

## 3. Rust 工具链与质量配置

### rust-toolchain.toml

固定 stable 1.75.0，却声明安装 Miri 组件。Miri 是 nightly 工具链组件，当前配置无法按声明方式在 stable 1.75.0 下完成安装。与 FR-048 关联。

### rustfmt.toml

imports_granularity 和 group_imports 属于 nightly-only rustfmt 配置；仓库固定 stable 工具链，未说明这些配置在 stable 下不生效。关联 FR-071。

### clippy.toml

配置 MSRV 为 1.75，与根 Cargo workspace 的 rust-version 声明一致。没有发现同等级别的静态配置矛盾。

## 4. CI 工作流

.github/workflows/ci.yml 执行 cargo fmt、Clippy、Cargo tests、Miri 和 mdBook build，但存在以下问题：

1. 工作流没有安装 mdBook，却直接调用 mdbook build。
2. book.toml 声明 playground preprocessor，工作流没有安装对应预处理器。
3. Miri 组件按 stable toolchain 安装和执行；与 Miri 的 nightly 要求冲突，关联 FR-048。
4. 只运行根 workspace 测试，没有通过 src/exercises/Cargo.toml 单独运行练习 workspace。
5. 根 workspace members 当前路径错误，根 Cargo 命令本身无法按声明的成员清单执行（FR-001）。

因此当前 CI 定义不能作为“项目和教程已自动验证”的证据。登记 FR-074、FR-075。

## 5. mdBook 与展示资源

- book.toml 的 source 指向 src，HTML 配置加载根目录 custom.css。
- custom.css 引用了 src/fonts 下的字体资源，当前仓库中相应文件均存在。
- 本轮只检查了配置和资源路径，不运行 mdBook，因此不声称字体实际渲染正常。
- book.toml 声明 playground preprocessor；CI 缺少 mdBook 和预处理器安装步骤，见 FR-074。

## 6. 课程导航 SUMMARY

对 SUMMARY 中本地链接进行静态路径核对：137 个本地链接均能解析到仓库文件，没有发现悬空的 SUMMARY 链接。

但导航存在结构问题：

- 实际编号章节文件共 107 个，编号范围 001–109，其中 028、029 缺失；README 却称有 109 个章节。
- 109 毕业验收在 SUMMARY 中出现重复导航项。
- src/exercises/README.md 没有纳入 SUMMARY；根 README 又指向不存在的根目录 examples/，学习者难以从 mdBook 导航发现练习库。
- 项目说明文件有导航入口，但部分说明引用的工程目录是旧路径。

登记 FR-073、FR-076。

## 7. 配置与导航结论

根 Cargo workspace、README、项目目录和 CI 对工程布局的理解不一致，是当前工程体验的结构性问题。mdBook 导航本身的本地链接基本完整，但课程编号缺口、重复毕业验收和练习库不可发现削弱了学习路径的可导航性。

配置和 CI 在本轮只进行静态审查；由于明确跳过工具链和 mdBook 构建，所有构建行为仍未验证。
