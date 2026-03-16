# Traceability Matrix: mac-ai-agent-clipboard v0.1.0

## 目的

把 `Acceptance Criteria -> Test Cases -> Implementation` 这三层关系显式化，避免只有需求、只有测试、或只有代码改动但无法串起来。

---

## 追踪矩阵

| 范围 | AC | Test Cases | 主要实现位 | 现有证据 | 当前状态 |
|---|---|---|---|---|---|
| 剪贴板历史采集与去重 | AC-001, AC-002, AC-003 | TC-001, TC-002, TC-003 | `src-tauri/src/service.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/models.rs` | PRD / User Story / QA / `rust-tauri-architecture.md` | 实现中，待最终验收 |
| 主界面 tab 与桌面布局 | AC-003a, AC-003b, AC-004, AC-015, AC-016, AC-017, AC-018, AC-019, AC-020, AC-021 | TC-004, TC-004a, TC-004b, TC-004c, TC-018, TC-019, TC-020, TC-021, TC-022, TC-023 | `src/main.ts`, `src/styles.css`, `index.html` | PRD / User Story / `../design/wireframe-mac-ai-agent-clipboard.md` / `boundaries.md` | 边界清晰，待统一验收 |
| 点击项回写系统剪贴板 | AC-005, AC-006 | TC-005, TC-006 | `src-tauri/src/service.rs`, `src/main.ts`, `src-tauri/src/shell.rs` | PRD / User Story / `rust-tauri-architecture.md` | 实现信号存在，待复测 |
| 最近历史保存到分类 | AC-007 | TC-007 | `src/main.ts`, `src-tauri/src/service.rs` | PRD / User Story / QA | 待以实际操作补证据 |
| 分类新增与 tab 更新 | AC-008 | TC-008 | `src-tauri/src/service.rs`, `src/main.ts` | PRD / User Story / QA | 待复测 |
| 删除空用户分类 / 阻断非法删除 | AC-008a, AC-008b | TC-008a, TC-008b, TC-008c | `src-tauri/src/service.rs`, `src/main.ts` | PRD / User Story / `boundaries.md` | 逻辑已定义，待收口验收 |
| 设置弹窗 | AC-009 | TC-009 | `src/main.ts`, `src-tauri/src/service.rs` | PRD / User Story / QA | 待复测 |
| 分类管理弹窗 | AC-010 | TC-010 | `src/main.ts`, `src-tauri/src/service.rs` | PRD / User Story / QA | 待复测 |
| 保存弹窗与字段编辑 | AC-011 | TC-011 | `src/main.ts`, `src-tauri/src/service.rs` | PRD / User Story / QA | 待复测 |
| 分类内编辑已保存提示词 | AC-011a, AC-011b, AC-011c | TC-011a, TC-011b, TC-011c | `src/main.ts`, `src-tauri/src/service.rs` | PRD / User Story / `boundaries.md` | 专项已推进，待统一验收 |
| 保存内容去重 | AC-012, AC-012a | TC-012, TC-012a, TC-013 | `src-tauri/src/service.rs` | PRD / User Story / QA | 规则已写明，待实测确认 |
| 删除 / 即时反映 | AC-014 | TC-014 | `src-tauri/src/service.rs`, `src/main.ts` | PRD / User Story / QA | 待验收 |
| 本地持久化与技术边界 | AC-012, AC-013, AC-014 | TC-015, TC-016, TC-017 | `src-tauri/src/service.rs`, `src-tauri/src/lib.rs`, `src-tauri/Cargo.toml`, `package.json` | PRD / Boundaries / `rust-tauri-architecture.md` | 文档明确，待发布前复核 |

---

## 使用方式

1. 每次补功能时，先确认改动落在哪一行矩阵
2. 验收时，以矩阵为索引回填状态
3. 若发现某个 AC 找不到代码位或 TC，说明需求链路不完整，需要先补文档

---

## 当前空白

当前矩阵已补出主链，但仍缺：

- 每一项的“最后一次验证时间”
- 每一项的“实际证据链接”
- 每一项的“最终状态（Pass / Partial / Pending / Blocked）”

这些应在最终验收时回填到 `acceptance-signoff.md` 与 `evidence-manifest.md`。
