# Implementation Plan：AI Vibecode Workflow Clipboard（v0.2.0）

## 1. 目标

把 v0.2.0 从“需求与设计已定义”推进到“可并行实现、可验收、可本地打包”的执行计划。

本计划以以下原则为核心：

1. **不推翻 v0.1.0**，在现有 prompt + clipboard 模型上增加 workflow layer
2. **先通用能力，再个人示例 pack**
3. **先生成稳定 prompt，再考虑复杂 workflow 可视化编辑**
4. **先完成可验收 MVP，再扩展高级配置**

---

## 2. 版本范围（v0.2.0 Must）

### Must
- workflow bundles
- step 模型
- placeholder schema
- fill before copy
- rendered preview
- system templates + user variants
- generic custom workflow model
- 基础 branch-aware step 结构（即便 Workflow Map 页面暂不完整上线）

### Should（如时间允许）
- 最简 global profile
- 通用建议 pack 的第一批 seed
- detail panel 中展示上一步/下一步/所属分支

### Deferred to v0.3.0+
- 完整 Workflow Map 页面
- project-scoped profile
- import / export
- template lint 页面
- 可视化 workflow 编辑器

---

## 3. 实施阶段

## Phase 0：基线整理

目标：在不破坏现有 v0.1.0 功能的前提下，为 v0.2.0 新模型腾出空间。

工作项：
- 保留 `clipboard_history` / `prompts` / `categories` / `app_settings`
- 明确新旧模型并存策略
- 将 built-in seed 版本更新到 `v0.2.0`
- 为 Rust / TS 层新增 bundle/step/variable 类型定义

验收：
- 现有 v0.1.0 功能仍能加载快照并运行
- 新数据表迁移不破坏旧数据

## Phase 1：数据层与渲染引擎

目标：先把 workflow 数据模型与 placeholder render 做通。

工作项：
- SQLite 新增：`template_bundles` / `template_steps` / `template_variables` / `template_profiles` / `rendered_history`
- Rust 新增模型结构
- 实现 `render_step_prompt`
- 实现 `copy_rendered_step_prompt`
- 最小校验：required / enum / 重复变量一致性

验收：
- 给定 step + variables，能得到稳定 preview
- 复制后写入系统剪贴板且写入 `rendered_history`

## Phase 2：UI 主流程

目标：把“选模板 -> 填变量 -> 预览 -> 复制”做成 MVP。

工作项：
- 新顶层导航：Recently Used / Workflow Bundles / Templates / Profiles / Settings
- bundle 列表
- step rail
- detail panel
- fill panel
- rendered preview
- copy actions

验收：
- 用户能完成主路径：选 bundle -> 选 step -> 填变量 -> 复制
- 用户能区分系统模板与用户变体

## Phase 3：系统模板与建议 pack

目标：给产品一个通用默认体验。

工作项：
- 设计第一批通用建议 pack：
  - Feature Delivery
  - Bugfix Closed Loop
  - Review / Audit
  - Release Closure
  - Research / Planning
- 将个人示例 pack 与官方建议 pack 区分开
- 提供系统模板另存为用户变体

验收：
- 至少 5 个官方建议 pack 可浏览和复制
- 用户可另存为自己的模板变体

## Phase 4：验收、打包、发布

目标：形成完整可验收交付。

工作项：
- 更新 evidence-manifest
- 完成 acceptance-signoff
- 运行构建与回归验证
- 本地打包 release 包
- 提交并推送 GitHub

建议验证命令：

```bash
pnpm build
pnpm tauri build
```

建议 release 动作：

```bash
git add .
git commit -m "Add v0.2.0 workflow clipboard planning and implementation scaffolding"
git push origin <branch>
# 如需正式 release：gh release create ...
```

---

## 4. Team 4 并行切分建议

### Worker 1：Data / Render Lane
负责：
- SQLite migration
- Rust models
- render / preview / copy commands
- rendered_history

### Worker 2：UI / Interaction Lane
负责：
- 顶层导航
- bundle list
- step detail
- fill panel
- preview panel

### Worker 3：Seed / Workflow Pack Lane
负责：
- 官方建议 pack 首批定义
- 系统模板 -> 用户变体流程
- 个人示例 pack 隔离策略

### Worker 4：Verification / Packaging Lane
负责：
- traceability 对照
- acceptance checklist
- 构建与打包
- GitHub 上传与 release 说明

---

## 5. DoD（Definition of Done）

满足以下条件，v0.2.0 才可判定为本轮实现完成：

1. workflow bundle 模型可用
2. 至少一个 bundle 含多个 step 且可复制
3. placeholder fill + preview + copy 主链可用
4. 系统模板与用户变体可区分
5. 官方建议 pack 与个人示例 pack 可区分
6. `pnpm build` 通过
7. `pnpm tauri build` 通过
8. 验收文档已更新
9. 改动已推送 GitHub

---

## 6. 本轮建议的最小实现顺序

推荐按下面顺序落地：

1. 数据表与 Rust render commands
2. UI detail + fill + preview
3. bundle 列表与 step rail
4. 通用建议 pack seed
5. acceptance / package / push

