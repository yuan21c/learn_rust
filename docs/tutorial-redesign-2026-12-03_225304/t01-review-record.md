# T01「开发工具链与构建系统」逐项职责确认记录

> **记录状态：本轮逐项职责确认已完成；T01 整体审查尚未完成。**
>
> **对应候选：** [全局知识映射 Candidate v0.2](./knowledge-mapping-candidate-v0.2.md)
>
> **对应决策：** DEC-C03（见 `decisions.md`）
>
> 本记录归档本轮逐项讨论并经用户明确确认的结论。它不代表 Candidate v0.2 已冻结，也不代表 T01 已完成粒度、覆盖和全局一致性审查。

## 1. 审查范围与确认状态

本轮针对 `global-knowledge-inventory.md` 中 T01「开发工具链与构建系统」的 13 条源条目，逐条讨论知识归属和跨领域教学职责。

**已完成：**
- T01-01 至 T01-13 的逐条职责讨论均已获得用户明确同意。
- 对 T01-02、T01-03、T01-08、T01-09、T01-10、T01-11、T01-12、T01-13 的跨领域边界作出明确划分。
- 确认 Crate、Build Script、Cargo Features、Profiles、Cross Compilation、Toolchain/Edition/MSRV/Target、开发工具与质量保障、Cargo 发布等关键边界。

**尚未完成：**
- 知识点级映射粒度与拆分/合并合理性审查。
- Candidate 子项 ID 与原始源条目的完整父子追踪校验。
- T01 整体知识覆盖、重复、遗漏及领域职责反向验证。
- 对 T01 的审查结论进行整体验收。

因此，本记录中的职责划分标记为 **Confirmed**；T01 整体审查状态仍为 **In Progress**，不得将前者扩大解释为后者已完成。

## 2. 逐项确认结果

### T01-01 Rust 安装与工具链管理

**确认归属：D01**

- Rust 安装与开发环境初始化。
- `rustup` 的职责与使用。
- Stable、Beta、Nightly 通道。
- 工具链组件的安装、更新、移除与版本切换。

Nightly 和工具链版本管理属于开发工具链管理，不拆入 D02。

### T01-02 rustc、Cargo、Linker 与编译/链接/构建流程

按知识内容拆分职责：

| 知识内容 | 主要系统讲解领域 | 职责 |
|---|---|---|
| rustc、Cargo、Linker 的职责及基本调用 | D01 | 工具链认知与操作 |
| Cargo 驱动的工程构建流程 | D10.4 | 工程构建实践 |
| 编译与链接的底层机制 | D07 | 编译器与编译期机制 |
| 平台 ABI 对编译、链接的影响 | D09 | 平台与系统接口 |

### T01-03 Package、Crate、Manifest 与 Targets

| 知识内容 | 主要系统讲解领域 | 职责 |
|---|---|---|
| Package 的概念与组成 | D10.4 | Cargo 工程组织 |
| Manifest（`Cargo.toml`）的结构与配置 | D10.4 | 项目配置 |
| Crate 作为 Rust 编译单元的概念及其与 Module 的关系 | D02 | 语言与编译模型 |
| Cargo Package 对 Crate Targets 的定义、组织和构建 | D10.4 | 工程构建 |
| Cargo 命令及 Targets 的基本操作 | D01 | 工具操作 |

源条目 T01-03 保留为父级追踪 ID；Candidate 的 T01-03a/b 是候选子项。后续可细化子项，但不得丢失父子追踪关系。

### T01-04 Workspace 与多包组织

**确认主要归属：D10.4**

- Workspace 的概念、用途与组织结构。
- Workspace Manifest 与成员 Package 的配置。
- Workspace 级依赖、配置和构建管理。
- 多 Package 项目的组织与维护实践。

D01 只负责相关 Cargo 命令的基本操作。

### T01-05 依赖声明、版本约束与依赖解析

