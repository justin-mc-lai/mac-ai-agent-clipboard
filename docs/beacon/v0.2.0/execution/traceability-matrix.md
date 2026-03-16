# Traceability Matrix：AI Vibecode Workflow Clipboard（v0.2.0）

## PRD -> AC -> TC -> Design / Data / Implementation

| PRD 功能点 | AC | TC | 设计/方案文档 | 预期实现面 |
|---|---|---|---|---|
| Workflow bundles | AC-001, AC-002 | TC-001, TC-002, TC-012 | `execution/ui-information-architecture.md`, `execution/workflow-map-page-structure.md`, `execution/sqlite-tauri-data-model.md` | Rust bundle model + UI bundle list |
| Placeholder schema | AC-003 | TC-004, TC-005 | `execution/placeholder-form-interaction.md`, `execution/sqlite-tauri-data-model.md` | template_variables 表 + fill panel |
| Fill before copy | AC-004 | TC-004, TC-006, TC-019 | `execution/placeholder-form-interaction.md` | fill panel + validation |
| Rendered preview | AC-005 | TC-007, TC-008, TC-018 | `execution/placeholder-form-interaction.md`, `execution/ui-information-architecture.md` | render_step_prompt + preview panel |
| System templates 只读 | AC-006 | TC-009 | `execution/boundaries.md`, `execution/sqlite-tauri-data-model.md` | source=built_in 只读逻辑 |
| 用户变体 | AC-007 | TC-010, TC-011 | `execution/ui-information-architecture.md`, `execution/sqlite-tauri-data-model.md` | save variant flow |
| 通用分类/标签 | AC-008 | TC-013, TC-014 | `prd/vibecode-ai-clipboard.md`, `execution/boundaries.md` | toolchain/category/tag filters |
| 官方建议 pack 与个人示例 pack 边界 | AC-008a, AC-008b | TC-024, TC-025 | `prd/vibecode-ai-clipboard.md`, `research/vibecode-ai-clipboard-brainstorm.md` | built-in pack seed strategy |
| 30 秒完成复制主链 | AC-009 | TC-019 | `execution/ui-information-architecture.md`, `execution/placeholder-form-interaction.md` | 主流程交互优化 |
| local-first | AC-010 | TC-016 | `execution/boundaries.md`, `execution/sqlite-tauri-data-model.md` | 本地 SQLite + Tauri 命令 |
| 不直接执行命令 | AC-011 | TC-017 | `execution/boundaries.md` | copy-only，不做 exec |
| 系统/用户/step/最终复制可辨识 | AC-012 | TC-020 | `execution/ui-information-architecture.md` | detail 元信息层 |
| profile / import-export 扩展空间 | AC-013 | 间接覆盖 | `prd/vibecode-ai-clipboard.md`, `execution/sqlite-tauri-data-model.md` | 先留表结构与入口 |
| 分支工作流建模 | AC-014 | TC-022 | `execution/workflow-map-page-structure.md`, `execution/sqlite-tauri-data-model.md` | parent_step_id / branch_key / next_steps_json |
| Workflow 可视化阅读 | AC-015 | TC-023 | `execution/workflow-map-page-structure.md`, `design/wireframe-vibecode-ai-clipboard.md` | 先 detail/step rail，后 map |

## 风险映射

| 风险 | 对应文档 | 缓解手段 |
|---|---|---|
| pack 过于个人化 | `prd/`, `execution/boundaries.md` | 官方 pack 与个人示例 pack 分离 |
| 表单过重 | `execution/placeholder-form-interaction.md` | 仅关键变量、最小字段类型 |
| workflow 复杂导致迷路 | `execution/ui-information-architecture.md`, `execution/workflow-map-page-structure.md` | step rail + recommended path |
| v0.1 / v0.2 模型冲突 | `execution/sqlite-tauri-data-model.md` | 保留旧表，新增 workflow layer |

