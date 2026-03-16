# Next Step Prompts: mac-ai-agent-clipboard v0.1.0

以下提示可直接用于继续推进 `v0.1.0` 收口。

---

## 1. 做最终验收

```text
请以 mac-ai-agent-clipboard/docs/beacon/v0.1.0 下的 PRD、user-story、qa/test-cases、execution/boundaries.md 为唯一范围基线，先不要扩需求。请按关键 AC 跑一轮最终验收，明确哪些是 Pass / Partial / Pending / Blocked，并把结果回填到 execution/acceptance-signoff.md 与 execution/evidence-manifest.md。
```

---

## 2. 只补执行证据，不改代码

```text
只做执行证据补齐，不改业务功能代码。请重新构建并启动 mac-ai-agent-clipboard，本地验证关键交互（最近历史、分类保存、删除空分类、分类内编辑、sidebar 收起/恢复），然后把结果整理到 docs/beacon/v0.1.0/execution/evidence-manifest.md 和 acceptance-signoff.md。
```

---

## 3. 基于 Beacon 物料继续补功能

```text
Use mac-ai-agent-clipboard/docs/beacon/v0.1.0 as the only source of truth. Read prd, user-story, qa/test-cases, execution/boundaries.md, execution/traceability-matrix.md, and execution/implementation-plan.md first. Do not regenerate requirement materials. Implement only the highest-priority incomplete item, verify it, then update acceptance-signoff.md and evidence-manifest.md.
```

---

## 4. 做 release-ready 评审

```text
请不要再扩新需求。基于 mac-ai-agent-clipboard/docs/beacon/v0.1.0 当前物料，评估 v0.1.0 是否可以进入 release-ready。输出 go / no-go 结论、主要风险、剩余缺口，并更新 release/mac-ai-agent-clipboard-v0.1.0.md。
```

---

## 5. 专注 UI 边界回归

```text
只验证 v0.1.0 的 UI 边界，不扩展功能。重点检查 sidebar + content panels、tab 是否仍为一级导航、topbar 快捷操作是否齐全、窄窗口下 sidebar 恢复入口是否明确，并将结论回填到 acceptance-signoff.md。
```
