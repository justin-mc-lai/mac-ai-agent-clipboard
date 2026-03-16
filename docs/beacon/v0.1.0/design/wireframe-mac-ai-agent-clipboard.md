# Wireframe: mac-ai-agent-clipboard

## Screen A: Main Window
- 左侧静态 sidebar
  - 品牌区
  - 当前工作区提示
  - 快捷键说明
- 顶部 topbar
  - 主操作按钮：保存当前剪贴板、分类、设置
  - 窄窗口下恢复 sidebar 的入口
- 一排直接可见的 tab
  - 最近使用
  - 各分类名
- 搜索框
- 当前 tab 的单列表区域
  - 最近使用 tab：展示去重后的复制历史
  - 分类 tab：展示该分类下的已保存内容
- 点击任一列表项：直接替换当前系统剪贴板内容

## Screen B: Save Modal
- 标题
- 分类
- 标签
- 正文
- 收藏
- 保存按钮
- 来源可以是当前剪贴板，也可以是最近历史中的某条内容

## Screen C: Settings Modal
- 面板快捷键
- 保存快捷键
- 默认分类
- 保存设置按钮

## Screen D: Category Modal
- 新分类名称输入框
- 新增分类按钮
- 当前分类列表
- 分类数量概览

## Visual Direction
- 浅色 slate 主题
- 强排版、弱装饰
- 默认桌面态使用 `sidebar + content panels`
- tab 仍是一层主导航
- sidebar 是静态信息区，不做可点击导航轨
- 窄窗口下 sidebar 可收起，并由 topbar 入口恢复
