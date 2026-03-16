# Default Prompt Inventory: mac-ai-agent-clipboard v0.1.0

## 1. Purpose

本文档把 `mac-ai-agent-clipboard` 当前内置的默认提示词梳理成可读清单，方便对齐产品口径、执行文档和 Rust seed 常量。

它是文档层 inventory，不是运行时单一事实源。运行时 authoritative source 仍然是：

- `src-tauri/src/service.rs`
- `src-tauri/src/imported_skill_prompts.rs`

## 2. Current Totals

- 通用 built-in prompts：6
- Beacon prompts：38
- OMC prompts：22
- OMX prompts：23
- Rolo Dev prompts：23
- 总计：112

## 3. Seed Sources

### 3.1 Built-in prompts

定义位置：

- `src-tauri/src/service.rs::BUILT_IN_PROMPTS`

定位：

- 通用翻译、总结、润色、代码审查、PR 描述、行动项提取

### 3.2 Imported skill prompts

定义位置：

- `src-tauri/src/imported_skill_prompts.rs::IMPORTED_SKILL_PROMPTS`

定位：

- Beacon
- OMC
- OMX
- Rolo Dev

## 4. Built-in Prompt Inventory

### 4.1 通用 built-in prompts（6）

- `builtin-translate-faithful` · 精准翻译成中文
- `builtin-summary-dense` · 长文本总结
- `builtin-polish-clear` · 提升表达清晰度
- `builtin-code-review` · 代码审查清单
- `builtin-pr-description` · PR 描述模板
- `builtin-action-items` · 行动项提取

## 5. Imported Skill Prompt Inventory

### 5.1 Beacon（38）

需求与收敛：

- `builtin-skill-beacon-init` · Beacon / 初始化需求物料目录
- `builtin-skill-beacon-doctor` · Beacon / 诊断当前需求物料缺口
- `builtin-skill-beacon-status` · Beacon / 查看当前需求推进状态
- `builtin-skill-beacon-think` · Beacon / 需求收敛与风险梳理
- `builtin-skill-beacon-ask` · Beacon / 基于上下文追问关键缺口
- `builtin-skill-beacon-analyze` · Beacon / 方案与竞品视角分析
- `builtin-skill-beacon-brainstorm` · Beacon / 发散方案再收敛
- `builtin-skill-beacon-jtbd` · Beacon / 按 JTBD 定义真实任务
- `builtin-skill-beacon-persona` · Beacon / 梳理目标用户画像
- `builtin-skill-beacon-kano` · Beacon / 用 KANO 评估需求价值
- `builtin-skill-beacon-moscow` · Beacon / 用 MoSCoW 划定版本范围
- `builtin-skill-beacon-version` · Beacon / 拆分版本节奏
- `builtin-skill-beacon-roadmap` · Beacon / 输出路线图与里程碑

规格产物：

- `builtin-skill-beacon-user-story` · Beacon / 用户故事与验收口径
- `builtin-skill-beacon-prd` · Beacon / PRD 草案与功能边界
- `builtin-skill-beacon-api-design` · Beacon / 设计接口契约
- `builtin-skill-beacon-data-dictionary` · Beacon / 数据字典与字段边界
- `builtin-skill-beacon-ui-spec` · Beacon / UI 规格说明
- `builtin-skill-beacon-wireframe` · Beacon / 输出线框草图描述
- `builtin-skill-beacon-design` · Beacon / 用设计思维校正方案
- `builtin-skill-beacon-prompt` · Beacon / 优化提示词口径

测试与发布：

- `builtin-skill-beacon-test-case` · Beacon / 测试用例与验收覆盖
- `builtin-skill-beacon-auto-test` · Beacon / 生成自动化测试思路
- `builtin-skill-beacon-test-progress` · Beacon / 汇总测试进度与阻塞
- `builtin-skill-beacon-release` · Beacon / 生成发布清单
- `builtin-skill-beacon-report` · Beacon / 输出版本汇报摘要
- `builtin-skill-beacon-evolution-summary` · Beacon / 版本演进变化总结

记忆与调试：

- `builtin-skill-beacon-remember` · Beacon / 沉淀关键决策
- `builtin-skill-beacon-recall` · Beacon / 回忆既有决策与经验
- `builtin-skill-beacon-debug` · Beacon / 需求与验收口径排错
- `builtin-skill-beacon-team` · Beacon / 协同推进完整物料链路
- `builtin-skill-beacon-ralph-bridge` · Beacon / 对接 OMC 或 OMX 长任务
- `builtin-skill-beacon-workflow` · Beacon / 一次性推进完整需求物料

