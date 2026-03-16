# Workflow Map 页面结构：AI Vibecode Workflow Clipboard（v0.2.0+）

## 1. 页面目的

Workflow Map 不是为了直接编辑 prompt 文本，而是为了回答三个问题：

1. 这个 workflow 一共有几步？
2. 哪些是主线，哪些是支线？
3. 我下一步应该复制哪条模板？

所以它的目标是：

> **帮助用户理解和选择 workflow，而不是立即做复杂图编辑。**

---

## 2. 页面组成

## 2.1 Top Bar

显示：
- 当前 bundle 名称
- 当前 profile
- 当前 toolchain
- View mode 切换：
  - List
  - Map
  - Split

动作：
- Copy current step
- Open variables
- Back to detail

---

## 2.2 Workflow Canvas

主要由节点和连线组成。

### 节点类型

1. **Start Node**
   - bundle 入口

2. **Step Node**
   - 普通 step
   - 显示 title / type / variable count

3. **Decision Node**
   - 表示条件分支或手工选择分支

4. **Merge Node**
   - 表示支线重新汇入主线

5. **Terminal Node**
   - closure / done / blocked / optional end

---

## 2.3 Side Inspector

选中任意节点后右侧显示：
- step title
- description
- trigger type
- source
- required variables
- next steps
- copy action

---

## 3. 分支排版原则

### 3.1 主线优先
- 主线放中轴
- 默认从上到下，或从左到右固定流向
- 主线连线更粗、更明显

### 3.2 支线偏移
- 支线与主线保持清晰横向/纵向偏移
- 每条支线有 branch label
- 避免多条支线交叉缠绕

### 3.3 合流显式
- 支线汇回主线时使用 merge node
- 不允许仅靠线条碰撞表示合流

### 3.4 推荐路径高亮
- 默认高亮 recommended path
- 非推荐支线弱化但仍可选

---

## 4. 节点状态设计

节点至少支持这些视觉状态：

- default
- selected
- recommended
- optional
- blocked / incomplete schema
- built_in
- user_variant

建议：
- built_in 用稳定浅色标签
- user_variant 用强调色边框
- blocked 用警示色

---

## 5. 用户操作模型

### 阅读态（v0.3.0 推荐先做）
- 点击节点查看详情
- 点击 copy 复制当前 step
- 点击 next step 快速跳转
- 点击 branch label 切换分支

### 轻交互态（后续）
- 允许折叠某条支线
- 允许切换 recommended path
- 允许按 profile 预填变量后查看 preview

### 编辑态（v0.4.0 以后）
- 拖拽 step
- 创建分支
- 调整 next step
- 配置 merge

---

## 6. 页面模式建议

### Mode A：Map Only
- 适合复杂 workflow 阅读

### Mode B：Split View
- 左侧 map
- 右侧 detail + preview
- 最适合复制前决策

### Mode C：Compact List Sync
- Map 只显示结构
- 详细 step 仍回到列表/详情页处理

建议优先做 **Split View**。

---

## 7. 数据映射建议

页面应直接消费这些字段：

### bundle
- id
- title
- description

### step
- id
- bundle_id
- step_key
- title
- description
- trigger_type
- parent_step_id
- branch_key
- branch_label
- next_steps_json
- recommended_order

### derived graph
- nodes[]
- edges[]
- branch_groups[]
- recommended_path[]

---

## 8. v0.2.0 先落什么

即使 v0.2.0 不上线完整 Workflow Map 页面，也建议先落：

- step 的 branch 数据结构
- main path / branch path 的语义
- detail panel 中显示“上一步 / 下一步 / 所属分支”

这样到 v0.3.0 做 map 时就不会推翻数据模型。

