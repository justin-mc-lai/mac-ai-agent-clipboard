# Beacon / OMC / OMX / Rolo Dev Prompt Workflows

## 1. Purpose

本文档定义 `mac-ai-agent-clipboard` 中内置 skill prompt 的推荐用法，目标是：

- 保证提示词尽量贴近最新本地源码能力
- 优先沉淀“可直接粘贴执行”的命令模板
- 让 `Beacon -> OMC/OMX -> 验证/发布` 形成稳定闭环
- 让 `Rolo Dev` 覆盖云效工单、修 Bug、UAT 排障、Apifox 同步等高频场景
- 为内置 seed prompt 的初始化、升级和运行时快照提供稳定治理边界

## 1.1 Seed 治理入口

`mac-ai-agent-clipboard` 的内置 prompt 不是运行时从 markdown 动态读取，而是由 Rust 常量导入数据库。

- 运行时快照：`src-tauri/src/imported_skill_prompts.rs`
- 初始化入口：`src-tauri/src/service.rs::seed_defaults()`
- 治理规范：`docs/beacon/v0.1.0/execution/clipboard-seed-prompt-governance.md`

文案确认顺序应为：

`workflow / user-prompts / execution 文档 -> Rust seed 常量`

## 2. Source Baseline

### Beacon

- 本地 skill 来源：`/Users/apple/.codex/skills/beacon/SKILL.md`
- 本地源码：`/Users/apple/Developer/Personal/my_skill/beacon`
- 当前口径：`v1.1.1`
- 核心能力：
  - `beacon workflow start`
  - `beacon think start`
  - `beacon user-story create`
  - `beacon prd create`
  - `beacon test-case create`
  - `beacon auto-test`
  - `beacon gate`
  - `beacon release`
  - `beacon report`
  - `beacon status`
  - `beacon doctor setup-context`
  - `beacon doctor verify-context`

### OMX

- 本地源码：`/Users/apple/Developer/Personal/my_skill/agent-skills/oh-my-codex`
- 当前源码特性口径：`v0.9.1` Spark Initiative 线
- 核心能力：
  - `$plan`
  - `$team`
  - `/prompts:architect`
  - `/prompts:executor`
  - `omx team status|resume|shutdown`
  - `omx explore`
  - `omx sparkshell`
  - `$ralph`
  - `$autopilot`

### OMC

- 本地源码：`/Users/apple/Developer/Personal/my_skill/agent-skills/oh-my-claudecode`
- 当前源码特性口径：`v4.4.0+`
- 核心能力：
  - `/deep-interview`
  - `ralplan`
  - `/team`
  - `omc team N:codex|gemini|claude`
  - `/ccg`
  - `omc ask`
  - `omc wait`
  - `omc hud`
  - `autopilot`
  - `ralph`

### Rolo Dev

- 本地 skill 来源：`/Users/apple/.agents/skills/rolo-dev/SKILL.md`
- 核心能力：
  - `rolo_dev.sh ticket`
  - `rolo_dev.sh triage`
  - `rolo_dev.sh env status|diagnose|restart|smoke|sql-verify|e2e`
  - `rolo_dev.sh uat-smoke`
  - `rolo_dev.sh gateway-spec`
  - `rolo_dev.sh swagger-spec`
  - `rolo_dev.sh swagger-check`
  - `rolo_dev.sh apifox`
  - `rolo_dev.sh xlsx`
  - `rolo_dev.sh order-debuglab`
  - `rolo_dev.sh pipeline`

## 3. Prompt Design Rules

当前项目中的内置 prompt 分为两层：

- 分析型 prompt：帮助用户在 AI 中发起需求收敛、方案分析、风险审查
- 命令模板 prompt：优先推荐，适合直接复制到 Codex / Claude / shell 中触发 skill 或 CLI

推荐规则：

1. 主入口优先使用命令模板 prompt。
2. 如果任务还没有清晰目标，先使用分析型 prompt。
3. 如果任务已经有 `docs/beacon` 物料，后续执行必须显式引用这些物料。
4. 对 OMC/OMX，优先使用 README 或 skill 中出现的稳定命令口径，不发明新 trigger。
5. 对 Rolo Dev，优先使用 `rolo_dev.sh` 子命令链，而不是抽象自然语言说明。

## 4. Recommended Workflows

### Workflow A: Beacon -> OMX

适用场景：

- Beacon 主链和 execution 层物料已经齐备
- 需要直接进入 OMX team runtime 落地实现，并把结果回写 Beacon 交付层

推荐顺序：

```text
beacon workflow status
beacon status
omx team ralph
beacon workflow gate
beacon report latest generate
beacon report latest acceptance-audit
```

推荐模板：

```text
beacon workflow status --project "." --version auto
beacon status --board --project-root .
omx team ralph 3:executor "Use docs/beacon as the only source of truth for <feature>. Read the related user-story, prd, qa/test-cases, execution/boundaries.md, delivery-manifest.json, and change-impact.json first. Do not regenerate requirement materials. If the main chain is incomplete or blocked, stop and report the gaps. Otherwise implement <feature> inside the allowed implementation scope, verify it, then write back delivery-manifest.json, change-impact.json, and terminal.json with affected projects, git refs, changed layers, completed tasks, evidence, and final status."
beacon workflow gate --project "." --version auto
beacon report latest generate --project-root . --version auto --write-summary
beacon report latest acceptance-audit --project-root . --version auto --feature "<feature>" --write
```

