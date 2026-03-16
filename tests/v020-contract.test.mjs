import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import path from "node:path";
import process from "node:process";
import test from "node:test";

const repoRoot = path.resolve(import.meta.dirname, "..");
const allowedVariableTypes = new Set([
  "text",
  "textarea",
  "path",
  "enum",
  "boolean",
]);
const requiredGenericPacks = [
  "Feature Delivery",
  "Bugfix Closed Loop",
  "Review Audit",
  "Release Closure",
  "Research Planning",
];
const personalPackTerms = ["beacon", "omx", "omc", "rolo-dev", "rolo dev"];

function readRepoFile(relativePath) {
  return readFileSync(path.join(repoRoot, relativePath), "utf8");
}

function walkFiles(directory, matcher, results = []) {
  if (!existsSync(directory)) return results;
  for (const entry of readdirSync(directory)) {
    const fullPath = path.join(directory, entry);
    const stats = statSync(fullPath);
    if (stats.isDirectory()) {
      walkFiles(fullPath, matcher, results);
      continue;
    }
    if (matcher(fullPath)) {
      results.push(fullPath);
    }
  }
  return results;
}

function normalizeText(value) {
  return String(value ?? "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, " ")
    .trim();
}

function matchesConcept(value, expectedLabel) {
  const haystack = normalizeText(value);
  const needle = normalizeText(expectedLabel);
  return haystack.includes(needle);
}

function pick(object, keys) {
  for (const key of keys) {
    if (object && Object.prototype.hasOwnProperty.call(object, key)) {
      return object[key];
    }
  }
  return undefined;
}

function asArray(value) {
  if (Array.isArray(value)) return value;
  if (typeof value === "string" && value.trim().startsWith("[")) {
    return JSON.parse(value);
  }
  return [];
}

function catalogFiles() {
  const candidateRoots = [
    path.join(repoRoot, "src-tauri", "gen"),
    path.join(repoRoot, "src-tauri", "src"),
    path.join(repoRoot, "src"),
  ];
  return candidateRoots.flatMap((root) =>
    walkFiles(root, (fullPath) => fullPath.endsWith(".json")),
  );
}

function resolveWorkflowCatalog() {
  const ranked = catalogFiles().sort((left, right) => {
    const leftScore = Number(
      /workflow|bundle|catalog/i.test(path.basename(left)),
    );
    const rightScore = Number(
      /workflow|bundle|catalog/i.test(path.basename(right)),
    );
    return rightScore - leftScore;
  });

  for (const fullPath of ranked) {
    try {
      const parsed = JSON.parse(readFileSync(fullPath, "utf8"));
      const bundles = pick(parsed, ["bundles", "templateBundles", "template_bundles"]);
      if (Array.isArray(bundles)) {
        return {
          fullPath,
          relativePath: path.relative(repoRoot, fullPath),
          parsed,
          bundles,
        };
      }
    } catch {
      // Ignore non-catalog JSON files.
    }
  }
  return null;
}

function bundleSteps(bundle) {
  return pick(bundle, ["steps", "templateSteps", "template_steps", "items"]) ?? [];
}

function stepVariables(step) {
  return pick(step, ["variables", "templateVariables", "template_variables", "placeholders"]) ?? [];
}

function promptBody(step) {
  return pick(step, ["promptBody", "prompt_body", "body", "commandTemplate", "command_template"]);
}

function tagsFor(entity) {
  return asArray(pick(entity, ["tags", "tagsJson", "tags_json"])).map((tag) =>
    normalizeText(tag),
  );
}

function bundleTitle(bundle) {
  return pick(bundle, ["title", "name", "label"]) ?? "";
}

function bundleDescription(bundle) {
  return pick(bundle, ["description", "summary", "subtitle"]) ?? "";
}

function bundleIdentityText(bundle) {
  return [
    bundleTitle(bundle),
    bundleDescription(bundle),
    pick(bundle, ["toolchain", "toolChain", "category", "categoryId", "category_id"]),
    ...tagsFor(bundle),
  ]
    .filter(Boolean)
    .join(" ");
}

function isPersonalExamplePack(bundle) {
  const identity = normalizeText(bundleIdentityText(bundle));
  return personalPackTerms.some((term) => identity.includes(term));
}

function hasIsolationMarker(bundle) {
  const source = normalizeText(
    pick(bundle, [
      "source",
      "sourceType",
      "source_type",
      "seedKind",
      "seed_kind",
      "packType",
      "pack_type",
      "audience",
      "scope",
      "origin",
    ]),
  );
  const tags = tagsFor(bundle);
  const officialFlag = pick(bundle, ["isOfficial", "is_official"]);

  return (
    source.includes("example") ||
    source.includes("personal") ||
    source.includes("team") ||
    source.includes("custom") ||
    source.includes("user") ||
    tags.some((tag) =>
      ["example", "personal", "team", "developer", "custom"].includes(tag),
    ) ||
    officialFlag === false
  );
}

test("workflow catalog satisfies v0.2.0 bundle contract from docs/beacon/v0.2.0", () => {
  const catalog = resolveWorkflowCatalog();
  assert.ok(
    catalog,
    "Expected a workflow catalog JSON with a top-level bundles array.",
  );

  const { relativePath, bundles } = catalog;
  assert.ok(bundles.length >= 5, `${relativePath} should expose at least 5 bundles.`);

  for (const requiredPack of requiredGenericPacks) {
    assert.ok(
      bundles.some((bundle) =>
        matchesConcept(bundleTitle(bundle), requiredPack) ||
        tagsFor(bundle).some((tag) => matchesConcept(tag, requiredPack)),
      ),
      `Missing required generic official pack: ${requiredPack}.`,
    );
  }

  assert.ok(
    bundles.some((bundle) => bundleSteps(bundle).length >= 2),
    "At least one workflow bundle should contain multiple steps.",
  );

  const allSteps = bundles.flatMap((bundle) => bundleSteps(bundle));
  assert.ok(allSteps.length > 0, "Workflow catalog should include step definitions.");
  allSteps.forEach((step, index) => {
    assert.ok(
      pick(step, ["id", "stepKey", "step_key"]),
      `Step ${index + 1} must expose an id or step_key.`,
    );
    assert.ok(
      pick(step, ["title", "name"]),
      `Step ${index + 1} must expose a title.`,
    );
    assert.ok(promptBody(step), `Step ${index + 1} must expose prompt body text.`);
  });

  const branchAwareStep = allSteps.find((step) => {
    const nextSteps = asArray(
      pick(step, ["nextSteps", "next_steps", "nextStepsJson", "next_steps_json"]),
    );
    return (
      nextSteps.length > 0 ||
      pick(step, ["parentStepId", "parent_step_id"]) ||
      pick(step, ["branchKey", "branch_key"]) ||
      pick(step, ["branchLabel", "branch_label"])
    );
  });
  assert.ok(
    branchAwareStep,
    "Workflow data model should encode branch-aware relationships for at least one step.",
  );

  const allVariables = allSteps.flatMap((step) => stepVariables(step));
  const variableTypes = new Set();
  allVariables.forEach((variable, index) => {
    const variableKey = pick(variable, ["variableKey", "variable_key", "id", "key"]);
    const variableType = normalizeText(pick(variable, ["type", "fieldType", "field_type"]));
    assert.ok(variableKey, `Variable ${index + 1} must expose a key.`);
    assert.ok(
      allowedVariableTypes.has(variableType),
      `Unsupported variable type "${variableType}" found in workflow schema.`,
    );
    variableTypes.add(variableType);
  });
  for (const variableType of allowedVariableTypes) {
    assert.ok(
      variableTypes.has(variableType),
      `Workflow catalog should demonstrate placeholder type support for "${variableType}".`,
    );
  }

  const personalExamplePacks = bundles.filter((bundle) => isPersonalExamplePack(bundle));
  personalExamplePacks.forEach((bundle) => {
    assert.ok(
      hasIsolationMarker(bundle),
      `Personal example pack "${bundleTitle(bundle)}" must be explicitly marked as example/personal/team-scoped, not indistinguishable from official generic packs.`,
    );
  });
});

test("Rust workflow backend exposes the documented v0.2.0 command surface", () => {
  const libRs = readRepoFile("src-tauri/src/lib.rs");
  const modelsRs = readRepoFile("src-tauri/src/models.rs");
  const serviceRs = readRepoFile("src-tauri/src/service.rs");

  [
    "list_bundles",
    "get_bundle_detail",
    "list_steps_by_bundle",
    "list_variables_by_step",
    "render_step_prompt",
    "copy_rendered_step_prompt",
    "save_bundle_variant",
    "list_profiles",
    "get_recent_rendered_history",
  ].forEach((commandName) => {
    assert.match(
      libRs,
      new RegExp(`\\b${commandName}\\b`),
      `lib.rs should register the ${commandName} command.`,
    );
  });

  [
    "TemplateBundle",
    "TemplateStep",
    "TemplateVariable",
    "TemplateProfile",
    "RenderRequest",
    "RenderResult",
  ].forEach((modelName) => {
    assert.match(
      modelsRs,
      new RegExp(`\\b${modelName}\\b`),
      `models.rs should define ${modelName}.`,
    );
  });

  [
    "template_bundles",
    "template_steps",
    "template_variables",
    "template_profiles",
    "rendered_history",
    "parent_step_id",
    "branch_key",
    "next_steps_json",
  ].forEach((schemaToken) => {
    assert.match(
      serviceRs,
      new RegExp(schemaToken),
      `service.rs should include ${schemaToken} in the workflow SQLite schema.`,
    );
  });
});
