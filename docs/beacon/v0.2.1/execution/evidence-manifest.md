# Evidence Manifest：AI 工作流提示词剪贴板（v0.2.1）

## 功能实现证据

- 中文优先主工作台与 3 个主 Tab：`index.html`, `src/main.ts`, `src/styles.css`
- workflow 后端模型与引用渲染：`src-tauri/src/models.rs`, `src-tauri/src/workflow.rs`, `src-tauri/src/service.rs`, `src-tauri/src/lib.rs`
- v0.2.1 合同测试：`tests/v021-contract.test.mjs`, `tests/v021-ui-contract.test.mjs`
- v0.2.1 验证脚本：`scripts/verify-v021.sh`
- v0.2.1 设计与需求物料：`docs/beacon/v0.2.1/`

## 迁移与兼容性证据

- `workflow::initialize()` 已改为：先建表 -> 再 `ensure_workflow_schema()` -> 最后建索引
- 新增旧库升级回归测试：
  - `initialize_should_migrate_legacy_workflow_schema_before_creating_indexes`
  - `stale_built_in_prompt_referenced_by_user_copy_should_be_preserved`
- 旧应用数据库存在时，release 二进制启动不再崩溃

## 验证证据

| 检查项 | 命令 | 结果 |
|---|---|---|
| Node 测试 | `pnpm test` | PASS |
| v0.2.1 验证链 | `bash scripts/verify-v021.sh` | PASS |
| Rust 单测 | `cargo test --manifest-path src-tauri/Cargo.toml` | PASS |
| 前端构建 | `pnpm build` | PASS |
| Tauri 打包 | `pnpm tauri build` | PASS |
| 旧库启动兼容 | 直接运行 release binary 验证 | PASS |

## 产物证据

- App bundle：`src-tauri/target/release/bundle/macos/AI Agent Clipboard.app`
- DMG：`src-tauri/target/release/bundle/dmg/AI Agent Clipboard_0.2.1_aarch64.dmg`
- Release binary：`src-tauri/target/release/mac-ai-agent-clipboard`

## Git 交付证据

- 版本统一：
  - `package.json` → `0.2.1`
  - `src-tauri/Cargo.toml` → `0.2.1`
  - `src-tauri/tauri.conf.json` → `0.2.1`
- 变更将提交并推送到 GitHub

