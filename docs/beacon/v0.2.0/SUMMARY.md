# mac-ai-agent-clipboard · Beacon v0.2.0 Summary

## 版本定位

`v0.2.0` 不再把产品只定义成“提示词剪贴板”，而是把它升级为：

> **AI Vibecode Workflow Clipboard**

也就是：

- 不只保存单条 prompt
- 还要支持多步骤 workflow bundles
- 支持占位符填空
- 支持复制前 preview
- 支持用户把系统模板演化成自己的交付闭环模板
- 支持通用 custom workflow，而不只服务 Beacon / OMX
- 支持可视化 workflow / 分支排版阅读

## 本轮补齐的核心物料

- Research：`research/vibecode-ai-clipboard-brainstorm.md`
- PRD：`prd/vibecode-ai-clipboard.md`
- User Story：`user-story/vibecode-ai-clipboard.md`
- QA：`qa/test-cases/vibecode-ai-clipboard.md`
- Boundaries：`execution/boundaries.md`
- UI IA：`execution/ui-information-architecture.md`
- Workflow Map：`execution/workflow-map-page-structure.md`
- Placeholder Interaction：`execution/placeholder-form-interaction.md`
- SQLite / Tauri Data Model：`execution/sqlite-tauri-data-model.md`
- Beacon Closure Audit：`execution/beacon-closure-audit.md`

## 本轮收敛结论

v0.2.0 的产品重点不应是“继续增加更多 seed prompt”，而应是：

1. 把 prompt 升级成 workflow bundles
2. 把 prompt 文本升级成支持占位符的模板
3. 把“复制”升级成“填空 -> 预览 -> 稳定复制”的工作流
4. 给后续不同用户/不同仓库/不同 skill 的定制能力留出模型空间
5. 把 Beacon / OMX / OMC / rolo-dev 这类个人默认场景降级为“个人示例 pack”，而不是产品官方中心
6. 让复杂闭环能以可视化 workflow / 分支结构被理解和复用

## 本轮澄清补充

- Beacon / OMX / OMC / rolo-dev **不是产品官方标准 pack**
- 它们在当前项目语境中属于开发者自己的高频示例 pack
- 产品官方默认应该先提供一组**通用建议 pack**，例如：
  - Feature Delivery
  - Bugfix Closed Loop
  - Review / Audit
  - Release Closure
  - Research / Planning

## 建议实现优先级

### Must
- workflow bundles
- placeholder schema
- fill before copy
- rendered preview
- system templates + user variants
- generic custom workflow model

### Should
- project profiles
- visual workflow map
- import / export
- template lint

### Could
- visual workflow editor
- 团队模板包
- prompt chain runner 辅助视图
