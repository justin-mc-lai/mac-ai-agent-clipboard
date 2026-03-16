# PRD: mac-ai-agent-clipboard

## Overview

### Background
面向 AI agent / LLM 工作流的 macOS 用户，频繁执行 `Command + C` 复制提示词、上下文片段和临时草稿。用户真正需要的不是复杂的 prompt 管理后台，而是一个能快速查看最近复制历史、按分类沉淀常用内容、并一键替换当前系统剪贴板的本地工具。

### Goals
- 自动收集应用运行期间的文本剪贴板历史，并按内容去重
- 用 `sidebar + content panels` 的桌面布局承载主工作区，但继续保持 tab 作为一级导航
- 支持把最近复制内容保存到指定分类，形成可复用内容库
- 支持管理用户自定义分类，并在分类内重新编辑已保存提示词
- 点击任意历史项或分类项时，直接替换当前系统剪贴板内容
- 用浅色 slate 主题做出克制、清晰、稳定的桌面体验

### Non-Goals
- 云同步
- 团队协作与共享空间
- marketplace
- 直接调用 LLM
- MCP / agent 协议暴露
- 自动粘贴到前台应用
- 文件 / 图片剪贴板作为 V0.1 主功能
- 复杂多栏工作台、可视化编辑器、拖拽排序
- 跨设备剪贴板同步
- dark mode
- 主题切换

## Target Users
- 高频使用 ChatGPT / Claude / Codex / Cursor / AI Agent 工具的 macOS 用户
- 主要是开发者、产品经理、内容创作者、运营人员
- 对“最近复制记录”和“常用分类内容”切换频繁的重度剪贴板用户

## Core Feature Scope

### Recent Clipboard History
- 应用运行期间持续监听文本剪贴板变化
- 当用户执行 `Command + C` 或其他复制动作导致文本变化时，记录到最近历史
- 最近历史按标准化正文去重存储，不保留内容完全相同的重复行
- 相同内容再次出现时，更新命中次数与最近出现时间，而不是新增一行
- 最近历史 tab 默认作为主入口

### Category-based Saved Content
- 用户可新增分类名
- 用户可删除空的用户自定义分类
- 顶部 tab 由一个“最近使用”tab 加多个分类 tab 组成
- 分类 tab 仅展示已保存到该分类的内容
- 用户可把最近历史中的任意一条保存到分类
- 分类项支持在原分类视图内重新编辑标题、正文、分类、标签、收藏
- 分类项支持删除、再次复制回系统剪贴板
- 如果编辑时修改了分类，保存项应从原分类 tab 移动到新的分类 tab
- 系统内置分类不允许删除；非空的用户分类删除前必须先清空或迁移其中内容
- V0.1 继续保持单分类归属，不做一条内容跨多个分类

### Replace Clipboard
- 点击最近历史项时，直接把该条正文写回当前系统剪贴板
- 点击分类项时，直接把该条正文写回当前系统剪贴板
- “写回剪贴板”是核心复用动作
- V0.1 明确只做 copy back to clipboard，不做 auto paste

### Modal-based Configuration
- 设置项通过独立弹窗打开，不在主界面常驻展开
- 设置项至少包含：面板快捷键、保存快捷键、默认分类
- 分类管理通过独立弹窗打开，支持新增分类、查看当前分类列表、删除空的用户分类
- 保存内容通过独立弹窗完成，避免主界面承载过多编辑结构
- 编辑已保存提示词时，沿用保存弹窗作为统一编辑入口，而不是另造一套独立编辑界面

### Workspace Layout
- 默认桌面态采用 `sidebar + content panels` 正式布局
- tab 仍是一层主导航，负责切换“最近使用”和各分类内容
- sidebar 不是一级导航，不承载真实内容切换
- sidebar 仅承载品牌区、当前工作区提示、快捷键说明
- 顶部 topbar 承载快捷操作，至少包含：保存当前剪贴板、打开分类管理弹窗、打开设置弹窗
- 默认桌面态允许用户主动收起 sidebar
- sidebar 的展开/收起状态只在当前运行期记忆，不要求跨应用重启持久化
- 窄窗口下 sidebar 可以收起，但必须提供位于 topbar 的显式恢复入口
- 该恢复入口语义应明确为“打开工作区侧栏”或“打开信息侧栏”，而不是通用菜单

