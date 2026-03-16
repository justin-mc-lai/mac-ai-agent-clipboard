# OMX Implementation Prompts：AI Vibecode Workflow Clipboard（v0.2.0）

## 1. 直接可粘贴的主执行提示词（Chat / Codex 内）

```text
请使用 OMX Team runtime，按 4 个 executor 并行推进 /Users/apple/Developer/Personal/my_skill/mac-ai-agent-clipboard 的 v0.2.0 实现。唯一事实源是 docs/beacon/v0.2.0 下的 PRD、user-story、qa/test-cases、execution/boundaries、execution/ui-information-architecture、execution/workflow-map-page-structure、execution/placeholder-form-interaction、execution/sqlite-tauri-data-model、execution/implementation-plan、execution/traceability-matrix、design/wireframe-vibecode-ai-clipboard.md。不要重写需求物料，只在实现和交付层推进。必须保持产品通用性：官方默认 pack 是通用建议 pack，Beacon / OMX / OMC / rolo-dev 只是个人示例 pack，不得把 UI 或 seed 写死成 Beacon/OMX 中心。以 4 个 lane 并行：1) Rust/SQLite/render engine；2) TS UI/detail/fill/preview；3) built-in pack seed + user variants；4) verification/acceptance/package/release/github upload。完成后运行构建、进行本地打包 release、补齐 evidence/acceptance/release 文档，并推送到 GitHub。最终返回 changed files、构建结果、打包产物路径、回填文档清单、remaining risks。
```

---

## 2. Shell 版 OMX Team 命令

```bash
omx team 4:executor "Implement mac-ai-agent-clipboard v0.2.0 as a generic AI vibecode workflow clipboard in /Users/apple/Developer/Personal/my_skill/mac-ai-agent-clipboard. Use docs/beacon/v0.2.0 as the only source of truth, keep official default packs generic and keep Beacon/OMX/OMC/rolo-dev as personal example packs only, implement workflow bundles + steps + placeholder schema + fill-before-copy + rendered preview + user variants + branch-aware step data model, then verify with pnpm build and pnpm tauri build, backfill evidence/acceptance/release docs, commit and push to GitHub." 
```

---

## 3. 推荐的 4 Lane 分工提示

### Lane 1：Rust / SQLite / Render

```text
Worker 1 owns Rust + SQLite + render engine only. Implement bundle/step/variable/profile/rendered_history tables, Rust models, render_step_prompt, copy_rendered_step_prompt, and migration-safe coexistence with v0.1 tables. Do not edit frontend styling unless needed for compile fixes.
```

### Lane 2：UI / Fill / Preview

```text
Worker 2 owns frontend UI only. Implement top-level navigation updates, workflow bundle list, step rail, detail panel, fill variables panel, rendered preview, and copy actions. Respect docs/beacon/v0.2.0/design/wireframe-vibecode-ai-clipboard.md and do not hardcode Beacon/OMX as the product center.
```

### Lane 3：Seed / Packs / Variants

```text
Worker 3 owns built-in pack seed and user-variant flows. Add a first batch of official generic packs (Feature Delivery, Bugfix Closed Loop, Review/Audit, Release Closure, Research/Planning), keep personal example packs optional and clearly separated, and implement save-as-variant behavior without breaking existing built-in prompt rules.
```

### Lane 4：Verification / Package / GitHub

```text
Worker 4 owns verification and release closure. Update evidence-manifest, acceptance-signoff, and release/v0.2.0.md, run pnpm build and pnpm tauri build, record package artifact paths, verify git status is clean enough to commit, then prepare commit/push instructions or execute them if all checks pass.
```

---

## 4. 完成标准附加语句

可以附加到任一 OMX prompt 末尾：

```text
Return: (1) changed file list, (2) schema/migration summary, (3) UI summary, (4) verification results, (5) package artifact path, (6) Beacon doc backfill list, (7) remaining risks.
```

