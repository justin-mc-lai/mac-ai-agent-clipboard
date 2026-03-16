# PRD：AI Vibecode Workflow Clipboard（v0.2.0）

## 1. 背景

`mac-ai-agent-clipboard` 的 v0.1.0 已经验证了“最近复制 + 分类沉淀 + 一键回写”的基础价值。但在真实 AI coding / vibecode 场景中，用户真正高频复用的并不是单条 prompt，而是：

1. 某类任务的**闭环工作流模板**
2. 同一模板在不同仓库/服务/版本下的**变量化变体**
3. 针对不同 toolchain / skill / custom workflow 的**稳定触发口径**

因此，产品下一阶段不应只是继续堆“提示词内容”，而应升级成一个支持：

- 多工作流模板包
- 占位符填空
- 复制前预览
- 用户自定义变体
- 多工具链、多 skill 分类
- 可视化工作流与分支排版

的本地 AI workflow clipboard。

## 2. 目标

### 2.1 产品目标

1. 让用户快速生成**稳定可执行**的 AI workflow prompt
2. 支持从“单条 prompt”升级到“多 step 闭环模板包”
3. 支持在复制前填写关键占位符，减少手工改 prompt 造成的漂移
4. 支持后续不同用户定制自己的 vibecode clipboard 软件
5. 产品底层保持通用，不把 Beacon / OMX 固化成唯一 workflow 模型

### 2.2 成功标准

- 用户能在 30 秒内完成：选择模板 -> 填关键变量 -> 复制最终 prompt
- 用户能清楚区分系统模板、用户变体、工作流阶段模板
- 至少支持 4 类 workflow bundle：需求闭环、实现闭环、修 Bug 闭环、发布闭环
- 不需要手工编辑原始长 prompt 即可得到稳定输出

## 3. 非目标

- 不直接调用 LLM
- 不直接执行 CLI
- 不做在线协作
- 不做云同步
- 不把产品变成全功能 prompt backend
- 不把产品做成只适合某一个人或某一套私有工作流的工具

## 4. 用户与场景

### 核心用户

- 高频使用 AI coding 工具的开发者
- 有规范约束的技术 PM / 架构师 / QA
- 需要跨不同 toolchain / skill / 自定义 workflow 组织稳定 prompt 的用户

### 核心场景

1. Beacon -> OMX -> rolo-dev -> Beacon 回填闭环
2. bugfix triage -> implement -> verify -> release 闭环
3. 不同仓库/不同服务/不同版本的 prompt 快速变体生成
4. 个人方法论沉淀成模板包
5. 团队/个人自定义不同 skill 组合与 workflow 分支

### 官方默认 pack 与个人 pack 的边界

产品需要区分两类内容：

1. **官方默认建议 pack**
   - 面向通用场景
   - 例如：
     - Feature Delivery
     - Bugfix Closed Loop
     - Review / Audit
     - Release Closure
     - Research / Planning

2. **个人或团队自定义 pack**
   - 例如开发者自己的 Beacon / OMX / OMC / rolo-dev pack
   - 不应被产品定义成“官方标准 pack”
   - 应视为可替换、可隐藏、可导入导出的用户侧内容

## 5. 核心功能范围

### 5.1 Workflow Bundles

模板不再只是单条，而是支持一个 bundle 下的多个 step，例如：

- preflight
- planning
- implementation
- verification
- closure

每个 step 都可单独复制，也可整包浏览。

workflow bundle 不能只支持线性步骤；模型上至少应允许：

- 线性步骤
- 可选分支
- 条件分支的可视化表达
- 手工选择下一步的分支跳转

### 5.2 Placeholder Schema

模板支持占位符定义。

建议最小 schema：

- `id`
- `label`
- `type`：`text | textarea | path | enum | boolean`
- `required`
- `default_value`
- `help_text`
- `example`

典型变量：

- `feature_name`
- `repo_path`
- `service_name`
- `version`
- `prd_path`
- `ticket_id`
- `branch_name`

### 5.3 Fill Before Copy

用户点击复制前：

1. 打开轻量变量表单
2. 填写关键占位符
3. 查看 rendered preview
4. 点击复制最终 prompt

### 5.4 Rendered Preview

必须展示最终文本：

- 占位符已替换
- 保留 markdown / shell / slash 命令结构
- 不直接修改原始模板

### 5.5 System Templates + User Variants

