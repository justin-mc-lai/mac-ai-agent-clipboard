# Evidence Manifest：AI Vibecode Workflow Clipboard（v0.2.0）

## Workflow implementation evidence

- Workflow backend module: `src-tauri/src/workflow.rs`
- Workflow models: `src-tauri/src/models.rs`
- Workflow command surface: `src-tauri/src/lib.rs`
- Workflow catalog JSON: `src-tauri/gen/workflow-catalog.v0.2.0.json`
- Workflow-first UI shell: `index.html`, `src/main.ts`, `src/styles.css`
- Historical baseline audit: `execution/repo-audit-2026-03-16.md`

## Verification evidence

| Check | Command | Result |
|---|---|---|
| v0.2.0 contract | `node --test tests/v020-contract.test.mjs` | PASS |
| Rust unit tests | `cargo test --manifest-path src-tauri/Cargo.toml` | PASS (`18 passed; 0 failed`) |
| Frontend build | `pnpm build` | PASS |
| Full verification lane | `pnpm verify:v020` | PASS |
| Tauri release build | `pnpm tauri build` | PASS |

## Release artifact evidence

- app bundle: `src-tauri/target/release/bundle/macos/AI Agent Clipboard.app`
- dmg bundle: `src-tauri/target/release/bundle/dmg/AI Agent Clipboard_0.2.0_aarch64.dmg`
- release binary: `src-tauri/target/release/mac-ai-agent-clipboard`

## Documentation evidence

- README updated to v0.2.0 workflow clipboard positioning
- Acceptance sign-off updated: `execution/acceptance-signoff.md`
- Release notes updated: `release/v0.2.0.md`
- Verification script added: `scripts/verify-v020.sh`

## Git record

- Git commits: implementation + evidence follow-up recorded locally
- Push: completed to `origin/main`

## Pending evidence

- Optional UI screenshots for bundle list / preview / variant edit flow
