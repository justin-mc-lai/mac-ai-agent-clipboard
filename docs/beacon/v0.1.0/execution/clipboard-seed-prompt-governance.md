# Clipboard Seed Prompt 初始化与同步规范

## 1. 目标

本文档定义 `mac-ai-agent-clipboard` 中内置 seed prompt 的初始化、升级、同步和收敛规则，避免出现以下问题：

- 剪贴板里已经整理出更好的提示词，但内置 seed 仍然停留在旧口径
- `user-prompts/`、工作流文档、Rust 常量三处长期漂移
- Beacon -> OMX / OMC 的闭环命令缺少交付回写动作
- seed 版本升级后没有真正刷新已有用户本地库

## 2. 当前实现真相

### 2.1 Seed 来源

当前内置 seed 由两部分组成：

1. 通用系统 prompt
   - 定义位置：`src-tauri/src/service.rs`
   - 常量：`BUILT_IN_PROMPTS`
2. 导入型 skill prompt
   - 定义位置：`src-tauri/src/imported_skill_prompts.rs`
   - 常量：`IMPORTED_SKILL_CATEGORIES`
   - 常量：`IMPORTED_SKILL_PROMPTS`

### 2.2 初始化链路

应用启动后执行：

`initialize() -> seed_defaults() -> seed_builtin_prompt()`

行为规则：

- 分类按固定 `id` upsert
- built-in prompt 按固定 `id` upsert
- built-in prompt 的 `title/body/tags/category` 会随 seed 刷新
- built-in prompt 不会覆盖用户手工保存的 `user_saved` prompt
- built-in prompt 可隐藏、可另存为“我的 prompt”

### 2.3 剪贴板草稿不等于 seed

当前系统存在另一条链路：

- `prepare_clipboard_draft()`
- `save_prompt_with_body()`

它的作用是把“当前系统剪贴板内容”保存成用户自己的 prompt。

这条链路不是 seed 初始化，不负责维护内置 prompt，也不应被当作 seed 的事实源。

## 3. 当前问题

### 3.1 单一事实源缺失

当前至少存在三份口径：

- `user-prompts/**`
- `docs/.../execution/skill-prompt-workflows.md`
- `src-tauri/src/imported_skill_prompts.rs`

这三处目前没有自动同步机制，只能人工维护，已经出现漂移风险。

### 3.2 Beacon -> OMX 种子口径过旧

当前内置 seed 中：

- `builtin-skill-beacon-command-to-omx`
- `builtin-skill-omx-command-beacon-closed-loop`

仍然停留在“Beacon 出物料 -> `$plan/$team` 执行”的旧闭环，没有明确要求：

- 只消费 `docs/beacon` 主链和 execution 层物料
- 不重新生成需求物料
- 使用 `omx team` 直接进入 team runtime
- 回写 `execution/delivery-manifest.json`
- 回写 `execution/change-impact.json`
- 回写 `execution/terminal.json`
- 生成 report summary 与 acceptance audit

### 3.3 Seed 版本升级逻辑存在潜在 bug

期望行为应为：

- 当本地 `built_in_seed_version` 与当前代码版本不同，执行一次 seed 刷新
- 刷新完成后再写入新版本号

当前实现却是：

- 只有“本地版本 == 当前版本”时才 seed
- 若版本不一致，会跳过 seed，再直接写入新版本号

这会导致未来版本升级时，已有用户的 built-in prompt 无法被正确刷新。

## 4. 事实源与同步规则

### 4.1 推荐事实源

建议采用以下主从关系：

- 人工可编辑主源：`user-prompts/**`
- 产品与工作流说明主源：`docs/.../execution/skill-prompt-workflows.md`
- 应用运行时快照：`src-tauri/src/imported_skill_prompts.rs`

即：

- 文案先在 `user-prompts/` 和执行文档确认
- 确认后再同步进 Rust seed 常量
- Rust 常量是“发布快照”，不是长期写作文档主源

### 4.2 同步原则