### Visual Direction
- 主界面保持单工作区、单列表、低干扰
- 使用浅色 slate 主题作为唯一主主题
- `push-svr` 只作为设计参考来源，不作为持续验收基准
- 桌面态采用 `sidebar + content panels`，但不把 sidebar 做成导航轨
- 信息层级依赖排版、间距、对比度、面板层次、边框和阴影，而不是复杂装饰

## Technical Direction
- Language: Rust
- Desktop shell: Tauri v2
- Clipboard: `arboard`
- Global hotkey: `global-hotkey`
- Tray / menu bar: tray icon
- Persistence: `rusqlite` with bundled SQLite
- Logging: `tracing`
- Frontend: vanilla TypeScript + CSS

## Data Model

### clipboard_history
- id
- title
- body
- body_normalized
- content_hash
- seen_count
- created_at
- updated_at
- last_seen_at

### prompts
- id
- title
- body
- body_normalized
- content_hash
- category_id
- tags_json
- favorite
- source = `user_saved | built_in`
- source_prompt_id
- is_hidden
- usage_count
- duplicate_hits
- 支持 `user_saved` 类型在原记录上更新标题、正文、分类、标签、收藏
- created_at
- updated_at
- last_copied_at

### categories
- id
- slug
- name
- sort_order
- source = `system | user`
- is_deletable（系统分类固定为 false；用户分类为 true）
- created_at
- updated_at

## Dedupe Rules

### Clipboard History Dedupe
1. 标准化复制到系统剪贴板的文本
2. 计算 `content_hash = sha256(body_normalized)`
3. 在 `clipboard_history` 中按 `content_hash` 查找
4. 若命中相同 hash，则不新增记录
5. 仅更新 `seen_count`、`updated_at`、`last_seen_at`

### Saved Content Dedupe
1. 保存到分类时，同样按标准化正文计算 `content_hash`
2. 在整个已保存内容库中按 `content_hash` 查找
3. 若命中相同 hash，则不新增记录
4. 仅更新 `updated_at` 与 `duplicate_hits`
5. 不覆盖 title / category / tags，也不更新 `last_copied_at`
6. built_in 的“另存为我的提示词”仍是唯一允许同正文派生副本的路径
7. 编辑已有 `user_saved` 提示词时，仍按标准化正文遵守去重边界，不应因为重新编辑而制造重复保存项

## UX Requirements
- 主界面默认桌面态必须呈现 `sidebar + content panels`
- sidebar 必须同时包含：品牌区、当前工作区提示、快捷键说明
- sidebar 不允许承担一级导航，不允许替代 tab 切换内容区
- tab 结构必须直接可见，并继续作为一级导航
- 默认首 tab 为“最近使用”
- topbar 必须承载快捷操作，不把这些操作迁移到 sidebar
- 设置项必须通过弹窗打开
- 分类管理必须通过弹窗打开
- 分类管理弹窗必须允许删除空的用户分类，并对不可删除的分类给出明确反馈
- 非空分类删除时必须显式阻断，并提示用户先迁移或删除其中内容
- 最近历史与分类列表中的主操作都是“点击即替换系统剪贴板”
- 分类 tab 中的保存项必须提供“编辑后保存”的清晰入口
- 用户应能在 2 步内完成“找到最近复制内容并重新写回剪贴板”
- 窄窗口下允许收起 sidebar，但必须能从 topbar 显式恢复
- V0.1 不要求 theme switching，且 dark mode 明确不做

## Success Criteria
- 应用运行期间，新复制的文本可以稳定进入最近历史
- 相同文本不会在最近历史中重复新增多条
- 用户可以把最近历史内容保存到分类，并在分类 tab 中再次使用
- 用户可以删除空的自定义分类，且对应分类 tab 及时消失
- 用户可以在分类 tab 内重新编辑已保存提示词，并在保存后立即看到结果
- 桌面态下，主界面具备 `sidebar + content panels` 正式布局，且 tab 仍是一级导航
- 用户可以在 3 步内完成“从最近历史保存到分类”
- 浅色 slate 主题下仍保持足够层级、可读性和焦点状态
- 窄窗口下，用户能通过 topbar 入口恢复被收起的 sidebar