| 知识内容 | 主要系统讲解领域 | 职责 |
|---|---|---|
| `Cargo.toml` 中依赖声明语法与基本操作的首次引入 | D01 | 工具配置操作 |
| Dependency Specification、版本约束与 SemVer | D10.4 | 依赖管理 |
| Cargo 依赖解析机制与依赖图 | D10.4 | 依赖解析与工程组织 |
| `Cargo.lock` 的作用、生成与维护 | D10.4 | 依赖锁定与可复现构建 |

D02 不承担 Cargo 依赖解析机制的系统讲解。

### T01-06 Registry、Git/Path 依赖与源替换

**确认主要归属：D10.4**

- Crates.io、Registry 的作用与使用。
- Git Dependencies、Path Dependencies 的声明与适用场景。
- 替代 Registry、Source Replacement 等依赖源配置。
- 私有 Registry 与多来源依赖管理。
- 不同依赖来源对项目构建和维护的影响。

D01 只负责首次介绍相关 Cargo 配置和命令。

### T01-07 Features、Optional Dependencies 与 Feature Unification

| 知识内容 | 主要系统讲解领域 | 职责 |
|---|---|---|
| Cargo Features、Optional Dependencies、Feature Unification | D10.4 | Cargo 依赖与构建配置 |
| Workspace Feature 管理及其对构建结果、兼容性的影响 | D10.4 | 工程构建实践 |
| Rust 条件编译语法与语言层面的 `cfg` | D02 | 语言机制 |
| 编译期机制相关内容 | D07 | 仅在相关机制层面关联 |

Cargo Features 不等同于 Rust 语言层面的 `cfg` 属性。

### T01-08 Build Script

**确认主要系统讲解领域：D10.4**

- Build Script 的用途。
- Cargo 集成方式与执行约定。
- 输入输出及环境信息。
- 常见工程实践。

交叉边界：
- D07：仅在涉及编译期代码生成、编译器机制时关联。
- D09：仅在涉及平台系统接口或原生依赖构建时关联。

Build Script 不因参与构建过程而整体归入 D07。T01-08 保留为源条目 ID，Candidate 的 T01-08a/b 为候选子项，后续粒度审查需维持追踪关系。

### T01-09 Profiles 与构建性能

| 知识内容 | 主要系统讲解领域 | 职责 |
|---|---|---|
| Cargo Profiles 的配置、继承与使用 | D10.4 | 工程构建配置 |
| LTO、Codegen Units 的底层原理 | D07 | 编译优化机制 |
| 构建性能的测量、分析与评价 | D10.3 | 性能分析与工程实践 |

### T01-10 Cross Compilation

| 知识内容 | 主要系统讲解领域 | 职责 |
|---|---|---|
| 交叉编译工具链的安装与配置 | D01 | 工具链使用 |
| Cargo 交叉编译配置、多平台构建与交付 | D10.4 | 工程构建实践 |
| Target Triple 的组成及平台差异 | D09 | 平台与系统接口 |
| ABI、链接器及平台相关链接机制 | D09 | 平台兼容性与链接约定 |

### T01-11 Toolchain、Edition、MSRV、Target

| 知识内容 | 主要系统讲解领域 | 职责 |
|---|---|---|
| Toolchain 的安装、通道选择、版本管理 | D01 | 工具链管理 |
| Edition 的语言语义、版本演进及兼容性 | D02 | Rust 语言体系 |
| MSRV 的定义、声明及工程兼容策略 | D10.4 | 工程维护与依赖兼容 |
| Target 的选择、配置与构建用途 | D10.4 | 工程构建配置 |
| Target 对应的平台特性与系统差异 | D09 | 平台与系统接口 |

概念边界：
- Edition 不等同于 Toolchain 版本。
- MSRV 是项目最低受支持 Rust 版本约束，不只是安装某个 Rust 版本。

### T01-12 开发工具与质量保障

| 知识内容 | 主要系统讲解领域 | 职责 |
|---|---|---|
| rustfmt、Clippy、Rustdoc 等工具的安装、配置与基本使用 | D01 | 开发工具使用 |
| Lint 规则、告警处理及代码质量实践 | D10.2 | 代码质量保障 |
| API 文档规范、项目文档质量与维护 | D10.2 / D10.4 | 分别负责质量保障与工程维护 |

