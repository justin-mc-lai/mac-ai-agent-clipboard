# Implementation Plan: mac-ai-agent-clipboard v0.1.0

## 目标

把 `v0.1.0` 从“已有需求物料 + 已落一部分实现”推进到“功能闭环明确、验收路径清晰、可进入发布评审”。

---

## 当前基线

### 已有文档基线

- PRD：`../prd/mac-ai-agent-clipboard.md`
- User Story：`../user-story/mac-ai-agent-clipboard.md`
- QA：`../qa/test-cases/mac-ai-agent-clipboard.md`
- Boundaries：`boundaries.md`

### 已有代码基线

- Rust backend:
  - `src-tauri/src/service.rs`
  - `src-tauri/src/lib.rs`
  - `src-tauri/src/shell.rs`
  - `src-tauri/src/models.rs`
  - `src-tauri/src/imported_skill_prompts.rs`
- Frontend:
  - `src/main.ts`
  - `src/styles.css`

---

## 工作流拆分

## Workstream A：剪贴板历史与本地持久化

### 范围

- 文本剪贴板历史采集
- 标准化正文去重
- `clipboard_history` / `prompts` / `categories` / `app_settings` 持久化

### 目标结果

- 最近使用 tab 能稳定展示新增文本
- 重复文本不会新增多条
- 相同文本再次命中时更新 `seen_count` / `last_seen_at`

### 主要代码位

- `src-tauri/src/service.rs`
- `src-tauri/src/lib.rs`
- `src-tauri/src/models.rs`

### 当前判断

- **实现信号较强**
- **最终回归验证仍需补**

---

## Workstream B：桌面布局与主交互

### 范围

- sidebar + content panels
- tab 继续作为一层主导航
- topbar 快捷操作
- 窄窗口下 sidebar 收起 / 恢复

### 目标结果

- 桌面态布局稳定
- sidebar 只承载静态信息
- topbar 承载保存 / 分类 / 设置
- 不把 sidebar 做成一级导航

### 主要代码位

- `src/main.ts`
- `src/styles.css`
- `index.html`

### 当前判断

- **边界口径已清楚**
- **UI 一致性和最终手测仍待补证据**

---

## Workstream C：分类管理与已保存提示词编辑

### 范围

- 新增分类
- 删除空的用户分类
- 阻断删除系统分类与非空用户分类
- 在分类视图内重编辑提示词
- 修改分类后移动到新 tab

### 目标结果

- 分类生命周期闭环
- 保存弹窗兼做编辑弹窗
- 分类迁移与去重规则不冲突

### 主要代码位

- `src-tauri/src/service.rs`
- `src/main.ts`

### 当前判断

- **实现信号存在**
- **需要按 AC / TC 做显式验收**

---

## Workstream D：Seed Prompt 与默认提示词治理

### 范围

- built-in prompt / imported skill prompt
- seed 刷新逻辑
- 文档与 Rust seed 常量同步

### 目标结果

- 文档口径与运行时 seed 不漂移
- 版本 bump 时能正确刷新内置 seed
- Beacon / OMC / OMX / Rolo Dev prompt 可追踪

### 主要代码位

- `src-tauri/src/imported_skill_prompts.rs`
- `src-tauri/src/service.rs`
- `clipboard-seed-prompt-governance.md`
- `default-prompt-inventory.md`
- `skill-prompt-workflows.md`

### 当前判断

- **文档治理已明显成型**
- **后续重点转到收口验证**

---

## Workstream E：验收与发布收口

### 范围

- AC / TC 覆盖关系
- 最终运行验证
- 发布前检查
- 回滚口径

### 目标结果

- 明确哪些已经 Pass、哪些是 Partial / Pending
- 形成 release-ready 决策基础

### 当前判断

- **本次文档补齐后已具骨架**
- **最终证据仍需更新**

---

## 推荐执行顺序

1. 按 `traceability-matrix.md` 确认 AC / TC / 代码映射
2. 做一轮 focused 验收，更新 `acceptance-signoff.md`
3. 以 `evidence-manifest.md` 收纳最新证据
4. 再决定是否进入 `../release/mac-ai-agent-clipboard-v0.1.0.md` 的 release-ready 状态

---

## 完成定义（DoD）

满足以下条件，`v0.1.0` 才算进入可发布候选：

- 关键 AC 有明确实现归属
- 关键 TC 至少完成一次手工或脚本化验证
- 已知边界与 out-of-scope 没被破坏
- release 文档中的前置检查可执行
- 接受“当前版本可交付”这一结论的人，能从文档中看出证据来源