### Workflow B: Beacon -> OMC

适用场景：

- 需求先沉淀，再交给 Claude 编排执行
- 需要 Socratic 澄清、Claude Team、CCG 联合评审

推荐顺序：

```text
beacon workflow start
beacon status
/deep-interview
ralplan
/team
/ccg
```

推荐模板：

```text
beacon workflow start "<feature>" --project "." --version auto
beacon status --project "." --version auto --verbose
/deep-interview "请基于当前 docs/beacon 物料澄清 <feature> 的剩余边界和风险"
ralplan this feature: <feature>
/team 3:executor "implement <feature> with shared verification using current docs/beacon as the only source of truth"
/ccg Review <feature> implementation with architecture via Codex and UX via Gemini
```

### Workflow C: OMX Native Brownfield

适用场景：

- 已知任务，但仓库复杂
- 需要先探索代码，再进入计划与执行

推荐模板：

```text
omx explore --prompt "find the files, symbols, and call paths related to <task>"
$plan "based on the current codebase and docs/beacon materials, plan <task> with clear verification"
/prompts:architect "review the architectural boundary and minimum-change path for <task>"
$team 3:executor "implement <task> safely with shared verification"
```

### Workflow D: OMC Advisor / CCG

适用场景：

- 先拿多模型建议，再决定执行方向

推荐模板：

```text
omc ask claude "review <task> and summarize the main risks"
omc ask codex --prompt "identify architecture and implementation risks for <task>"
omc ask gemini --prompt "propose UX/content improvements for <task>"
/ccg Review <task> and synthesize Codex + Gemini recommendations
```

### Workflow E: Rolo Dev Bugfix Closed Loop

适用场景：

- 云效工单 -> 本地修复 -> UAT 验证 -> 提测

推荐顺序：

```text
rolo_dev.sh ticket
rolo_dev.sh triage
rolo_dev.sh env diagnose
rolo_dev.sh env restart
rolo_dev.sh env smoke
rolo_dev.sh env sql-verify
rolo_dev.sh uat-smoke
```

推荐模板：

```text
rolo_dev.sh ticket --ticket <TICKET>
rolo_dev.sh triage --ticket <TICKET> --xlsx .docs/dev/debug --keyword <KEYWORD>
rolo_dev.sh env status
rolo_dev.sh env diagnose
rolo_dev.sh env restart
rolo_dev.sh env smoke
rolo_dev.sh env sql-verify
rolo_dev.sh uat-smoke --jwt <JWT>
```

### Workflow F: Rolo Dev API / Apifox

适用场景：

- service.yaml、Swagger/OpenAPI、Apifox 必须一起校准

推荐模板：

```text
rolo_dev.sh gateway-spec
rolo_dev.sh swagger-spec
rolo_dev.sh swagger-check --service-dir <service-dir>
rolo_dev.sh apifox --service <service-name>
```

## 5. Clipboard Recording Strategy

`mac-ai-agent-clipboard` 中应优先保留以下类型：

- `command-template`
- `workflow`
- `beacon->omx`
- `beacon->omc`
- `rolo bugfix closed-loop`
- `apifox sync`

不推荐作为主入口的类型：

- 仅描述能力、不包含触发口径的说明性文本
- 过度依赖上下文猜测、没有占位符的自然语言长段落
- 已被上游删除或合并的旧 trigger

## 6. Current Implementation Mapping

当前内置种子中，以下类别已补充命令模板项：

- `Beacon / 命令模板 / 完整工作流启动`
- `Beacon / 命令模板 / 分阶段产出物料`
- `Beacon / 命令模板 / 验证与发布收口`
- `Beacon / 命令模板 / 交给 OMX 执行`
- `Beacon / 命令模板 / 交给 OMC 执行`
- `OMC / 命令模板 / 从澄清到实现闭环`
- `OMC / 命令模板 / 用 Codex 工作者做代码审查或实现`
- `OMC / 命令模板 / 用 Gemini 工作者做 UI 或文档`
- `OMC / 命令模板 / Ask 与 CCG 顾问流`
- `OMC / 命令模板 / 运行态检查与等待恢复`
- `OMX / 命令模板 / 首选执行闭环`
- `OMX / 命令模板 / 先探索再计划`
- `OMX / 命令模板 / Team 运行时控制`
- `OMX / 命令模板 / 用 sparkshell 压缩验证输出`
- `OMX / 命令模板 / 基于 Beacon 物料执行`
- `Rolo Dev / 命令模板 / 云效工单加证据排查`
- `Rolo Dev / 命令模板 / 修 Bug 到提测闭环`
- `Rolo Dev / 命令模板 / Swagger 检查加 Apifox 同步`
- `Rolo Dev / 命令模板 / order-svr UAT 排障`

## 7. Risks

- Beacon 某些子命令还有多种兼容入口，本文统一推荐最新 `beacon <subcommand>` 口径。
- OMC/OMX 的 keyword 和 slash command 可能继续演进，因此内置 prompt 需要按本地源码定期刷新。
- Rolo Dev 的 shell 命令依赖本地环境、JWT、工单号和服务目录，占位符必须由使用者在粘贴前替换。
