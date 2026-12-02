# 知识模块审查：宏系统（064–073）

- 批次：2026-12-02_214511
- 基线：2388a40339d5f390c3219a2096821a7770d43d90
- 审查状态：Completed（静态内容审查）
- 运行验证：未执行。

## 1. 模块结构

064–065 介绍 macro_rules!，066–068 介绍过程宏基础、TokenStream 和 derive，069–073 进入派生宏、属性宏、函数式宏、调试及 crate 发布组织。

从声明式宏到过程宏的顺序合理；proc-macro crate 的工程边界、Syn/Quote 和 proc_macro_crate 的作用均有覆盖。但宏系统是 Rust 的独立复杂领域，章节中存在多处 API 使用和展开逻辑错误，且 064 与 065 的基础语法、匹配和卫生内容重复较多。

## 2. 逐章审查要点

- **064 macro_rules!：** 覆盖匹配器、片段说明符、重复、卫生和导出。calculate! 多表达式匹配器的分隔符与调用形式不一致；卫生示例把调用方传入的标识符当成宏定义内部标识符，错误声称不会遮蔽调用方变量。登记 FR-028。
- **065 声明式宏进阶：** 递归、导出和宏设计模式有价值；卫生示例重复了 064 的错误模型。impl_getter! 把字段标识符直接放入返回类型位置，生成的 Rust 类型无效。登记 FR-029。
- **066 过程宏简介：** 对 proc-macro crate 只能导出过程宏入口、过程宏在宿主机执行、proc_macro_crate 的用途解释总体正确。
- **067 TokenStream：** TokenTree 类型和 Span 概念有覆盖；应避免把 TokenStream 的内部存储结构当成稳定公开保证。
- **068 自定义 derive：** Syn 2 的 DeriveInput、Generics 和 quote! 基本使用方向正确；但生成的 API 路径与属性解析仍需和后续章节一起核对。
- **069 派生宏输入输出：** 声明 derive helper attribute 为 serialize_lite，并在字段上使用 #[serialize_lite(skip)]；但 has_skip_attr 只检查 Meta::Path(skip)，没有解析 Meta::List(serialize_lite(skip))，因此跳过字段的逻辑不会生效。登记 FR-031。
- **070 属性宏：** 代码导入 syn::AttributeArgs、NestedMeta，并访问 MetaNameValue.lit；这些是 Syn 1 风格 API，与本项目说明采用的 Syn 2 API 不兼容。登记 FR-030。
- **071 函数式宏：** 把输入 TokenStream 直接转成 String 后插入 quote!，对于字符串字面量会保留输入 token 的引号文本，生成的 query 内容可能额外包含引号；应解析 LitStr 并取其 value。登记 FR-033。
- **072 过程宏内部原理：** 把 parse_macro_input! 当作返回 Result 的表达式再 match；该宏解析成功时直接得到目标语法节点，失败时生成编译错误 TokenStream 并提前返回，不返回 Result。代码与 066/068 的说明自相矛盾。登记 FR-032。
- **073 crate 组织与发布：** API crate + derive crate 并通过 re-export 提供用户体验的组织方式合理。

## 3. 本模块 Findings

- FR-028：macro_rules! 多表达式匹配器与卫生示例错误（P1）。
- FR-029：getter 宏把字段标识符当作返回类型（P1）。
- FR-030：属性宏使用与 Syn 2 不兼容的 Syn 1 API（P1）。
- FR-031：derive helper attribute 的 skip 解析逻辑无法匹配示例语法（P1）。
- FR-032：parse_macro_input! 被错误地当成 Result 使用（P1）。
- FR-033：函数式宏对字符串字面量的 TokenStream 转换保留了引号（P2）。

## 4. 模块结论

宏系统的主题覆盖和总体顺序合理，但示例正确性问题较集中。尤其 Syn 版本混用和 parse_macro_input! 的错误使用，会直接阻碍学习者建立正确的过程宏开发模型。应先统一全书 Syn 版本与示例 API，再检查所有宏展开代码的输入/输出类型和错误处理路径。

