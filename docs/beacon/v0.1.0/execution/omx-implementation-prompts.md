# OMX Implementation Prompts: mac-ai-agent-clipboard v0.1.0

## 目的

为 `mac-ai-agent-clipboard` 的 Beacon `v0.1.0` 物料提供可直接交给 OMX 的执行提示，避免每次都重新组织上下文。

---

## 使用原则

1. `docs/beacon/v0.1.0` 是唯一需求事实源
2. 不重新生成 PRD / User Story / QA
3. 若主链不完整，先停下并报告缺口
4. 实现后必须回写 execution 层文档

---

## Prompt 1：继续实现剩余缺口

```text
Use mac-ai-agent-clipboard/docs/beacon/v0.1.0 as the only source of truth for the active task. Read:
- prd/mac-ai-agent-clipboard.md
- user-story/mac-ai-agent-clipboard.md
- qa/test-cases/mac-ai-agent-clipboard.md
- execution/boundaries.md
- execution/traceability-matrix.md
- execution/implementation-plan.md

Do not regenerate requirement materials.
If the main chain is incomplete or contradictory, stop and report the gaps first.
Otherwise implement only the highest-priority incomplete v0.1.0 item with small reversible diffs, verify it, then update:
- execution/acceptance-signoff.md
- execution/evidence-manifest.md
```

---

## Prompt 2：只做验收闭环

```text
Read the Beacon v0.1.0 materials for mac-ai-agent-clipboard and do not change feature scope. Rebuild and rerun the local app if needed, execute the highest-value acceptance checks from qa/test-cases/mac-ai-agent-clipboard.md, then update:
- execution/acceptance-signoff.md
- execution/evidence-manifest.md
- release/mac-ai-agent-clipboard-v0.1.0.md

Focus on evidence and final go/no-go clarity.
```

---

## Prompt 3：团队执行版本

```text
omx team ralph 3:executor "Use mac-ai-agent-clipboard/docs/beacon/v0.1.0 as the only source of truth. Read PRD, user-story, qa/test-cases, execution/boundaries.md, execution/traceability-matrix.md, execution/implementation-plan.md first. Do not regenerate requirement materials. Implement the highest-priority incomplete v0.1.0 item, verify it, and write back acceptance-signoff.md and evidence-manifest.md with evidence and final status."
```

---

## Prompt 4：只做文档与代码一致性检查

```text
Read-only task. Compare mac-ai-agent-clipboard implementation against docs/beacon/v0.1.0 PRD, user-story, qa/test-cases, boundaries, and traceability-matrix. Identify the most important mismatches between documented scope and current code. Do not edit files. Produce a short gap report grouped by Pass / Partial / Missing / Out-of-scope drift.
```

---

## Prompt 5：release 收口版本

```text
Treat v0.1.0 as a release-candidate review. Do not add scope. Read the Beacon materials and current execution docs, determine whether the version is release-ready, and update release/mac-ai-agent-clipboard-v0.1.0.md with:
- current scope
- completed areas
- open risks
- go / no-go
- required next actions
```