命令模板：

- `builtin-skill-beacon-command-workflow` · Beacon / 命令模板 / 完整工作流启动
- `builtin-skill-beacon-command-materials` · Beacon / 命令模板 / 分阶段产出物料
- `builtin-skill-beacon-command-gate` · Beacon / 命令模板 / 验证与发布收口
- `builtin-skill-beacon-command-to-omx` · Beacon / 命令模板 / 基于需求物料交给 OMX Team 实现并回写
- `builtin-skill-beacon-command-to-omc` · Beacon / 命令模板 / 交给 OMC 执行

### 5.2 OMC（22）

基础与顾问：

- `builtin-skill-omc-setup` · OMC / 会话初始化并对齐上下文
- `builtin-skill-omc-doctor` · OMC / 环境与执行面诊断
- `builtin-skill-omc-ask-claude` · OMC / 用 Claude 视角给第二意见
- `builtin-skill-omc-ask-codex` · OMC / 用 Codex 视角审查实现
- `builtin-skill-omc-ask-gemini` · OMC / 用 Gemini 视角审查体验与表达
- `builtin-skill-omc-deep-interview` · OMC / 需求澄清后再行动
- `builtin-skill-omc-ralplan` · OMC / 先做共识计划再执行
- `builtin-skill-omc-ccg` · OMC / Codex 与 Gemini 联合评审

执行与运行态：

- `builtin-skill-omc-team-claude` · OMC / 用 Claude 团队模式推进
- `builtin-skill-omc-team-codex` · OMC / 让 Codex 工作者并行处理代码任务
- `builtin-skill-omc-team-gemini` · OMC / 让 Gemini 工作者并行处理体验任务
- `builtin-skill-omc-ultrawork` · OMC / 最大化并行推进
- `builtin-skill-omc-autopilot` · OMC / 从分析到验证自动闭环
- `builtin-skill-omc-ralph` · OMC / 持续推进直到完成
- `builtin-skill-omc-wait` · OMC / 评估是否应等待或稍后继续
- `builtin-skill-omc-note` · OMC / 记录本轮关键笔记
- `builtin-skill-omc-hud` · OMC / 汇报当前运行态与关注点

命令模板：

- `builtin-skill-omc-command-closed-loop` · OMC / 命令模板 / 从澄清到实现闭环
- `builtin-skill-omc-command-team-codex` · OMC / 命令模板 / 用 Codex 工作者做代码审查或实现
- `builtin-skill-omc-command-team-gemini` · OMC / 命令模板 / 用 Gemini 工作者做 UI 或文档
- `builtin-skill-omc-command-ask-ccg` · OMC / 命令模板 / Ask 与 CCG 顾问流
- `builtin-skill-omc-command-ops` · OMC / 命令模板 / 运行态检查与等待恢复

### 5.3 OMX（23）

基础与角色：

- `builtin-skill-omx-setup` · OMX / 启动前对齐仓库与任务目标
- `builtin-skill-omx-doctor` · OMX / 执行环境快速诊断
- `builtin-skill-omx-help` · OMX / 推荐当前最合适的模式
- `builtin-skill-omx-status` · OMX / 查看当前工作状态并给下一步
- `builtin-skill-omx-plan` · OMX / 先计划后实现
- `builtin-skill-omx-architect` · OMX / 先做架构分析再改代码
- `builtin-skill-omx-executor` · OMX / 基于需求物料直接落地实现

Team / runtime：

- `builtin-skill-omx-team-executor` · OMX / 多模块并行推进代码任务
- `builtin-skill-omx-team-explore` · OMX / 用团队方式做仓库摸底
- `builtin-skill-omx-team-status` · OMX / 查看团队任务状态
- `builtin-skill-omx-team-resume` · OMX / 从中断点继续推进
- `builtin-skill-omx-team-shutdown` · OMX / 判断是否可以安全收尾
- `builtin-skill-omx-explore` · OMX / 快速只读探索仓库
- `builtin-skill-omx-sparkshell` · OMX / 用简洁证据总结命令输出
- `builtin-skill-omx-hud` · OMX / 高密度汇报运行态
- `builtin-skill-omx-autopilot` · OMX / 从任务描述自动推进到验证
- `builtin-skill-omx-ultrawork` · OMX / 并行处理独立子任务
- `builtin-skill-omx-ralph` · OMX / 持续推进直到交付

