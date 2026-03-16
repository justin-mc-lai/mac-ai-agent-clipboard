# mac-ai-agent-clipboard · Beacon v0.1.0 Summary

## 版本定位

`v0.1.0` 是 `mac-ai-agent-clipboard` 的首个可交付 MVP 版本，目标是把“最近复制历史 + 分类沉淀 + 一键回写剪贴板”做成一个本地优先、低干扰、可持续整理的 macOS 工具。

本版本强调三件事：

1. **本地文本剪贴板历史可稳定采集并去重**
2. **分类化保存与分类内重编辑可闭环**
3. **桌面态采用 sidebar + content panels，但 tab 继续是一层主导航**

---

## 文档总览

### 需求定义

- PRD：`prd/mac-ai-agent-clipboard.md`
- User Story：`user-story/mac-ai-agent-clipboard.md`
- Boundaries：`execution/boundaries.md`
- QA Test Cases：`qa/test-cases/mac-ai-agent-clipboard.md`

### 设计与实现说明

- Wireframe：`design/wireframe-mac-ai-agent-clipboard.md`
- Rust / Tauri 架构：`execution/rust-tauri-architecture.md`
- Prompt 工作流：`execution/skill-prompt-workflows.md`
- Seed 治理：`execution/clipboard-seed-prompt-governance.md`
- 默认提示词库存：`execution/default-prompt-inventory.md`

### 本次补齐的交付闭环文档

- Implementation Plan：`execution/implementation-plan.md`
- Traceability Matrix：`execution/traceability-matrix.md`
- Evidence Manifest：`execution/evidence-manifest.md`
- Acceptance Sign-off：`execution/acceptance-signoff.md`
- OMX Implementation Prompts：`execution/omx-implementation-prompts.md`
- Next Step Prompts：`execution/next-step-prompts.md`
- Release：`release/mac-ai-agent-clipboard-v0.1.0.md`

---

## 当前实现快照（2026-03-16）

按仓库现有物料与最近实施轨迹看，`v0.1.0` 已经不是纯需求态，而是处于：

> **“需求主链已补齐，核心功能已落实现，交付闭环文档刚补到位，但最终验收签署仍待补证据”**

### 已有的强信号

- PRD / User Story / QA / Boundaries 已存在
- Rust / Tauri 技术方向已固化
- 分类删除、分类内编辑、seed prompt 治理等专项文档已沉淀
- 仓库代码主模块已清晰落位：
  - `src-tauri/src/service.rs`
  - `src-tauri/src/lib.rs`
  - `src-tauri/src/shell.rs`
  - `src/main.ts`
  - `src/styles.css`

### 仍需补齐的收口动作

- 针对 `AC -> TC -> Code` 做最后一轮人工验收
- 为 release 提供最新可复验的构建 / 运行 / UI 检查证据
- 把最终交付状态写回 execution 与 release 文档

---

## 当前最重要的未完事项

1. **完成最终验收签署**
   - 把关键 AC 跑完并更新 `execution/acceptance-signoff.md`
2. **补全证据索引**
   - 更新 `execution/evidence-manifest.md`
3. **明确 release 决策**
   - 决定 `v0.1.0` 是继续开发态，还是进入可发布候选态

---

## 建议的推进顺序

### 如果继续实现

先用：

- `execution/traceability-matrix.md`
- `execution/omx-implementation-prompts.md`

驱动 OMX team 按缺口继续补功能。

### 如果准备收口

先用：

- `execution/acceptance-signoff.md`
- `release/mac-ai-agent-clipboard-v0.1.0.md`

完成验收、发布与回滚口径。

---

## 一句话总结

`mac-ai-agent-clipboard` 的 `v0.1.0` 现在已经具备了 **需求、实现、执行说明** 三层基础；本轮新增文档的目的，是把它进一步推成一个像 `rolo` 那样**可执行、可验收、可回写**的 Beacon 交付目录。
