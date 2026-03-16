# Repo Audit：v0.2.0 实现基线与收敛（2026-03-16）

## 审计范围

- 唯一事实源：`docs/beacon/v0.2.0`
- 当前代码基线：`/Users/apple/Developer/Personal/my_skill/mac-ai-agent-clipboard`
- 审计目标：记录 v0.2.0 实现前的缺口，以及本次落地后的收敛结果。

## 初始缺口（实现前）

- 产品仍主要停留在 v0.1.0 prompt clipboard 视图
- Rust / SQLite 后端缺少 `template_bundles` / `template_steps` / `template_variables` / `template_profiles` / `rendered_history`
- `lib.rs` 未暴露 v0.2.0 workflow commands
- 无顶层 `bundles` 工作流 catalog JSON
- README / release metadata 仍是 v0.1.0 语义

## 当前收敛结果

### 已完成

- 版本 metadata 对齐到 `0.2.0`
  - `package.json`
  - `src-tauri/Cargo.toml`
  - `src-tauri/tauri.conf.json`
- Workflow backend 已落地：`src-tauri/src/workflow.rs`
- Workflow models 已落地：`src-tauri/src/models.rs`
- Tauri command surface 已补齐：`src-tauri/src/lib.rs`
- Workflow catalog JSON 已落地：`src-tauri/gen/workflow-catalog.v0.2.0.json`
- UI 已切换为 workflow-first IA：`index.html`, `src/main.ts`, `src/styles.css`
- Verification script 已补齐：`scripts/verify-v020.sh`
- Contract / build / package 验证已通过

### 验证结果

- `node --test tests/v020-contract.test.mjs` → PASS
- `cargo test --manifest-path src-tauri/Cargo.toml` → PASS (`18 passed; 0 failed`)
- `pnpm build` → PASS
- `pnpm tauri build` → PASS
- `pnpm verify:v020` → PASS

### 产物

- `src-tauri/target/release/bundle/macos/AI Agent Clipboard.app`
- `src-tauri/target/release/bundle/dmg/AI Agent Clipboard_0.2.0_aarch64.dmg`

## 结论

截至 2026-03-16，本仓库已经从 v0.1.0 prompt clipboard 收敛为 v0.2.0 workflow clipboard，并通过本地 contract / test / build / packaging 验证。

仍待 release lane 收尾的事项：

- Git commit / push evidence
- 可选 UI screenshots