命令模板：

- `builtin-skill-omx-command-first-session` · OMX / 命令模板 / 首选执行闭环
- `builtin-skill-omx-command-explore-plan` · OMX / 命令模板 / 先探索再计划
- `builtin-skill-omx-command-team-runtime` · OMX / 命令模板 / Team 运行时控制
- `builtin-skill-omx-command-sparkshell` · OMX / 命令模板 / 用 sparkshell 压缩验证输出
- `builtin-skill-omx-command-beacon-closed-loop` · OMX / 命令模板 / 基于 Beacon 物料执行并回写

### 5.4 Rolo Dev（23）

工单与背景：

- `builtin-skill-rolo-ticket` · Rolo Dev / 拉取云效工单并整理背景
- `builtin-skill-rolo-ticket-images` · Rolo Dev / 拉工单并保留图片证据
- `builtin-skill-rolo-triage` · Rolo Dev / 工单与数据证据联合排查

环境与验证：

- `builtin-skill-rolo-env-status` · Rolo Dev / 检查本地联调环境状态
- `builtin-skill-rolo-env-diagnose` · Rolo Dev / 本地环境故障诊断
- `builtin-skill-rolo-env-restart` · Rolo Dev / 重启本地环境后再闭环验证
- `builtin-skill-rolo-env-smoke` · Rolo Dev / 本地关键链路冒烟
- `builtin-skill-rolo-env-sql-verify` · Rolo Dev / 日志与 XLSX 证据交叉检查
- `builtin-skill-rolo-env-e2e` · Rolo Dev / 本地全链路闭环
- `builtin-skill-rolo-uat-smoke` · Rolo Dev / 先补齐 UAT 验证口径

接口与可观测：

- `builtin-skill-rolo-gateway-spec` · Rolo Dev / 梳理 UAT 网关路径口径
- `builtin-skill-rolo-swagger-spec` · Rolo Dev / 梳理接口文档分层路径
- `builtin-skill-rolo-swagger-check` · Rolo Dev / 检查接口文档与配置口径是否一致
- `builtin-skill-rolo-apifox` · Rolo Dev / 补齐接口文档同步前的上下文
- `builtin-skill-rolo-log-spec` · Rolo Dev / 对齐后端链路日志规范
- `builtin-skill-rolo-xlsx` · Rolo Dev / 检查 XLSX 证据
- `builtin-skill-rolo-order-debuglab` · Rolo Dev / 环境与数据证据分层排障
- `builtin-skill-rolo-bugfix-closed-loop` · Rolo Dev / 拉工单修 Bug 到提测闭环
- `builtin-skill-rolo-pipeline` · Rolo Dev / Git 到 UAT 发布链路检查

命令模板：

- `builtin-skill-rolo-command-ticket-triage` · Rolo Dev / 命令模板 / 云效工单加证据排查
- `builtin-skill-rolo-command-bugfix-loop` · Rolo Dev / 命令模板 / 修 Bug 到提测闭环
- `builtin-skill-rolo-command-apifox` · Rolo Dev / 命令模板 / 按工单与证据补接口背景
- `builtin-skill-rolo-command-debuglab` · Rolo Dev / 命令模板 / 本地环境加数据证据排障

## 6. Product Notes

- 当前默认提示词分为两类：通用 built-in prompts 与 imported skill prompts。
- `Beacon / OMC / OMX / Rolo Dev` 提示词强调“可直接复制执行”的工作流口径。
- 与产品需求直接相关的两个运行时事实：
  - 用户自定义分类与已保存提示词是可管理对象
  - built-in prompt 是只读 seed，可另存为“我的提示词”，但不应直接在库中被编辑

## 7. Maintenance Rule

- 文案先在 Beacon 物料和执行文档中确认，再同步到 Rust seed 常量。
- 当默认提示词正文或标题发生稳定变化时，应同时更新：
  - `docs/beacon/v0.1.0/execution/default-prompt-inventory.md`
  - `docs/beacon/v0.1.0/execution/skill-prompt-workflows.md`
  - `src-tauri/src/service.rs` 或 `src-tauri/src/imported_skill_prompts.rs`
