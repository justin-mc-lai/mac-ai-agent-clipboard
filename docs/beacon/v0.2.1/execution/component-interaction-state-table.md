# 组件交互状态表：AI 工作流提示词剪贴板（v0.2.1）

## 1. Bundle 列表项

| 状态 | 表现 | 用户动作 |
|---|---|---|
| default | 普通显示 | 可点击进入详情 |
| hover | 高亮边框/背景 | 暗示可点击 |
| selected | 明确高亮 | 当前已选中 |
| favorite | 显示收藏标记 | 可快速识别 |
| source-official | 显示“官方”标记 | 区分官方建议 pack |
| source-personal | 显示“个人示例”标记 | 区分个人示例 pack |
| source-user | 显示“我的模板”标记 | 区分用户内容 |

## 2. Step Rail 项

| 状态 | 表现 | 用户动作 |
|---|---|---|
| default | 普通显示 | 点击切换步骤 |
| current | 当前步骤高亮 | 当前所在位置 |
| main-path | 主线样式更明显 | 强调推荐路径 |
| branch | 带支线标签 | 表示可选路径 |
| completed-read | 阅读过的步骤可弱标记 | 帮助回顾 |

## 3. Fill Panel 字段

| 状态 | 表现 | 用户动作 |
|---|---|---|
| empty | 空输入 | 等待填写 |
| dirty | 已修改 | 等待校验 |
| invalid | 错误提示 | 继续修正 |
| valid | 正常通过 | 可复制 |
| autofilled | 自动填入默认值 | 可继续修改 |

## 4. Preview Panel

| 状态 | 表现 | 用户动作 |
|---|---|---|
| loading | 占位显示 | 等待生成 |
| ready | 显示最终文本 | 可复制 |
| invalid | 显示缺失字段提示 | 返回 Fill Panel |
| copied | 显示复制成功提示 | 继续下一步 |

## 5. 分类提示词列表项

| 状态 | 表现 | 用户动作 |
|---|---|---|
| default | 普通显示 | 点击查看/复制 |
| selected | 高亮 | 当前选中 |
| editing | 显示可编辑入口 | 准备编辑 |
| copied | 复制成功提示 | 完成 |