- 系统模板：只读，可隐藏，可复制，可另存为我的模板
- 用户模板：可编辑、可分类、可继续演化
- 用户模板可以继承系统模板，并作为变体存在

### 5.6 Toolchain / Skill 分类

至少支持：

- Beacon
- OMX
- OMC
- rolo-dev
- Custom

说明：

- 产品官方内置时，应优先提供通用建议 pack，而不是绑定某位开发者个人工作流
- Beacon / OMX / OMC / rolo-dev 在当前项目中更适合作为“开发者示例 pack / seed pack”
- `Custom` 是一等公民，不是兜底分类
- 用户必须可以定义自己的 toolchain 名称、触发面和模板结构

模板还应支持标签：

- `workflow`
- `bundle`
- `bugfix`
- `delivery`
- `review`
- `release`
- `rails`
- `go`
- `rolo`

同时建议官方默认保留一组通用标签：

- `feature-delivery`
- `bugfix`
- `planning`
- `review`
- `release`
- `research`

### 5.7 Project Profile（Should）

支持用户为某个仓库保存默认变量：

- repo_path
- default branch
- docs root
- prd path pattern
- preferred toolchain

复制模板时自动带出默认值。

### 5.8 Visual Workflow Map（Should）

支持把 workflow bundle 以可视化方式呈现，而不只是列表：

- step 节点
- 节点之间的顺序关系
- 分支/合流结构
- 当前推荐复制顺序
- 每个节点的 trigger 类型（chat / command / shell / slash / skill）

首版可先做 **只读可视化排版**，不要求拖拽编辑。

### 5.9 Import / Export（Should）

支持导出：

- 模板包
- 占位符 schema
- 分类与标签

支持导入，便于不同用户定制自己的 vibecode clipboard。

## 6. 信息架构

### 顶层导航建议

1. 最近使用
2. Workflow Bundles
3. Templates
4. Workflow Map
5. Profiles
6. Categories / Settings

### 单个模板详情建议

- 模板标题
- 模板描述
- 适用场景
- 触发面（Beacon / OMX / `$skill` / `/slash` / shell）
- 占位符表单
- rendered preview
- copy actions
- 所属 bundle / 所在分支 / 上下游 step

## 7. 数据模型建议

### template_bundles
- id
- title
- description
- category_id
- toolchain
- tags_json
- source = `built_in | user`
- sort_order
- created_at
- updated_at

### template_steps
- id
- bundle_id
- step_key
- title
- description
- prompt_body
- prompt_render_mode = `chat | command | mixed`
- copy_mode = `single | sequential`
- parent_step_id（可空）
- branch_key（可空）
- branch_label（可空）
- next_steps_json
- created_at
- updated_at

### template_variables
- id
- step_id
- variable_key
- label
- type
- required
- default_value
- options_json
- help_text
- validation_rule
- sort_order

### profiles
- id
- title
- scope = `global | project`
- repo_path
- defaults_json
- created_at
- updated_at

## 8. UX 要求

- 不破坏 v0.1.0 的低干扰、快速复制体验
- 填空必须是轻量弹窗/侧板，而不是复杂管理后台
- rendered preview 必须与最终复制文本严格一致
- 用户必须清楚知道当前复制的是：哪个 bundle、哪个 step、哪些变量值
- 系统模板和用户模板要有明显标记
- 可视化 workflow 视图中，分支排版必须让用户一眼看清“主线 / 支线 / 收口”
- 对于复杂闭环，界面应优先展示“推荐复制路径”，避免可视化图谱过度复杂

## 9. 版本拆分建议

### v0.2.0 Must

- Workflow bundles
- Placeholder schema
- Fill before copy
- Rendered preview
- System templates + user variants
- Toolchain / skill 分类
- workflow 数据模型支持分支字段，即便 UI 首版先只做基础阅读态

### v0.3.0 Should

- Project profiles
- Visual workflow map（只读）
- Import / export
- Template lint
- Bundle 推荐与最近链路

### v0.4.0 Could

- 可视化 workflow 编辑器（拖拽 / 分支排版）
- 团队模板包
- 只读共享 pack
- Prompt chain runner 辅助视图

## 10. 一句话定义

`mac-ai-agent-clipboard v0.2.0` 的目标，是把产品升级为：

> 一个本地优先、通用可定制、支持多 skill 交付闭环、多步骤 workflow bundle、占位符填空、可视化 workflow 分支表达和用户定制的 AI vibecode workflow clipboard。
