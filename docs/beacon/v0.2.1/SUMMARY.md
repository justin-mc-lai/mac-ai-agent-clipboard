# mac-ai-agent-clipboard · Beacon v0.2.1 总览

## 版本定位

`v0.2.1` 是下一轮产品设计基线版本，重点不是继续扩实现，而是先把下面三件事彻底讲清楚：

1. **产品第一主要语言是中文**
2. **页面结构和交互流程要先完整可读**
3. **在保留 v0.1.0 多 Tab 使用习惯的前提下，引入“提示词工作流”新能力**

一句话定义：

> **v0.2.1 是一个中文优先、原型优先、多页面 + 多 Tab 协同的 AI 工作流提示词剪贴板设计版。**

---

## 本版本的设计核心

### 1. 保留 v0.1.0 的使用习惯
用户原来的主使用路径不能丢：

- 最近使用（复制粘贴板）
- 分类下的提示词

也就是说，用户依然可以像 v0.1.0 一样：

- 先看最近复制内容
- 再进入某个分类
- 直接复制某条完整 prompt

### 2. 新增 v0.2.1 的核心能力
新增的不是“替代分类”，而是：

- **提示词工作流**
- 用户可以从已有分类中的提示词中挑选步骤
- 把这些步骤组合成一个闭环 workflow
- 再在 workflow 中按步骤填写变量、预览和复制

### 3. 多页面结构先于实现
v0.2.1 要先明确：

- 哪些是主页面
- 哪些页面里有 Tab
- 页面之间如何跳转
- 工作流和分类提示词如何关联

---

## v0.2.1 设计后的产品结构

### 页面层级

1. **工作台主页**
   - 包含主 Tab：最近使用 / 分类提示词 / 提示词工作流

2. **工作流详情页**
   - 查看某个 workflow 的步骤、主线、支线、变量和预览

3. **工作流编辑页**
   - 从现有分类提示词中选择步骤，组成闭环

4. **设置与分类页**
   - 分类管理
   - Profile 管理
   - 偏好设置

### Tab 层级

#### 工作台主页保留三大主 Tab
- **最近使用**
- **分类提示词**
- **提示词工作流**

这三者不是互相替代，而是三种不同入口：

- 最近使用：快速回放
- 分类提示词：管理完整 prompt 资产
- 提示词工作流：把多个 prompt 组合成闭环流程

---

## 核心交付物

### 需求主链
- Research：`research/v0.2.1-design-direction.md`
- PRD：`prd/vibecode-ai-clipboard-v0.2.1.md`
- User Story：`user-story/vibecode-ai-clipboard-v0.2.1.md`
- QA：`qa/test-cases/vibecode-ai-clipboard-v0.2.1.md`

### 设计层
- Boundaries：`execution/boundaries.md`
- UI 信息架构：`execution/ui-information-architecture.md`
- UI 可视化边界：`execution/ui-visual-boundaries.md`
- 中文 UI 文案规范：`execution/ui-copywriting-guidelines.md`
- 组件级页面说明：`execution/ui-component-specs.md`
- 页面路由总表：`execution/page-routing-matrix.md`
- 信息架构总图：`execution/information-architecture-map.md`
- 页面状态清单：`execution/page-state-spec.md`
- 组件交互状态表：`execution/component-interaction-state-table.md`
- 页面级验收清单：`execution/page-acceptance-checklist.md`
- 数据关系图：`execution/workflow-data-relationship-diagram.md`
- 快速创建 Workflow / 导入 Skill：`execution/workflow-quick-create-skill.md`
- 交互流程图：`execution/interaction-flow-diagrams.md`
- 完整草稿图：`design/wireframe-vibecode-ai-clipboard-v0.2.1.md`
- 分类提示词页草稿图：`design/wireframe-category-prompts-v0.2.1.md`
- 工作流编辑页草稿图：`design/wireframe-workflow-editor-v0.2.1.md`
- 工作流详情页草稿图：`design/wireframe-workflow-detail-v0.2.1.md`
- 设置与分类页草稿图：`design/wireframe-settings-and-categories-v0.2.1.md`
- 工作流编辑页交互规则：`execution/workflow-editor-interaction-rules.md`
- 验收签署：`execution/acceptance-signoff.md`
- 证据清单：`execution/evidence-manifest.md`
- Release 草案：`release/v0.2.1.md`

---

## 本版本的硬要求

1. 必须先有完整草稿图
2. 必须先有完整交互流程图
3. 必须明确主页面与主 Tab 关系
4. 必须保留 v0.1.0 的“最近使用 + 分类提示词”路径
5. 必须明确“提示词工作流”如何从分类提示词中选步骤形成闭环
6. 文档和 UI 说明必须以中文为主
7. 提示词正文语言不做硬要求

---

## 版本边界

### v0.2.1 要做
- 设计澄清
- 页面澄清
- Tab 澄清
- workflow 关联澄清
- 中文文案规范
- 页面状态与组件交互说明

### v0.2.1 不强制做
- 新一轮代码实现
- 新一轮 release 打包
- GitHub release 重新发布
- 完整 workflow editor 实现

