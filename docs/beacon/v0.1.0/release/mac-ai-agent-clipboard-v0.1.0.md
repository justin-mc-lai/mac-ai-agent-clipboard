# Release: mac-ai-agent-clipboard v0.1.0

## 当前发布状态

**状态：候选评审中 / 未最终发布**

本文件用于把 `v0.1.0` 的 release 决策明确化，而不是默认视为已可发布。

---

## 版本目标

发布一个本地优先的 macOS 剪贴板工具，覆盖以下主链：

- 最近复制历史采集
- 分类化保存
- 分类内编辑与管理
- 一键回写系统剪贴板
- sidebar + content panels 的正式桌面布局

---

## 本次发布范围

### In Scope

- 文本剪贴板历史
- 分类与分类 tab
- 保存 / 编辑 / 删除相关交互
- SQLite 本地持久化
- Tauri v2 桌面运行
- 浅色 slate 主题

### Out of Scope

- 云同步
- 团队协作
- dark mode
- 主题切换
- auto-paste
- MCP / agent 协议暴露
- 跨设备同步

---

## 发布前检查清单

## 需求与边界

- [ ] PRD / User Story / QA / Boundaries 已对齐
- [ ] `../execution/traceability-matrix.md` 已覆盖关键 AC

## 功能验收

- [ ] 最近历史采集通过
- [ ] 去重规则通过
- [ ] 分类新增通过
- [ ] 删除空分类通过
- [ ] 阻断删除系统分类 / 非空分类通过
- [ ] 分类内编辑通过
- [ ] 点击项回写剪贴板通过
- [ ] sidebar / topbar / tab 边界通过

## 技术与运行

- [ ] 前端 build 通过
- [ ] Tauri build / dev run 通过
- [ ] SQLite 初始化与 seed 行为符合预期

## 文档与证据

- [ ] `../execution/acceptance-signoff.md` 已更新
- [ ] `../execution/evidence-manifest.md` 已更新
- [ ] 已形成 go / no-go 结论

---

## 当前主要风险

1. **最新验收证据不足**
   - 当前文档已齐，但缺最后一轮最新构建与运行证据
2. **UI 边界可能仍需细调**
   - 特别是 sidebar 收起 / 恢复与桌面态层级
3. **分类编辑与去重组合路径需重点复核**
   - 编辑正文 + 修改分类 + 去重同时发生时最容易出问题

---

## 回滚思路

如果 `v0.1.0` 的新交互或 seed 规则导致体验回退，优先按以下层级回滚：

1. 回滚 UI 交互改动
2. 回滚分类管理 / 编辑逻辑改动
3. 回滚 seed prompt 刷新逻辑改动
4. 保留 SQLite schema 与最小核心能力，避免破坏已有本地数据

---

## 当前 go / no-go

**当前结论：No-Go（暂不签最终发布）**

### 不是因为范围错误，而是因为：

- 最终验收尚未完整回填
- 最新运行证据未固化到 execution 文档
- release-ready 仍缺最后一轮集中确认

---

## 进入 Go 的条件

满足以下条件后，可把结论改成 `Go`：

1. 关键 TC 至少完成一轮最新验证
2. `../execution/acceptance-signoff.md` 明确为 `Pass` 或 `Pass with Known Gaps`
3. `../execution/evidence-manifest.md` 有最新 build / run / UI 证据
4. 没有阻断型缺口

---

## 一句话结论

`v0.1.0` 当前已具备 release candidate 的框架，但**仍需要一轮正式验收与证据补齐，才适合进入最终发布决策**。
