# 数据关系图：分类提示词与工作流（v0.2.1）

## 1. 目标

本文件用于把 v0.2.1 中最容易混淆的 5 个对象关系讲清楚：

- Prompt Category
- Prompt Item
- Workflow
- Workflow Step
- Prompt Reference

因为当前产品既保留：

- 最近使用
- 分类提示词

又新增：

- 提示词工作流

如果关系不明确，后续很容易出现：
- 把完整提示词误当成 step
- 把 workflow 当成分类
- 不清楚 step 到底是独立数据，还是对分类提示词的引用

所以这里的目标是：

> **明确“分类提示词是素材库，工作流是组织层，step 是 workflow 中的步骤单元”。**

---

## 2. 五个核心对象定义

## 2.1 Prompt Category（分类）

作用：
- 组织完整提示词
- 便于按 skill / 项目 / 场景管理 prompt

特点：
- 是“容器”
- 不直接参与 workflow 执行顺序

示例：
- Beacon
- OMX
- Review
- Bugfix
- 我自己的 Skill

---

## 2.2 Prompt Item（分类提示词项）

作用：
- 存放一条完整提示词
- 是分类里的基本资产

特点：
- 是完整正文
- 可以直接复制
- 可以被 workflow 引用

示例：
- “Beacon 闭环实现提示词”
- “PR Review Prompt”
- “Release Note Prompt”

---

## 2.3 Workflow（工作流）

作用：
- 把多个步骤组织成一个闭环
- 让用户知道“下一步该复制什么”

特点：
- 是“组织层”对象
- 本身不一定存具体 prompt 正文
- 主要描述一组步骤的关系

示例：
- 功能开发闭环
- 修 Bug 闭环
- 发布闭环
- 我自己的项目交付闭环

---

## 2.4 Workflow Step（工作流步骤）

作用：
- workflow 内的单个执行步骤
- 用户通常逐步复制它

特点：
- 属于某个 workflow
- 有顺序
- 可标记主线或支线
- 可以自己存正文，也可以引用已有 Prompt Item

示例：
- 预检查
- 实现
- 验证
- 收口

---

## 2.5 Prompt Reference（提示词引用）

作用：
- 把某条分类提示词关联到某个 workflow step
- 避免复制出两份完全相同的 prompt 正文

特点：
- 是“引用关系”
- 允许 workflow step 复用现有 Prompt Item
- 一个 Prompt Item 可以被多个 Workflow Step 引用

---

## 3. 关系总图

```text
Prompt Category
   └── contains ──> Prompt Item

Workflow
   └── contains ──> Workflow Step

Workflow Step
   ├── may reference ──> Prompt Item
   └── may contain ──> inline step content
```

---

## 4. 结构关系图（详细）

```text
┌─────────────────────┐
│ Prompt Category     │
│ 分类                 │
└─────────┬───────────┘
          │ contains
          ▼
┌─────────────────────┐
│ Prompt Item         │
│ 分类提示词项         │
│ - 完整 prompt 正文   │
│ - 可直接复制         │
└─────────┬───────────┘
          │ referenced by
          ▼
┌─────────────────────┐
│ Prompt Reference    │
│ 提示词引用关系       │
└─────────┬───────────┘
          │ binds
          ▼
┌─────────────────────┐
│ Workflow Step       │
│ 工作流步骤           │
│ - 可为主线/支线      │
│ - 可排序             │
└─────────┬───────────┘
          │ belongs to
          ▼
┌─────────────────────┐
│ Workflow            │
│ 工作流               │
│ - 闭环结构           │
│ - 主线/支线/收口     │
└─────────────────────┘
```

---

## 5. 最关键的设计结论

## 5.1 分类提示词与 workflow 不是替代关系

- 分类提示词：保存完整 prompt
- workflow：组织多个 step 的闭环

所以不能把“提示词工作流”做成只是另一个分类视图。

---

## 5.2 Workflow Step 不一定自己拥有正文

一个 step 有两种来源：

### 方式 A：引用现有 Prompt Item
适合：
- 分类里已经有完整 prompt
- 直接复用即可

### 方式 B：独立定义 step 正文
适合：
- 某一步是 workflow 专属步骤
- 分类提示词里没有对应完整 prompt

结论：

> **Workflow Step 应支持“引用现有 Prompt Item”与“自己持有正文”两种模式。**

---

## 5.3 一个 Prompt Item 可以被多个 workflow 复用

例如：
- 同一条“PR Review Prompt”
- 可以出现在：
  - 发布闭环
  - 评审闭环
  - 个人项目交付闭环

所以不应该因为进入 workflow 就复制成多份数据。

---

## 5.4 Prompt Category 只是归档容器，不控制执行顺序

执行顺序应该由：
- Workflow
- Workflow Step
- 主线/支线关系

决定，而不是由 Category 决定。

---

## 6. 推荐的数据模型方向

## 6.1 Prompt Category
- id
- name
- type
- source

## 6.2 Prompt Item
- id
- category_id
- title
- body
- tags
- source

## 6.3 Workflow
- id
- title
- description
- source
- created_by

## 6.4 Workflow Step
- id
- workflow_id
- title
- body (可空)
- order_index
- step_type
- branch_key
- branch_parent_step_id

## 6.5 Prompt Reference
- id
- workflow_step_id
- prompt_item_id
- mode = reference | snapshot

说明：
- `reference`：始终引用 Prompt Item 最新内容
- `snapshot`：保存 workflow 建立时的快照

---

## 7. v0.2.1 建议的产品策略

首版建议先支持：

1. Workflow Step 引用 Prompt Item
2. Workflow Step 自己写正文
3. Prompt Category 与 Workflow 分开管理
4. Prompt Reference 作为中间关系存在

这样后续无论是：
- 继续做 workflow 编辑器
- 继续做 quick create skill
- 继续做导入/导出

都更稳。

