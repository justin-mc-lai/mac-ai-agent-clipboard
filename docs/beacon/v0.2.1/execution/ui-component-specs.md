# 组件级页面说明：AI 工作流提示词剪贴板（v0.2.1）

## 1. 目标

本文件用于把 v0.2.1 的页面进一步拆成组件级说明，方便后续：

- UI 细化
- 原型稿升级
- 组件实现
- 文案落位

重点不是视觉稿，而是：

> **每个组件负责什么、放在哪里、用户如何理解它。**

---

## 2. 主窗口组件拆分

## 2.1 App Header

### 作用
- 表达应用身份
- 提供全局入口

### 应包含
- 应用标题：`AI 工作流提示词剪贴板`
- 搜索框
- 设置入口
- 帮助入口

### 不应承担
- 复杂 workflow 操作
- 太多筛选器

---

## 2.2 Sidebar（左侧导航区）

### 作用
- 提供全局导航和过滤入口

### 应包含
- 当前 Profile
- 最近使用
- 官方模板包
- 我的模板包
- 收藏
- 分类过滤

### 不应承担
- 具体 step 详情
- 变量填写
- 最终预览

---

## 2.3 Bundle List（中间列表区）

### 作用
- 展示 workflow bundle 列表

### 每个列表项应包含
- 标题
- 简介
- step 数
- 标签
- 来源标记：官方 / 个人示例 / 我的模板

### 重点
用户在这个区域做的是：
> 选哪个 bundle

而不是：
> 直接在这里理解全部流程细节

---

## 2.4 Detail Panel（右侧详情区）

### 作用
- 展示当前选中 bundle 或 step 的上下文说明

### 应包含
- 标题
- 简介
- 当前步骤说明
- 上一步 / 下一步
- 所属分支
- 预览区
- 复制按钮

### 重点
Detail Panel 是“理解 + 复制”的主区域。

---

## 3. Workflow 相关组件

## 3.1 Step Rail

### 作用
- 直观展示一个 bundle 的步骤顺序

### 应包含
- 步骤编号
- 步骤标题
- 当前步骤高亮
- 支线标记
- 推荐主线标记

### 视觉重点
- 主线更明显
- 支线更轻
- 当前步骤最明显

---

## 3.2 Workflow Summary Block

### 作用
- 在不进入完整阅读图前，让用户先快速理解当前 workflow

### 应包含
- 当前步骤
- 所属分支
- 上一步
- 下一步
- 推荐路径提示

---

## 3.3 Workflow Reading View（阅读态）

### 作用
- 看懂 workflow 的主线、支线与收口

### 应包含
- 主线
- 支线
- 当前节点
- 合流点

### 不应承担
- 拖拽编辑
- 连线编辑
- 条件逻辑编辑

---

## 4. Prompt 相关组件

## 4.1 Step Description Block

### 作用
- 解释“当前步骤是干什么的”

### 应包含
- 作用说明
- 适用场景
- trigger 类型
- 来源说明

---

## 4.2 Preview Panel

### 作用
- 展示最终复制内容

### 应包含
- 完整文本预览
- 高亮替换变量
- 缺失变量提示

### 优先级
Preview 必须是详情页最重要的区域之一。

---

## 4.3 Copy Actions

### 作用
- 提供最终动作

### 推荐按钮
- 复制当前步骤
- 复制完整文本
- 仅复制命令块

### 说明
复制动作应该比“编辑结构”更显眼。

---

## 5. Fill Panel 相关组件

## 5.1 Fill Panel Header

### 应包含
- 当前 bundle 名称
- 当前 step 名称
- 来源

## 5.2 Variable Field Row

### 每行应包含
- 字段标签
- 输入控件
- 帮助文案
- 示例
- 校验提示

## 5.3 Fill Panel Footer

### 推荐按钮
- 恢复默认值
- 关闭
- 复制最终文本

---

## 6. Template Variant 相关组件

## 6.1 Save as Variant Entry

### 作用
- 从系统模板派生用户模板

### 推荐位置
- Detail Panel 主操作区附近

## 6.2 Variant Editor

### 应包含
- 新标题
- 分类
- 标签
- 模板正文

---

## 7. Profile 相关组件

## 7.1 Current Profile Badge

### 作用
- 告诉用户现在使用的是哪套默认值

### 推荐位置
- Sidebar 顶部

## 7.2 Profile Form

### 应包含
- Profile 名称
- repo_path
- branch_name
- docs_root
- version

---

## 8. 组件优先级结论

v0.2.1 / v0.2.x 后续实现时，建议优先顺序：

1. Header
2. Sidebar
3. Bundle List
4. Detail Panel
5. Step Rail
6. Fill Panel
7. Preview Panel
8. Copy Actions
9. Workflow Reading View
10. Variant Editor
11. Profile Form

也就是说：

> **先把“选 -> 填 -> 看 -> 复制”做顺，再逐步补强 workflow 阅读和个性化能力。**

