# Findings（本轮全量审查）

- 批次：`2026-12-02_214511`
- 基线：`2388a40339d5f390c3219a2096821a7770d43d90`
- 当前状态：阶段一初步登记；问题需在后续阶段持续复核。

## FR-001：根 Cargo Workspace 成员路径与仓库实际布局不一致

- **优先级：** P1
- **状态：** Open
- **类别：** 工程配置 / 项目组织 / 文档入口
- **验证依据：** 静态审查确认（Git Tree 路径核对）；未执行 Cargo 或 CI。
- **影响范围：** 根 Cargo Workspace、README 运行指引、GitHub Actions CI。

### 证据

1. 根目录 `Cargo.toml` 的 `[workspace].members` 声明 15 个成员，全部位于根目录 `examples/` 或 `projects/` 路径下。
2. 对基线提交的完整 Git Tree 进行路径核对，15 个成员路径均不存在；仓库也不存在根目录 `examples/` 和 `projects/`。
3. 当前实践工程实际位于 `src/exercises/` 和 `src/projects/`。
4. 根目录 `README.md` 的项目结构及运行示例使用 `examples/unsafe_queue`、`projects/cli-args-parser` 等不存在的根目录路径，并提及当前 Git Tree 中不存在的根目录 `tests/`。
5. `.github/workflows/ci.yml` 在仓库根目录执行 `cargo fmt --all`、`cargo clippy --workspace`、`cargo test --doc`、`cargo test --workspace` 和 `cargo miri test --workspace`。

### 问题说明

Workspace 清单引用了当前仓库中不存在的成员目录，README 的项目入口也与实际目录结构不一致。依赖根 Workspace 的 Cargo 命令及 CI 工作流存在无法解析成员路径的前置配置问题；学习者按照 README 的示例路径也无法进入对应工程。

该问题不仅是目录命名差异，还影响根目录工程命令、CI 验证和项目入口的可信度。

### 建议调查方向（不是修订授权）

后续修订阶段应先确定唯一、稳定的项目组织方案：是将工程移回根目录，还是更新 Workspace、README、CI 和其他引用以适配当前 `src/` 布局。当前审查不实施任何迁移或修改。

### 验证限制

- 已通过 Git Tree 静态确认 15 个成员路径不存在。
- 未执行 `cargo metadata`、`cargo fmt`、`cargo test` 或 CI。
- 因此本 Finding 的目录不匹配已确认；Cargo 命令实际报错文本和 CI 运行结果未验证。