1. 新增或修改 command-template prompt 时，先改文档，再改 seed。
2. 内置 seed 不应新增高度重复条目。
3. 同一闭环场景优先复用已有 `id`，通过 upsert 刷新正文。
4. 每次变更 seed 文案时，同时检查：
   - 标题是否仍准确
   - tags 是否仍可检索
   - 所属分类是否仍合理
   - 工作流文档是否同步更新
5. 如果 seed 口径变化影响已有用户，应 bump `BUILT_IN_SEED_VERSION`。

## 5. 当前优先收敛对象

### 5.1 替换 `builtin-skill-beacon-command-to-omx`

建议保留原 `id`，更新标题与正文。

建议标题：

`Beacon / 命令模板 / 基于需求物料交给 OMX Team 实现并回写`

建议正文：

```text
beacon workflow status --project "." --version auto
beacon status --board --project-root .
omx team ralph 3:executor "Use docs/beacon as the only source of truth for the active Beacon task. Read the related user-story, prd, qa/test-cases, execution/boundaries.md, delivery-manifest.json, and change-impact.json first. Do not regenerate requirement materials. If the main chain is incomplete or blocked, stop and report the gaps. Otherwise implement the feature inside the allowed implementation scope, verify it, then write back delivery-manifest.json, change-impact.json, and terminal.json with affected projects, git refs, changed layers, completed tasks, evidence, and final status."
beacon workflow gate --project "." --version auto
beacon report latest generate --project-root . --version auto --write-summary
beacon report latest acceptance-audit --project-root . --version auto --write
```

### 5.2 替换 `builtin-skill-omx-command-beacon-closed-loop`

建议保留原 `id`，正文与上面保持同一闭环口径，但标题从 OMX 视角表达。

建议标题：

`OMX / 命令模板 / 基于 Beacon 物料执行并回写`

建议原则：

- 不再保留旧版 `$team + /prompts:architect + $ralph` 的弱闭环
- 优先使用 `omx team ralph`
- 明确“先读物料，再实现，再回写，再验收”

### 5.3 不新增第三个重叠 seed

本轮不建议再新增一个新的 Beacon -> OMX seed `id`。

原因：

- 现有条目已经足够表达该场景
- 新增第三个相似条目会增加检索和维护成本
- 用户更容易在列表里看到多个近似标题而无从选择

## 6. 初始化与升级规则

### 6.1 初始化

首次启动时：

- 创建分类
- 创建 built-in prompts
- 写入 `built_in_seed_version`

### 6.2 同版本刷新

当代码版本未变但正文调整时：

- built-in prompt 仍应允许按 `id` 自动刷新
- 用户隐藏状态、使用次数、最近复制时间应尽量保留

### 6.3 跨版本刷新

当 `BUILT_IN_SEED_VERSION` 变化时：

- 应检测“本地版本 != 当前代码版本”
- 执行 seed 刷新
- 刷新成功后再写入新版本号

### 6.4 用户自定义保护

以下内容不得被 built-in seed 覆盖：

- `source = user_saved` 的 prompt
- 用户手工编辑后的内容
- 用户自定义分类结构
- 用户偏好设置

## 7. 验收标准

满足以下条件，才算本轮 seed 文档与实现收敛完成：

1. `skill-prompt-workflows.md` 已写明 Beacon -> OMX 的“读物料 -> 实现 -> 回写 -> gate -> report”闭环。
2. `imported_skill_prompts.rs` 中相关 seed 已更新为新口径。
3. built-in prompt 在应用重启后能看到新正文。
4. 已存在的 `user_saved` prompt 不受影响。
5. seed 版本升级逻辑已修正，不会在版本 bump 时跳过刷新。
6. 新 seed 能覆盖当前剪贴板里整理出的 Beacon -> OMX delivery writeback 场景。

## 8. 本轮结论

当前剪贴板整理出的 Beacon -> OMX delivery writeback 提示词，不应只停留在临时 clipboard 内容里，应正式升级为内置 seed 的新口径，并由 execution 文档先确认、再同步到 Rust seed 常量。