核心边界：D01 讲工具如何使用；D10.2/D10.4 讲如何将工具和文档实践纳入质量保障与工程维护。

### T01-13 Cargo 发布、打包与制品生成

| 知识内容 | 主要系统讲解领域 | 职责 |
|---|---|---|
| `cargo package`、`cargo publish` 等命令的基本操作 | D01 | 工具操作 |
| 发布前检查、打包内容管理 | D10.4 | 工程发布准备 |
| Crate 发布流程、版本管理与制品交付 | D10.4 | 工程发布与维护 |

D01 负责发布命令操作；D10.4 负责完整的 Package 发布工程流程。

## 3. T01 跨领域职责边界汇总

| 领域 | 本轮确认承担的 T01 职责 |
|---|---|
| D01 | Rust/rustup/Toolchain 管理；rustc、Cargo、Linker 等工具基本职责与操作；Cargo 命令；开发工具使用；交叉编译工具链配置 |
| D02 | Crate 编译单元概念及其与 Module 的关系；Edition 语言语义；Rust 条件编译语法与 cfg |
| D07 | 编译与链接底层机制；LTO、Codegen Units 原理；Build Script 涉及的编译期代码生成/编译器机制 |
| D09 | ABI、Target Triple 与平台差异；平台相关链接约定；Build Script 的平台系统接口和原生依赖构建边界 |
| D10.2 | Lint 规则、告警处理、代码质量实践、质量保障视角的 API 文档规范 |
| D10.3 | 构建性能测量、分析和评价 |
| D10.4 | Cargo Package/Manifest/Targets 工程组织、Workspace、依赖治理、Features、Build Script 工程集成、Profiles、多平台工程构建、MSRV/Target 工程配置、项目文档维护、发布和制品交付 |

以上是不同知识内容的职责划分，不意味着每个知识点都由多个领域重复系统讲解。具体知识点仍应遵守 DEC-025 的唯一主要归属原则。

## 4. 已确认结论与未完成事项

### 已确认

- 13 条源条目的职责划分均已逐项确认。
- Crate 的语言概念与 Cargo 工程组织分开。
- Build Script 主要归属 D10.4，不因参与构建而归 D07。
- Cargo Features 与语言层面的 cfg 区分。
- Profiles 配置、编译优化原理和性能评价分别由 D10.4、D07、D10.3 承担。
- Toolchain、Edition、MSRV、Target 按工具链、语言语义、工程兼容、平台差异区分。
- 工具使用与质量保障实践分开。
- Cargo 发布命令与发布工程流程分开。

### 未完成

1. **映射粒度**：检查每个源条目及子项是否达到适当的知识点粒度，尤其关注 T01-02、T01-03、T01-08、T01-09、T01-10、T01-11、T01-12。
2. **父子 ID 追踪**：检查 T01-03a/b、T01-08a/b 与源条目 T01-03、T01-08 的追踪关系，并审查是否需要进一步拆分。
3. **完整性**：检查 T01 是否存在知识遗漏、重复归属或错误收容。
4. **全局一致性**：反向检查 D01、D02、D07、D09、D10.2、D10.3、D10.4 与其他主题之间的边界。
5. **Candidate 更新**：在粒度与整体审查完成后，再决定如何将已确认职责反映到 Candidate 的知识点级表格；本记录不直接修改 Candidate v0.2。

## 5. 维护约束

- 本记录归档本轮已确认的职责结论，Candidate v0.2 仍保持原状态。
- 后续审查不得擅自改变本记录已确认的职责边界。
- 如发现与 DEC-013、DEC-025 或其他已确认决策存在冲突，应列出具体冲突、证据和影响，单独讨论并获得用户明确确认。
- 后续如需修改本记录或其他 GitHub 文件，仍须先明确告知用户修改内容和影响并获得当轮明确确认。
- 本记录不授权合并 PR；PR 合并必须另行获得用户明确确认。
