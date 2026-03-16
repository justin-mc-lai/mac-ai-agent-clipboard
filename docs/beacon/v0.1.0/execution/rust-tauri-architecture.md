# Rust + Tauri Architecture: mac-ai-agent-clipboard v0.1.0

## Decision
- Rust 负责核心业务逻辑、SQLite、剪贴板监听、历史去重规则与已保存内容管理
- Tauri v2 负责桌面壳、window、tray 与前后端桥接
- 前端使用轻量 vanilla TypeScript，避免不必要依赖

## Runtime Modules
- `src-tauri/src/service.rs`
  负责最近剪贴板历史采集、历史去重、保存内容、分类、设置与 built_in 规则
- `src-tauri/src/shell.rs`
  负责 tray、window 显隐、global hotkey 与事件广播
- `src-tauri/src/lib.rs`
  负责 app bootstrap、状态管理、Tauri command 注册，以及后台剪贴板轮询线程
- `src/main.ts`
  负责 tab 切换、列表渲染、保存弹窗、设置弹窗、分类弹窗的交互状态

## Storage Notes
- SQLite 表：`clipboard_history`、`prompts`、`categories`、`app_settings`
- `clipboard_history` 用于存储最近复制的文本历史，按 `content_hash` 去重
- `prompts` 用于存储分类归档后的可复用内容
- built_in prompt 通过 deterministic seed 初始化
- 设置项至少包含：
  - `picker_hotkey`
  - `save_hotkey`
  - `default_category_id`
  - `built_in_seed_version`

## UX Notes
- 主窗口默认隐藏启动，减少打扰
- tray 提供 open / save / recent / favorites 快捷入口
- 主界面默认桌面态采用 `sidebar + content panels`
- tab 仍是一层主导航，sidebar 仅提供静态信息区
- topbar 是唯一快捷操作承载区
- save flow、settings flow、category flow 分别通过独立弹窗承载
- 窄窗口下 sidebar 可以收起，并通过 topbar 入口恢复
- sidebar 展开/收起状态只在当前运行期记忆
- V0.1 只做 copy-back，不做 auto-paste

## Clipboard Watch Strategy
- 应用启动后在后台轮询文本剪贴板变化
- 仅当检测到新的标准化正文 hash 时写入或提升历史记录
- 应用自身写回剪贴板时，也通过同一套历史记录入口更新，保证最近列表与实际复用行为一致
