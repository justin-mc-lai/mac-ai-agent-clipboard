# UI Information Architecture：AI Vibecode Workflow Clipboard（v0.2.0）

## 1. 设计目标

v0.2.0 的 UI 不再只围绕“最近复制内容”组织，而要同时承载：

1. 模板浏览
2. workflow bundle 浏览
3. 占位符填空
4. rendered preview
5. 系统模板与用户变体管理
6. 可视化 workflow 阅读

原则：

- **先复制，再管理**：复制动作仍然是主动作
- **先阅读，再编辑**：workflow 先支持理解和选择，再逐步支持复杂编辑
- **先通用，再工具链特化**：UI 不把 Beacon / OMX 固化成中心导航

---

## 2. 顶层信息结构

### A. Recently Used

作用：
- 展示最近复制过的 template step / workflow bundle
- 展示最近填写过的 variable 组合
- 作为“快速回放入口”存在

### B. Workflow Bundles

作用：
- 以闭环任务为中心展示 bundle
- 适合“需求 -> 实现 -> 验证 -> closure”类工作流

例子：
- Feature Delivery
- Bugfix Closed Loop
- Release Checklist
- Review / Audit Workflow

### C. Templates

作用：
- 以单 step 模板为中心展示
- 适合用户直接搜索具体 prompt

### D. Workflow Map

作用：
- 可视化查看 bundle 的主线、支线、合流
- 让用户理解“这套 workflow 的结构”

### E. Profiles

作用：
- 为不同仓库/项目保存默认变量
- 如 repo_path、version、service_name、docs root

### F. Categories / Settings

作用：
- 分类管理
- 模板源管理
- 变量 schema 偏好
- app settings

---

## 3. 主窗口布局建议

## 3.1 Desktop Layout

### 左侧 Sidebar

承载：
- 品牌区
- 当前 workspace / active profile 概览
- 快速过滤器
  - All
  - Built-in
  - My Templates
  - Favorites
  - Recently Used
- toolchain filter
  - Beacon
  - OMX
  - OMC
  - rolo-dev
  - Custom

说明：
- Sidebar 不承载“具体模板步骤内容”
- Sidebar 是全局导航与过滤区

### 中间 Main List Panel

按顶层导航不同，承载：
- bundle 列表
- template 列表
- 最近使用列表
- profile 列表

每个列表项展示：
- title
- description
- toolchain
- tags
- source（built_in / user）
- step count / variable count
- favorite / recent indicator

### 右侧 Detail Panel

承载当前选中项详情：
- 模板或 bundle 基本说明
- step 列表
- variable schema summary
- rendered preview
- copy actions
- related workflow branches

---

## 3.2 Workflow Bundle Detail Layout

一个 bundle 详情建议拆成三层：

### Header
- bundle title
- description
- toolchain
- tags
- source
- favorite / duplicate / variant actions

### Step Rail
- step 顺序列表
- 当前 step 高亮
- 支线标记
- 推荐主线标记

### Content Area
- 当前 step 描述
- trigger 类型
- variable form 入口
- preview 区
- copy buttons

---

## 3.3 Modal / Panel Strategy

### Variable Fill Panel
- 从右侧滑出或弹窗
- 用于填写当前 step 的占位符

### Save as Variant Modal
- 基于系统模板另存为用户模板
- 可改标题、分类、标签

### Profile Modal
- 创建或编辑 project profile

### Template Import / Export Modal（后续）
- 导入/导出 bundle pack

---

## 4. 导航优先级

用户最常见路径应是：

### Path A：直接复制
Recently Used / Templates -> 选 step -> 预览 -> 复制

### Path B：闭环执行
Workflow Bundles -> 选 bundle -> 看 step -> 填变量 -> 按步骤复制

### Path C：理解复杂流程
Workflow Bundles -> Workflow Map -> 选择主线/支线 step -> 返回 detail -> 复制

### Path D：个人定制
Templates -> Save as Variant -> 编辑变量 schema / 文案 -> 放入自定义分类

---

## 5. 关键对象层级

从高到低建议如下：

1. **Bundle**
2. **Step**
3. **Variables**
4. **Rendered Prompt**
5. **Copy Actions**
6. **Source / Metadata**

不要把 metadata 放得比复制动作更显眼。

---

## 6. v0.2.0 与后续演进边界

### v0.2.0 先做
- 顶层导航结构
- bundle 列表
- step rail
- detail panel
- variable fill panel
- rendered preview

### v0.3.0 再做
- workflow map 只读视图
- profiles
- import/export

### v0.4.0 可再做
- 拖拽式 workflow 编辑器
- 分支重排
- bundle graph 编辑

