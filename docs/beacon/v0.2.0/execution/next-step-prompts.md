# Next Step Prompts：AI Vibecode Workflow Clipboard（v0.2.0）

## Prompt A：先做基线探索

```text
omx explore --prompt "map the current mac-ai-agent-clipboard codebase, existing v0.1 prompt model, Rust/Tauri service boundaries, and the files that should change for v0.2 workflow bundles"
```

## Prompt B：先做实施计划审阅

```text
/prompts:architect "Review the v0.2.0 implementation boundary, especially generic official packs vs personal example packs, and identify the minimum-change path from v0.1 to v0.2.0"
```

## Prompt C：直接进入 Team 4 执行

```text
$team 4:executor "Implement v0.2.0 generic workflow clipboard from docs/beacon/v0.2.0, verify, package, and backfill release docs"
```

## Prompt D：进入 Ralph 验证收口

```text
$ralph "Continue v0.2.0 workflow clipboard work until build, package, acceptance docs, and GitHub push are complete"
```

