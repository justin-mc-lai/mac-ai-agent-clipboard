# mac-ai-agent-clipboard

本仓库当前以 `docs/beacon/v0.2.1/` 为唯一产品真相源，目标是交付一个**中文优先、local-first、面向 macOS 的 AI 工作流提示词剪贴板**。

## v0.2.1 交付目标

v0.2.1 不是单纯继续堆功能，而是把产品结构、页面关系和工作流组织方式先稳定下来，并据此落到可交付实现。

### 必须保留的主工作台 3 个入口

- **最近使用**：回放最近复制 / 最近使用记录
- **分类提示词**：存放完整 prompt 资产，并且必须支持直接复制
- **提示词工作流**：从已有分类提示词组织出的闭环 workflow

### 必须补齐的主页面

- **工作流详情页**
- **工作流编辑页**
- **设置与分类页**

### 必须支持的关键行为

- 从分类提示词勾选多条内容，快速生成 workflow 初稿
- 从单条分类提示词加入当前 workflow
- 支持主线 / 支线 / 下一步关系表达
- 支持保存草稿与保存正式 workflow
- 工作流详情中支持 **fill-before-copy**、最终预览与复制
- 官方模板包保持 generic；`Beacon / OMX / OMC / rolo-dev` 只作为个人示例包

## 产品边界

- local-first only
- 不执行 shell
- 不内置 LLM 调用
- 不做云同步 / 团队后端
- 不把 prompt 正文语言强制为中文
- 不自动粘贴到前台应用

## 技术栈

- Rust core + `rusqlite`
- Tauri v2 desktop shell
- TypeScript + Vite frontend
- `arboard` clipboard access
- `global-hotkey` shortcuts

## Source of Truth

优先阅读以下 v0.2.1 文档：

- 总览：`docs/beacon/v0.2.1/SUMMARY.md`
- PRD：`docs/beacon/v0.2.1/prd/vibecode-ai-clipboard-v0.2.1.md`
- User Story：`docs/beacon/v0.2.1/user-story/vibecode-ai-clipboard-v0.2.1.md`
- 页面路由：`docs/beacon/v0.2.1/execution/page-routing-matrix.md`
- 页面验收：`docs/beacon/v0.2.1/execution/page-acceptance-checklist.md`
- 页面状态：`docs/beacon/v0.2.1/execution/page-state-spec.md`
- 组件说明：`docs/beacon/v0.2.1/execution/ui-component-specs.md`
- 中文文案规范：`docs/beacon/v0.2.1/execution/ui-copywriting-guidelines.md`
- 工作流编辑规则：`docs/beacon/v0.2.1/execution/workflow-editor-interaction-rules.md`
- 快速创建 / 导入 Skill：`docs/beacon/v0.2.1/execution/workflow-quick-create-skill.md`
- 工程交接说明：`docs/beacon/v0.2.1/execution/implementation-handoff.md`

## 当前仓库基线

- 现有 Rust/Tauri 数据层、preview/copy 流程、catalog 结构可以作为 v0.2.1 的实现基线继续复用
- `src-tauri/gen/workflow-catalog.v0.2.0.json` 已经区分 generic 官方包与个人示例包，这一边界应保留
- 仓库里仍保留部分 v0.2.0 命名与验证入口；交付 v0.2.1 时应同步升级 UI、路由、测试与文档

## Run

Prerequisites:

- Rust toolchain
- Node.js / pnpm

```bash
pnpm install
pnpm tauri dev
```

## Verification

当前仓库保留 `pnpm verify:v020` 作为整体验证入口；在推进 v0.2.1 交付时，应同步把断言和覆盖范围升级到 v0.2.1 要求。

```bash
pnpm verify:v020
```

也可分步运行：

```bash
node --test tests/v020-contract.test.mjs
cargo test --manifest-path src-tauri/Cargo.toml
pnpm build
```

## Workflow Catalog

- Machine-readable workflow catalog: `src-tauri/gen/workflow-catalog.v0.2.0.json`
- Legacy command-template import snapshot: `src-tauri/gen/prompt-catalog.latest.json`
