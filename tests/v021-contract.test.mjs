import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
import test from "node:test";

const repoRoot = path.resolve(import.meta.dirname, "..");
const docsRoot = path.join(repoRoot, "docs", "beacon", "v0.2.1");

const requiredDocFiles = [
  "SUMMARY.md",
  "prd/vibecode-ai-clipboard-v0.2.1.md",
  "user-story/vibecode-ai-clipboard-v0.2.1.md",
  "execution/page-routing-matrix.md",
  "execution/page-acceptance-checklist.md",
  "execution/page-state-spec.md",
  "execution/workflow-editor-interaction-rules.md",
  "execution/workflow-quick-create-skill.md",
  "execution/ui-copywriting-guidelines.md",
  "design/wireframe-vibecode-ai-clipboard-v0.2.1.md",
  "design/wireframe-category-prompts-v0.2.1.md",
  "design/wireframe-workflow-editor-v0.2.1.md",
  "design/wireframe-workflow-detail-v0.2.1.md",
  "design/wireframe-settings-and-categories-v0.2.1.md",
];

const requiredWorkspaceTabs = ["最近使用", "分类提示词", "提示词工作流"];
const requiredPrimaryPages = ["主工作台", "工作流详情页", "工作流编辑页", "设置与分类页"];
const requiredOverlays = ["Fill Panel", "Save as Variant", "Help Panel"];
const requiredEditorActions = [
  "加入工作流",
  "创建工作流",
  "上移",
  "下移",
  "设为支线",
  "保存草稿",
  "保存 workflow",
];
const requiredQuickCreatePhrases = [
  "导入 Skill 提示词",
  "自动创建或复用一个分类",
  "从分类提示词勾选多条，生成 workflow 初稿",
  "workflow step 支持引用分类提示词",
];
const requiredOfficialPacks = [
  "Feature Delivery",
  "Bugfix Closed Loop",
  "Review Audit",
  "Release Closure",
  "Research Planning",
];
const requiredPersonalExamplePacks = [
  "Beacon Example Pack",
  "OMX Example Pack",
  "OMC Example Pack",
  "rolo-dev Example Pack",
];
const requiredImportedCategories = ["Beacon", "OMC", "OMX", "Rolo Dev"];

function readRepoFile(relativePath) {
  return readFileSync(path.join(repoRoot, relativePath), "utf8");
}

test("v0.2.1 source-of-truth documents are present and define the Chinese-first workspace structure", () => {
  for (const relativePath of requiredDocFiles) {
    const fullPath = path.join(docsRoot, relativePath);
    assert.ok(existsSync(fullPath), `Missing v0.2.1 source-of-truth doc: ${relativePath}`);
  }

  const summary = readRepoFile("docs/beacon/v0.2.1/SUMMARY.md");
  const prd = readRepoFile("docs/beacon/v0.2.1/prd/vibecode-ai-clipboard-v0.2.1.md");
  const acceptanceChecklist = readRepoFile("docs/beacon/v0.2.1/execution/page-acceptance-checklist.md");

  [summary, prd, acceptanceChecklist].forEach((document) => {
    requiredWorkspaceTabs.forEach((tabLabel) => {
      assert.match(document, new RegExp(tabLabel), `Expected v0.2.1 docs to mention workspace tab: ${tabLabel}`);
    });
  });

  assert.match(summary, /中文优先/);
  assert.match(prd, /项目第一主要语言/);
  assert.match(acceptanceChecklist, /UI 和说明文案中文优先/);
});

test("v0.2.1 routing and editor docs cover required pages, overlays, and workflow authoring actions", () => {
  const routingMatrix = readRepoFile("docs/beacon/v0.2.1/execution/page-routing-matrix.md");
  const stateSpec = readRepoFile("docs/beacon/v0.2.1/execution/page-state-spec.md");
  const editorRules = readRepoFile("docs/beacon/v0.2.1/execution/workflow-editor-interaction-rules.md");
  const quickCreate = readRepoFile("docs/beacon/v0.2.1/execution/workflow-quick-create-skill.md");

  requiredPrimaryPages.forEach((pageLabel) => {
    assert.match(routingMatrix, new RegExp(pageLabel), `Routing matrix must include page: ${pageLabel}`);
  });
  requiredOverlays.forEach((overlayLabel) => {
    assert.match(routingMatrix, new RegExp(overlayLabel), `Routing matrix must include overlay: ${overlayLabel}`);
  });

  ["selected-step", "branch-highlighted", "invalid", "valid", "copied"].forEach((stateToken) => {
    assert.match(stateSpec, new RegExp(stateToken), `Page state spec should cover state token: ${stateToken}`);
  });

  requiredEditorActions.forEach((actionLabel) => {
    assert.match(editorRules, new RegExp(actionLabel), `Workflow editor rules must cover action: ${actionLabel}`);
  });

  requiredQuickCreatePhrases.forEach((phrase) => {
    assert.match(quickCreate, new RegExp(phrase), `Quick-create/import doc must cover phrase: ${phrase}`);
  });
});

test("workflow seed data keeps official packs generic and personal examples isolated for v0.2.1", () => {
  const catalog = JSON.parse(readRepoFile("src-tauri/gen/workflow-catalog.v0.2.0.json"));
  const bundles = catalog.bundles ?? [];
  const titles = bundles.map((bundle) => bundle.title);

  requiredOfficialPacks.forEach((title) => {
    assert.ok(titles.includes(title), `Missing generic official workflow pack: ${title}`);
  });
  requiredPersonalExamplePacks.forEach((title) => {
    assert.ok(titles.includes(title), `Missing personal example workflow pack: ${title}`);
  });

  const officialBundles = bundles.filter((bundle) => bundle.bundle_kind === "official");
  const personalExampleBundles = bundles.filter((bundle) => bundle.bundle_kind === "personal_example");
  assert.ok(officialBundles.length >= requiredOfficialPacks.length, "Expected generic official packs to remain available.");
  assert.equal(personalExampleBundles.length, requiredPersonalExamplePacks.length, "Expected exactly the documented personal example packs.");
  personalExampleBundles.forEach((bundle) => {
    const identity = `${bundle.title} ${bundle.description} ${(bundle.tags ?? []).join(" ")}`.toLowerCase();
    assert.match(identity, /example|beacon|omx|omc|rolo-dev/, `Personal example pack should stay visibly non-generic: ${bundle.title}`);
  });
});

test("imported prompt catalog remains limited to personal example skill assets and command templates", () => {
  const catalog = JSON.parse(readRepoFile("src-tauri/gen/prompt-catalog.latest.json"));
  const categories = catalog.categories ?? [];
  const prompts = catalog.prompts ?? [];

  assert.deepEqual(
    categories.map((category) => category.name).sort(),
    [...requiredImportedCategories].sort(),
    "Imported prompt catalog should stay scoped to personal example categories.",
  );
  assert.ok(prompts.length > 0, "Imported prompt catalog should expose command-template prompts.");
  prompts.forEach((prompt) => {
    assert.ok(
      Array.isArray(prompt.tags) && prompt.tags.includes("command-template"),
      `Imported prompt should stay tagged as command-template: ${prompt.title}`,
    );
    assert.ok(
      categories.some((category) => category.id === prompt.category_id),
      `Imported prompt should map to a declared personal example category: ${prompt.title}`,
    );
  });
});
