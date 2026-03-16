# Evidence Manifest: mac-ai-agent-clipboard v0.1.0

## 目的

收纳 `v0.1.0` 当前可用的需求、实现、执行与历史运行证据，明确哪些证据已经存在，哪些仍待补齐。

---

## 一、需求与边界证据

| 类型 | 路径 | 状态 | 说明 |
|---|---|---|---|
| PRD | `../prd/mac-ai-agent-clipboard.md` | available | 产品目标、范围、非目标、技术方向 |
| User Story | `../user-story/mac-ai-agent-clipboard.md` | available | AC 基线 |
| QA Test Cases | `../qa/test-cases/mac-ai-agent-clipboard.md` | available | TC 清单 |
| Boundaries | `boundaries.md` | available | in-scope / out-of-scope 与交互边界 |
| Wireframe | `../design/wireframe-mac-ai-agent-clipboard.md` | available | 视觉结构参考 |

---

## 二、实现说明证据

| 类型 | 路径 | 状态 | 说明 |
|---|---|---|---|
| Rust / Tauri 架构 | `rust-tauri-architecture.md` | available | 模块职责与运行时结构 |
| Prompt 工作流 | `skill-prompt-workflows.md` | available | Beacon / OMC / OMX / Rolo Dev 提示词链路 |
| Seed 治理 | `clipboard-seed-prompt-governance.md` | available | seed 初始化与升级规则 |
| 默认提示词库存 | `default-prompt-inventory.md` | available | 当前内置 prompt inventory |
| Traceability | `traceability-matrix.md` | available | AC -> TC -> Code 追踪 |
| Implementation Plan | `implementation-plan.md` | available | 当前实施拆解 |

---

## 三、代码证据

| 层 | 路径 | 状态 | 说明 |
|---|---|---|---|
| Backend | `src-tauri/src/service.rs` | available | 历史、分类、保存、seed 主逻辑 |
| Backend | `src-tauri/src/lib.rs` | available | Tauri bootstrap / command 注册 |
| Backend | `src-tauri/src/shell.rs` | available | tray / hotkey / shell 相关 |
| Backend | `src-tauri/src/models.rs` | available | 数据模型 |
| Backend | `src-tauri/src/imported_skill_prompts.rs` | available | 导入型 prompt seed |
| Frontend | `src/main.ts` | available | tab / modal / sidebar 交互 |
| Frontend | `src/styles.css` | available | slate 主题与布局 |
| Packaging | `package.json`, `src-tauri/Cargo.toml` | available | 版本与依赖基线 |

---

## 四、历史运行证据

> 注意：以下是**历史实施轨迹中的运行信号**，不是本次会话重新执行后的最新验收结果。

| 日期 | 证据来源 | 信号 | 状态 |
|---|---|---|---|
| 2026-03-14 | OMX trace | Tauri app 曾被重启并进入本地开发运行态 | historical |
| 2026-03-14 | OMX trace | Vite dev server 曾返回 `http://localhost:1420/` | historical |
| 2026-03-14 | OMX trace | sidebar 切换问题曾被修复并重新启动验证 | historical |
| 2026-03-14 | OMX trace | seed prompt 与刷新逻辑曾同步更新 | historical |

---

## 五、当前仍需补齐的证据

| 缺口 | 建议补法 |
|---|---|
| 最新构建证据 | 重新执行一次前端 build / Tauri build，并记录结果 |
| 最新运行证据 | 重新启动本地应用并记录 UI 状态 |
| 关键 AC 手工验收结果 | 按 `../qa/test-cases/mac-ai-agent-clipboard.md` 跑一轮并回填 `acceptance-signoff.md` |
| 版本是否 release-ready | 在 `../release/mac-ai-agent-clipboard-v0.1.0.md` 中明确 |

---

## 六、当前结论

`v0.1.0` 目前已经具备：

- 需求证据
- 边界证据
- 架构证据
- 代码位置证据
- 一部分历史运行信号

但仍**缺最后一轮可复验的最新执行证据**，因此当前更适合定义为：

> **“可继续推进收口的候选版本”，而不是已经最终签署完成的 release 版本。**
