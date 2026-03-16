# mac-ai-agent-clipboard

Local-first macOS AI vibecode workflow clipboard.

## v0.2.0 scope

- Workflow bundles instead of only single prompts
- Multi-step bundle detail with branch-aware step metadata
- Placeholder schema with `text`, `textarea`, `path`, `enum`, and `boolean`
- Fill-before-copy flow with Rust-rendered preview parity
- Official generic packs plus personal example packs
- Built-in pack duplication into editable user variants
- Local profiles for repo / docs / branch defaults
- Recent rendered history for replaying previous copy runs
- SQLite persistence and Tauri copy bridge

## Product boundaries

- Local-first only
- No shell execution
- No built-in LLM invocation
- No cloud sync or team backend
- No MCP exposure
- No auto-paste into the frontmost app

## Stack

- Rust core + `rusqlite`
- Tauri v2 desktop shell
- TypeScript + Vite frontend
- `arboard` clipboard access
- `global-hotkey` shortcuts

## Run

Prerequisites:

- Rust toolchain
- Node.js / pnpm

```bash
pnpm install
pnpm tauri dev
```

## Verification

```bash
pnpm verify:v020
```

This runs the v0.2.0 contract check, Rust tests, frontend build, and Tauri release build.

## Core docs

- Summary: `docs/beacon/v0.2.0/SUMMARY.md`
- PRD: `docs/beacon/v0.2.0/prd/vibecode-ai-clipboard.md`
- User story: `docs/beacon/v0.2.0/user-story/vibecode-ai-clipboard.md`
- Test cases: `docs/beacon/v0.2.0/qa/test-cases/vibecode-ai-clipboard.md`
- Acceptance sign-off: `docs/beacon/v0.2.0/execution/acceptance-signoff.md`
- Evidence manifest: `docs/beacon/v0.2.0/execution/evidence-manifest.md`
- Release notes: `docs/beacon/v0.2.0/release/v0.2.0.md`

## Workflow catalog

- Machine-readable workflow catalog: `src-tauri/gen/workflow-catalog.v0.2.0.json`
- Legacy command-template import snapshot: `src-tauri/gen/prompt-catalog.latest.json`
