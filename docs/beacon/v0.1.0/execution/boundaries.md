# Boundaries: mac-ai-agent-clipboard v0.1.0

## In Scope
- 运行期间自动采集文本剪贴板历史
- 默认桌面态采用 `sidebar + content panels` 正式布局
- 最近使用 tab 展示去重后的复制历史
- 分类 tab 展示已保存到该分类的内容
- tab 继续作为一级导航
- sidebar 只承载品牌区、当前工作区提示、快捷键说明
- topbar 承载快捷操作：保存当前剪贴板、分类、设置
- 点击最近历史项或分类项时直接替换系统剪贴板内容
- 新增分类名
- 删除空的用户自定义分类
- 通过弹窗进行设置配置
- 通过弹窗进行分类管理
- 通过弹窗把当前剪贴板或最近历史保存到分类
- 在分类视图内重新编辑已保存提示词并保存
- local SQLite persistence
- Rust + Tauri v2 implementation

## Out of Scope
- 云同步
- 团队协作
- marketplace
- OCR / screenshot capture
- MCP exposure
- direct LLM invocation
- auto-paste to frontmost app
- dark mode
- 主题切换
- file / image clipboard as V0.1 primary feature
- 跨设备同步最近历史
- 复杂看板、多栏预览编辑器、拖拽式信息架构
- sidebar 充当一级导航
- sidebar 承载快捷操作或真实内容切换
- 删除系统内置分类
- 删除非空分类时直接级联清空其中内容

## Clipboard History Boundary
- 仅记录应用运行期间观察到的文本剪贴板变化
- 不承诺回溯应用启动前的系统剪贴板历史
- 仅处理文本内容，不处理文件、图片、富文本格式差异

## Saved Content Boundary
- 分类内容仍沿用已保存 prompt 数据模型
- 按正文去重，不因标题变化创建新记录
- built_in 的“另存为我的提示词”仍是唯一允许同正文派生副本的路径
- 用户自定义分类仅在 `is_deletable = true` 且分类为空时允许删除
- 非空用户分类删除必须先迁移或删除其中保存项
- 已保存提示词允许在分类 tab 内重新编辑标题、正文、分类、标签、收藏
- 编辑后若分类改变，保存项应从原分类集合移动到新的分类集合

## Interaction Boundary
- 主界面优先服务于“找内容并回写剪贴板”
- 设置和分类管理不常驻在主界面，而是按需弹窗打开
- topbar 是唯一快捷操作承载区
- sidebar 是静态信息分区，不允许出现 hover 高亮、active 态、可点击导航暗示
- V0.1 不做自动粘贴，不接管用户后续输入动作

## Responsive Boundary
- 窄窗口下允许收起 sidebar
- 收起后的 sidebar 必须通过 topbar 中语义明确的入口恢复
- 默认桌面态允许用户主动收起 sidebar
- sidebar 展开/收起状态只在当前运行期记忆，不要求跨应用重启持久化

## Visual Boundary
- 浅色 slate 主题是 V0.1 唯一主主题
- 不再使用“黑白主题”作为正式口径
- `push-svr` 仅作为设计参考来源，不是持续验收基准
