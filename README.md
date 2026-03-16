# mac-ai-agent-clipboard

Local-first macOS prompt clipboard for AI agent workflows.

## V0.1.0 scope

- Global shortcut to open the picker
- Global shortcut to save current clipboard into the prompt library
- Single-category, multi-tag prompt library with favorites
- Built-in common prompts that are read-only, hideable, and saveable as user copies
- Search, recent ordering, and one-click copy back to clipboard
- Menu bar quick access with recent and favorite prompt shortcuts
- SQLite persistence with whole-library body dedupe

## Stack

- Rust core
- Tauri v2 desktop shell
- `rusqlite` bundled SQLite
- `arboard` clipboard access
- `global-hotkey` global shortcuts

## Run

Prerequisites:

- Rust toolchain
- Node.js / pnpm

Commands:

```bash
pnpm install
pnpm tauri dev
```

## Key product boundaries

- No cloud sync
- No team collaboration
- No LLM invocation
- No MCP exposure
- No auto-paste into the frontmost app

## Docs

- PRD: `docs/beacon/v0.1.0/prd/mac-ai-agent-clipboard.md`
- User story: `docs/beacon/v0.1.0/user-story/mac-ai-agent-clipboard.md`
- Test cases: `docs/beacon/v0.1.0/qa/test-cases/mac-ai-agent-clipboard.md`

## Skill Prompt Catalog

- Canonical command-template source: `user-prompts/*/command-templates.md`
- Generated versioned catalog: `user-prompts/catalog/versions/`
- Clipboard import snapshot: `src-tauri/gen/prompt-catalog.latest.json`

Generate or evolve the catalog with:

```bash
python3 ../scripts/generate_skill_prompt_catalog.py --version v1 --publish-latest
python3 ../scripts/generate_skill_prompt_catalog.py --version v2 --from-version v1 --publish-latest
```
