# Wireframe：AI Vibecode Workflow Clipboard（v0.2.0）

## Screen A：Main Window / Workflow Bundles

### 左侧 Sidebar
- 品牌区
- 当前 active profile
- 全局过滤：
  - All
  - Built-in Packs
  - My Packs
  - Favorites
  - Recently Used
- toolchain / workflow 分类：
  - General
  - Feature Delivery
  - Bugfix
  - Review
  - Release
  - Research
  - Custom

### 中间 List Panel
- 顶部搜索
- bundle 列表卡片：
  - 标题
  - 简介
  - tags
  - step 数
  - source（official / personal）
- 支持最近使用、收藏排序

### 右侧 Detail Panel
- bundle header
- step rail（纵向）
- 当前 step 内容说明
- `Fill Variables` 按钮
- rendered preview
- `Copy Step` / `Copy Command Only` / `Save as Variant`

---

## Screen B：Template Detail

适合单条模板浏览：
- template title
- source badge
- toolchain badge
- tags
- prompt body 原文
- variables summary
- preview
- copy actions

---

## Screen C：Fill Variables Panel

### Header
- 当前 bundle / step
- source

### Body
- 变量字段列表：
  - label
  - input
  - help text
  - example
- 支持：
  - text
  - textarea
  - path
  - enum
  - boolean

### Footer
- Reset Defaults
- Close
- Copy Rendered Prompt

右侧同步区：
- rendered preview
- 高亮替换变量
- 未填 required 提示

---

## Screen D：Workflow Detail（无独立 Map 页面时的 MVP）

使用 step rail + branch label 模拟轻量 workflow 阅读：

- Step 1：Start / Prep
- Step 2：Plan
- Step 3A：Implementation Main Path
- Step 3B：Optional Review Branch
- Step 4：Closure

在 step rail 中：
- 当前 step 高亮
- 主线更深色
- 支线带 branch badge
- 下一步按钮显式可见

---

## Screen E：Workflow Map（v0.3.0 阅读态预留）

Split View：
- 左：workflow graph
- 右：selected node detail + preview + copy

图形元素：
- Start node
- Step nodes
- Decision node
- Merge node
- Terminal node

主线：中轴排列  
支线：横向偏移  
推荐路径：高亮

---

## Screen F：Profiles / Settings

### Profiles
- Global profile 列表
- 新建 profile
- repo_path / docs root / version / default branch 默认值

### Settings
- picker hotkey
- save hotkey
- default category
- built-in seed version

---

## 视觉风格建议

- 延续 v0.1.0 的浅色 slate 风格
- 强排版、弱装饰
- 列表与详情分层清晰
- Copy 是页面最突出动作
- Workflow 阅读不应比 preview 更抢视觉中心

