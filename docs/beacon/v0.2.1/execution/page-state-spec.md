# 页面状态清单：AI 工作流提示词剪贴板（v0.2.1）

## 1. 工作台主页

### 最近使用 Tab
- loading：最近使用数据加载中
- empty：还没有最近使用记录
- error：最近使用数据加载失败
- selected：选中某条记录
- copied：最近使用内容复制成功

### 分类提示词 Tab
- loading：分类与提示词加载中
- empty-category：当前没有任何分类
- empty-prompts：分类存在，但当前分类下没有提示词
- error：分类或提示词加载失败
- selected：选中某条完整提示词
- copied：完整提示词复制成功

### 提示词工作流 Tab
- loading：workflow 列表加载中
- empty：当前没有 workflow
- error：workflow 加载失败
- selected：选中某个 workflow
- copied：某个 workflow step 复制成功

---

## 2. 工作流详情页

- loading：workflow 详情加载中
- empty-steps：workflow 存在，但没有步骤
- error：workflow 详情加载失败
- selected-step：当前某个 step 被选中
- branch-highlighted：当前支线被高亮
- copied：当前步骤复制成功

---

## 3. Fill Panel

- loading：变量 schema 加载中
- empty：当前 step 无变量
- editing：用户正在填写变量
- invalid：存在必填项未填或格式错误
- valid：可复制
- copied：最终文本复制成功

---

## 4. 设置与分类页

### 分类管理
- loading
- empty
- editing
- saved
- delete-confirm
- error

### Profile 管理
- loading
- empty
- editing
- saved
- error

