import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import path from "node:path";
import test from "node:test";

const repoRoot = path.resolve(import.meta.dirname, "..");

function read(relativePath) {
  return readFileSync(path.join(repoRoot, relativePath), "utf8");
}

test("v0.2.1 shell is Chinese-first and routes through the required pages", () => {
  const html = read("index.html");
  const main = read("src/main.ts");

  assert.match(html, /<html lang="zh-CN">/);
  assert.match(html, /<title>AI 工作流提示词剪贴板<\/title>/);

  for (const label of ["最近使用", "分类提示词", "提示词工作流", "工作流编辑页", "设置与分类"]) {
    assert.ok(main.includes(label), `expected src/main.ts to include UI label: ${label}`);
  }

  for (const route of ["workflow-detail", "workflow-editor", "settings", "workspace"]) {
    assert.ok(main.includes(`\"${route}\"`), `expected page route ${route}`);
  }
});

test("v0.2.1 MVP keeps workflow creation and import hooks wired", () => {
  const main = read("src/main.ts");

  for (const marker of [
    "mac-ai-agent-clipboard:v0.2.1:custom-workflows",
    "导入 Skill 提示词",
    "加入已有 workflow",
    "保存草稿",
    "保存工作流",
    "startEditorFromPromptIds",
    "submitImportSkill",
    "appendSelectedPromptsToWorkflow",
  ]) {
    assert.ok(main.includes(marker), `expected marker in main.ts: ${marker}`);
  }
});

test("frontend composes prompt library and workflow snapshots together", () => {
  const main = read("src/main.ts");
  assert.ok(main.includes('invoke<LibrarySnapshot>("load_library_snapshot")'));
  assert.ok(main.includes('invoke<WorkflowWorkspaceSnapshot>("load_workflow_snapshot")'));
  assert.ok(main.includes('invoke("copy_prompt_to_clipboard"'));
  assert.ok(main.includes('invoke<CopyRenderedStepOutcome>("copy_rendered_step_prompt"'));
});

test("package metadata is bumped to v0.2.1", () => {
  const pkg = JSON.parse(read("package.json"));
  assert.equal(pkg.version, "0.2.1");
  assert.equal(pkg.scripts.test, "node --test tests/*.test.mjs");

  const cargo = read("src-tauri/Cargo.toml");
  const tauri = read("src-tauri/tauri.conf.json");
  assert.match(cargo, /version = "0\.2\.1"/);
  assert.match(tauri, /"version": "0\.2\.1"/);
});
