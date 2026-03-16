import { invoke } from "@tauri-apps/api/core";

type ViewId = "recent" | "bundles" | "templates" | "map" | "profiles" | "settings";
type PackFilter = "all" | "official" | "personal_example" | "user" | "favorites";
type TemplateSource = "built_in" | "user";
type BundleKind = "official" | "personal_example" | "user";
type VariableKind = "text" | "textarea" | "path" | "enum" | "boolean";

type AppSettings = {
  pickerHotkey: string;
  saveHotkey: string;
  defaultCategoryId: string;
  builtInSeedVersion: string;
  workflowSeedVersion: string;
};

type TemplateVariableOption = {
  label: string;
  value: string;
};

type TemplateBundle = {
  id: string;
  title: string;
  description: string;
  categoryId: string;
  toolchain: string;
  tags: string[];
  source: TemplateSource;
  bundleKind: BundleKind;
  sourceBundleId?: string | null;
  favorite: boolean;
  isHidden: boolean;
  sortOrder: number;
  stepCount: number;
  variableCount: number;
  createdAt: string;
  updatedAt: string;
};

type TemplateStep = {
  id: string;
  bundleId: string;
  stepKey: string;
  title: string;
  description: string;
  promptBody: string;
  promptRenderMode: string;
  triggerType: string;
  copyMode: string;
  recommendedOrder: number;
  parentStepId?: string | null;
  branchKey?: string | null;
  branchLabel?: string | null;
  nextSteps: string[];
  createdAt: string;
  updatedAt: string;
};

type TemplateVariable = {
  id: string;
  stepId: string;
  variableKey: string;
  label: string;
  kind: VariableKind;
  required: boolean;
  defaultValue: string;
  options: TemplateVariableOption[];
  helpText: string;
  example: string;
  validationRule: string;
  sortOrder: number;
  createdAt: string;
  updatedAt: string;
};

type TemplateProfile = {
  id: string;
  title: string;
  scope: "global" | "project";
  repoPath: string;
  defaults: Record<string, string>;
  createdAt: string;
  updatedAt: string;
};

type RenderPreview = {
  renderedBody: string;
  missingRequired: string[];
  warnings: string[];
  resolvedVariables: Record<string, string>;
  canCopy: boolean;
};

type RenderHistoryItem = {
  id: string;
  bundleId?: string | null;
  bundleTitle?: string | null;
  stepId?: string | null;
  stepTitle?: string | null;
  profileId?: string | null;
  profileTitle?: string | null;
  variables: Record<string, string>;
  renderedBody: string;
  copiedAt: string;
};

type WorkflowWorkspaceSnapshot = {
  bundles: TemplateBundle[];
  steps: TemplateStep[];
  variables: TemplateVariable[];
  profiles: TemplateProfile[];
  recentRenders: RenderHistoryItem[];
  settings: AppSettings;
};

type CopyRenderedStepOutcome = {
  preview: RenderPreview;
  historyItem: RenderHistoryItem;
  clipboardText: string;
};

type VariantStepForm = {
  id: string;
  title: string;
  description: string;
  promptBody: string;
  triggerType: string;
  copyMode: string;
};

type AppState = {
  snapshot: WorkflowWorkspaceSnapshot | null;
  view: ViewId;
  search: string;
  packFilter: PackFilter;
  toolchainFilter: string;
  selectedBundleId: string | null;
  selectedStepId: string | null;
  selectedProfileId: string | null;
  profileEditorId: string | null;
  formValues: Record<string, string>;
  preview: RenderPreview | null;
  previewToken: number;
  previewTimer: number | null;
  status: string;
  variantEditingBundleId: string | null;
};

const NAV_ITEMS: Array<{ id: ViewId; label: string; summary: string }> = [
  { id: "recent", label: "Recently Used", summary: "Replay the latest rendered prompts and filled variable sets." },
  { id: "bundles", label: "Workflow Bundles", summary: "Browse official generic packs plus personal example packs." },
  { id: "templates", label: "Templates", summary: "Flatten every workflow step into a searchable prompt template list." },
  { id: "map", label: "Workflow Map", summary: "Read the branch structure before choosing the next step." },
  { id: "profiles", label: "Profiles", summary: "Store repo, branch, and docs defaults for faster fill-before-copy." },
  { id: "settings", label: "Settings", summary: "Review hotkeys, seed versions, and local-first boundaries." },
];

const PACK_FILTERS: Array<{ id: PackFilter; label: string }> = [
  { id: "all", label: "All" },
  { id: "official", label: "Official" },
  { id: "personal_example", label: "Examples" },
  { id: "user", label: "My variants" },
  { id: "favorites", label: "Favorites" },
];

const PROFILE_DEFAULT_KEYS = [
  "repo_path",
  "docs_root",
  "prd_path",
  "branch_name",
  "service_name",
  "version",
  "ticket_id",
  "feature_name",
] as const;

const state: AppState = {
  snapshot: null,
  view: "bundles",
  search: "",
  packFilter: "all",
  toolchainFilter: "all",
  selectedBundleId: null,
  selectedStepId: null,
  selectedProfileId: null,
  profileEditorId: null,
  formValues: {},
  preview: null,
  previewToken: 0,
  previewTimer: null,
  status: "Loading workflow snapshot…",
  variantEditingBundleId: null,
};

const refs = {
  profileSummary: byId<HTMLElement>("profile-summary"),
  primaryNav: byId<HTMLElement>("primary-nav"),
  sourceFilterSummary: byId<HTMLElement>("source-filter-summary"),
  toolchainFilterSummary: byId<HTMLElement>("toolchain-filter-summary"),
  sourceFilters: byId<HTMLElement>("source-filters"),
  toolchainFilters: byId<HTMLElement>("toolchain-filters"),
  viewTitle: byId<HTMLElement>("view-title"),
  viewSummary: byId<HTMLElement>("view-summary"),
  listHeading: byId<HTMLElement>("list-heading"),
  listCount: byId<HTMLElement>("list-count"),
  listContent: byId<HTMLElement>("list-content"),
  detailContent: byId<HTMLElement>("detail-content"),
  statusText: byId<HTMLElement>("status-text"),
  searchInput: byId<HTMLInputElement>("search-input"),
  refreshButton: byId<HTMLButtonElement>("refresh-button"),
  variantDialog: byId<HTMLDialogElement>("variant-dialog"),
  variantForm: byId<HTMLFormElement>("variant-form"),
  closeVariantDialog: byId<HTMLButtonElement>("close-variant-dialog"),
  variantTitle: byId<HTMLInputElement>("variant-title"),
  variantToolchain: byId<HTMLInputElement>("variant-toolchain"),
  variantCategory: byId<HTMLInputElement>("variant-category"),
  variantTags: byId<HTMLInputElement>("variant-tags"),
  variantDescription: byId<HTMLTextAreaElement>("variant-description"),
  variantFavorite: byId<HTMLInputElement>("variant-favorite"),
  variantSteps: byId<HTMLElement>("variant-steps"),
};

void boot();

async function boot(): Promise<void> {
  wireGlobalEvents();
  await refreshSnapshot(false);
}

function wireGlobalEvents(): void {
  refs.searchInput.addEventListener("input", () => {
    state.search = refs.searchInput.value.trim();
    renderAll();
  });

  refs.refreshButton.addEventListener("click", () => {
    void refreshSnapshot(true);
  });

  refs.primaryNav.addEventListener("click", (event) => {
    const target = (event.target as HTMLElement).closest<HTMLButtonElement>("[data-nav]");
    if (!target) return;
    const nextView = target.dataset.nav as ViewId | undefined;
    if (!nextView) return;
    state.view = nextView;
    if (nextView === "profiles" && !state.profileEditorId) {
      state.profileEditorId = state.snapshot?.profiles[0]?.id ?? null;
    }
    renderAll();
  });

  refs.sourceFilters.addEventListener("click", (event) => {
    const target = (event.target as HTMLElement).closest<HTMLButtonElement>("[data-pack-filter]");
    if (!target) return;
    state.packFilter = (target.dataset.packFilter as PackFilter | undefined) ?? "all";
    ensureVisibleSelection();
    renderAll();
  });

  refs.toolchainFilters.addEventListener("click", (event) => {
    const target = (event.target as HTMLElement).closest<HTMLButtonElement>("[data-toolchain]");
    if (!target) return;
    state.toolchainFilter = target.dataset.toolchain ?? "all";
    ensureVisibleSelection();
    renderAll();
  });

  refs.listContent.addEventListener("click", (event) => {
    const button = (event.target as HTMLElement).closest<HTMLElement>("[data-action]");
    if (!button) return;
    const action = button.dataset.action;
    if (!action) return;

    switch (action) {
      case "select-bundle": {
        const bundleId = button.dataset.bundleId ?? null;
        if (!bundleId) return;
        selectBundle(bundleId, null);
        break;
      }
      case "select-step": {
        const bundleId = button.dataset.bundleId ?? null;
        const stepId = button.dataset.stepId ?? null;
        if (!bundleId || !stepId) return;
        selectBundle(bundleId, stepId);
        break;
      }
      case "select-history": {
        const historyId = button.dataset.historyId ?? null;
        if (!historyId) return;
        selectRecentHistory(historyId);
        break;
      }
      case "select-profile-editor": {
        state.profileEditorId = button.dataset.profileId ?? null;
        state.view = "profiles";
        renderAll();
        break;
      }
      default:
        break;
    }
  });

  refs.detailContent.addEventListener("click", (event) => {
    const button = (event.target as HTMLElement).closest<HTMLElement>("[data-action]");
    if (!button) return;
    const action = button.dataset.action;
    if (!action) return;
    void handleDetailAction(action, button.dataset);
  });

  refs.detailContent.addEventListener("input", (event) => {
    const target = event.target;
    if (!(target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement)) {
      return;
    }
    const key = target.dataset.varKey;
    if (!key) return;
    state.formValues[key] = target instanceof HTMLInputElement && target.type === "checkbox"
      ? String(target.checked)
      : target.value;
    schedulePreview();
  });

  refs.detailContent.addEventListener("change", (event) => {
    const target = event.target;
    if (!(target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement || target instanceof HTMLSelectElement)) {
      return;
    }
    const key = target.dataset.varKey;
    if (!key) return;
    if (target instanceof HTMLInputElement && target.type === "checkbox") {
      state.formValues[key] = String(target.checked);
    } else {
      state.formValues[key] = target.value;
    }
    schedulePreview();
  });

  refs.variantForm.addEventListener("submit", (event) => {
    event.preventDefault();
    void submitVariantDialog();
  });

  refs.closeVariantDialog.addEventListener("click", () => {
    refs.variantDialog.close();
  });
}

async function refreshSnapshot(showStatusMessage: boolean): Promise<void> {
  try {
    if (showStatusMessage) {
      setStatus("Refreshing workflow snapshot…");
    }
    const snapshot = await invoke<WorkflowWorkspaceSnapshot>("load_workflow_snapshot");
    state.snapshot = snapshot;
    hydrateSelection();
    renderAll();
    schedulePreview();
    if (showStatusMessage) {
      setStatus("Workflow snapshot refreshed.");
    }
  } catch (error) {
    setStatus(errorMessage(error), true);
  }
}

function hydrateSelection(): void {
  const snapshot = state.snapshot;
  if (!snapshot) return;

  if (!state.selectedProfileId || !snapshot.profiles.some((profile) => profile.id === state.selectedProfileId)) {
    state.selectedProfileId = snapshot.profiles[0]?.id ?? null;
  }

  if (!state.profileEditorId || !snapshot.profiles.some((profile) => profile.id === state.profileEditorId)) {
    state.profileEditorId = snapshot.profiles[0]?.id ?? null;
  }

  ensureVisibleSelection();
}

function ensureVisibleSelection(): void {
  const bundleOptions = visibleBundles();
  if (!bundleOptions.length) {
    state.selectedBundleId = null;
    state.selectedStepId = null;
    state.formValues = {};
    state.preview = null;
    return;
  }

  if (!state.selectedBundleId || !bundleOptions.some((bundle) => bundle.id === state.selectedBundleId)) {
    state.selectedBundleId = bundleOptions[0]?.id ?? null;
  }

  const steps = selectedBundleSteps();
  if (!steps.length) {
    state.selectedStepId = null;
    state.formValues = {};
    state.preview = null;
    return;
  }

  if (!state.selectedStepId || !steps.some((step) => step.id === state.selectedStepId)) {
    state.selectedStepId = steps[0]?.id ?? null;
    seedFormValuesForCurrentStep();
  } else if (!hasAllCurrentVariableKeys()) {
    seedFormValuesForCurrentStep(true);
  }
}

function renderAll(): void {
  renderSidebar();
  renderTopbar();
  renderList();
  renderDetail();
}

function renderSidebar(): void {
  const snapshot = state.snapshot;
  const activeProfile = currentProfile();
  refs.profileSummary.textContent = activeProfile
    ? `Active profile: ${activeProfile.title}${activeProfile.repoPath ? ` · ${activeProfile.repoPath}` : ""}`
    : "No profile selected yet.";

  refs.primaryNav.innerHTML = NAV_ITEMS.map((item) => {
    const isActive = item.id === state.view;
    return `
      <button class="nav-button${isActive ? " is-active" : ""}" type="button" data-nav="${item.id}" aria-pressed="${String(isActive)}">
        <span>${escapeHtml(item.label)}</span>
        <small>${escapeHtml(item.summary)}</small>
      </button>
    `;
  }).join("");

  refs.sourceFilterSummary.textContent = PACK_FILTERS.find((filter) => filter.id === state.packFilter)?.label ?? "All";
  refs.sourceFilters.innerHTML = PACK_FILTERS.map((filter) => {
    const isActive = filter.id === state.packFilter;
    return `
      <button class="filter-chip${isActive ? " is-active" : ""}" type="button" data-pack-filter="${filter.id}">
        ${escapeHtml(filter.label)}
      </button>
    `;
  }).join("");

  const toolchains = ["all", ...new Set((snapshot?.bundles ?? []).map((bundle) => bundle.toolchain).filter(Boolean))];
  refs.toolchainFilterSummary.textContent = state.toolchainFilter === "all" ? "All" : state.toolchainFilter;
  refs.toolchainFilters.innerHTML = toolchains.map((toolchain) => {
    const isActive = toolchain === state.toolchainFilter;
    const label = toolchain === "all" ? "All" : toolchain;
    return `
      <button class="filter-chip${isActive ? " is-active" : ""}" type="button" data-toolchain="${escapeHtml(toolchain)}">
        ${escapeHtml(label)}
      </button>
    `;
  }).join("");
}

function renderTopbar(): void {
  const viewMeta = NAV_ITEMS.find((item) => item.id === state.view) ?? NAV_ITEMS[1];
  refs.viewTitle.textContent = viewMeta.label;
  refs.viewSummary.textContent = viewMeta.summary;
  refs.listHeading.textContent = viewMeta.id === "bundles" ? "Browse bundles" : viewMeta.label;
  refs.listCount.textContent = `${listItemsCount()} items`;
}

function renderList(): void {
  const items = listMarkup();
  refs.listContent.innerHTML = items;
}

function renderDetail(): void {
  switch (state.view) {
    case "profiles":
      refs.detailContent.innerHTML = renderProfilesDetail();
      return;
    case "settings":
      refs.detailContent.innerHTML = renderSettingsDetail();
      return;
    default:
      refs.detailContent.innerHTML = renderWorkflowDetail();
      return;
  }
}

function listItemsCount(): number {
  switch (state.view) {
    case "recent":
      return filteredRecentRenders().length;
    case "bundles":
    case "map":
      return visibleBundles().length;
    case "templates":
      return filteredTemplates().length;
    case "profiles":
      return state.snapshot?.profiles.length ?? 0;
    case "settings":
      return 1;
  }
}

function listMarkup(): string {
  switch (state.view) {
    case "recent":
      return renderRecentList();
    case "bundles":
    case "map":
      return renderBundleList();
    case "templates":
      return renderTemplateList();
    case "profiles":
      return renderProfilesList();
    case "settings":
      return `<div class="empty-state"><strong>Settings live in the detail panel.</strong><p>Use the panel on the right to review hotkeys and local-first boundaries.</p></div>`;
  }
}

function renderRecentList(): string {
  const history = filteredRecentRenders();
  if (!history.length) {
    return emptyState("No rendered history yet.", "Copy any workflow step to start building a recent replay list.");
  }
  return history.map((item) => {
    const selected = item.stepId === state.selectedStepId;
    return `
      <article class="list-card${selected ? " is-selected" : ""}" data-action="select-history" data-history-id="${item.id}" tabindex="0">
        <div class="list-card__header">
          <div>
            <h4>${escapeHtml(item.stepTitle ?? "Untitled step")}</h4>
            <p>${escapeHtml(item.bundleTitle ?? "Unknown bundle")}</p>
          </div>
          <span class="pill pill--muted">${escapeHtml(formatDate(item.copiedAt))}</span>
        </div>
        <p class="list-card__body">${escapeHtml(item.renderedBody.slice(0, 180))}${item.renderedBody.length > 180 ? "…" : ""}</p>
        <div class="meta-row">${renderVariablesSummary(item.variables)}</div>
      </article>
    `;
  }).join("");
}

function renderBundleList(): string {
  const bundles = visibleBundles();
  if (!bundles.length) {
    return emptyState("No bundles match the current filters.", "Try clearing the search or switching pack/toolchain filters.");
  }
  return bundles.map((bundle) => {
    const selected = bundle.id === state.selectedBundleId;
    return `
      <article class="list-card${selected ? " is-selected" : ""}" data-action="select-bundle" data-bundle-id="${bundle.id}" tabindex="0">
        <div class="list-card__header">
          <div>
            <h4>${escapeHtml(bundle.title)}</h4>
            <p>${escapeHtml(bundle.description)}</p>
          </div>
          <span class="pill ${bundle.bundleKind === "official" ? "pill--brand" : bundle.bundleKind === "personal_example" ? "pill--accent" : "pill--muted"}">
            ${bundle.bundleKind === "official" ? "Official" : bundle.bundleKind === "personal_example" ? "Example" : "Variant"}
          </span>
        </div>
        <div class="meta-row">
          ${badge(bundle.toolchain, "muted")}
          ${badge(bundle.source === "built_in" ? "Built-in" : "User", bundle.source === "built_in" ? "muted" : "accent")}
          ${badge(`${bundle.stepCount} steps`, "muted")}
          ${bundle.favorite ? badge("Favorite", "brand") : ""}
        </div>
        <div class="tag-row">${bundle.tags.map((tag) => badge(tag, "ghost")).join("")}</div>
      </article>
    `;
  }).join("");
}

function renderTemplateList(): string {
  const templates = filteredTemplates();
  if (!templates.length) {
    return emptyState("No templates match the current filters.", "Try a different search or bundle filter.");
  }
  return templates.map(({ step, bundle }) => {
    const selected = step.id === state.selectedStepId;
    return `
      <article class="list-card${selected ? " is-selected" : ""}" data-action="select-step" data-bundle-id="${bundle.id}" data-step-id="${step.id}" tabindex="0">
        <div class="list-card__header">
          <div>
            <h4>${escapeHtml(step.title)}</h4>
            <p>${escapeHtml(bundle.title)} · ${escapeHtml(step.description)}</p>
          </div>
          <span class="pill pill--muted">${escapeHtml(step.triggerType)}</span>
        </div>
        <p class="list-card__body">${escapeHtml(step.promptBody.slice(0, 160))}${step.promptBody.length > 160 ? "…" : ""}</p>
        <div class="meta-row">
          ${badge(bundle.toolchain, "muted")}
          ${badge(bundle.bundleKind === "official" ? "Official" : bundle.bundleKind === "personal_example" ? "Example" : "Variant", bundle.bundleKind === "official" ? "brand" : bundle.bundleKind === "personal_example" ? "accent" : "muted")}
          ${badge(`${variablesForStep(step.id).length} vars`, "muted")}
        </div>
      </article>
    `;
  }).join("");
}

function renderProfilesList(): string {
  const profiles = state.snapshot?.profiles ?? [];
  if (!profiles.length) {
    return emptyState("No profiles found.", "Create a profile from the detail panel to store repo and branch defaults.");
  }
  return profiles.map((profile) => {
    const isEditorSelected = profile.id === state.profileEditorId;
    const isActive = profile.id === state.selectedProfileId;
    return `
      <article class="list-card${isEditorSelected ? " is-selected" : ""}" data-action="select-profile-editor" data-profile-id="${profile.id}" tabindex="0">
        <div class="list-card__header">
          <div>
            <h4>${escapeHtml(profile.title)}</h4>
            <p>${escapeHtml(profile.scope)}${profile.repoPath ? ` · ${escapeHtml(profile.repoPath)}` : ""}</p>
          </div>
          ${isActive ? badge("Active", "brand") : badge("Stored", "muted")}
        </div>
        <div class="meta-row">${renderVariablesSummary(profile.defaults)}</div>
      </article>
    `;
  }).join("");
}

function renderWorkflowDetail(): string {
  const bundle = currentBundle();
  if (!bundle) {
    return emptyState("Select a bundle to continue.", "Use the list on the left to pick a workflow bundle or a recent render.");
  }

  const step = currentStep();
  const steps = stepsForBundle(bundle.id);
  const selectedVariables = step ? variablesForStep(step.id) : [];

  return `
    <div class="detail-stack">
      <header class="detail-header-card">
        <div>
          <p class="eyebrow">Bundle</p>
          <h3>${escapeHtml(bundle.title)}</h3>
          <p class="muted-text">${escapeHtml(bundle.description)}</p>
        </div>
        <div class="detail-actions">
          <button type="button" class="secondary" data-action="toggle-favorite" data-bundle-id="${bundle.id}" data-favorite="${String(!bundle.favorite)}">
            ${bundle.favorite ? "Unfavorite" : "Favorite"}
          </button>
          ${bundle.source === "built_in"
            ? `<button type="button" data-action="save-as-variant" data-bundle-id="${bundle.id}">Save as variant</button>`
            : `<button type="button" data-action="open-variant-editor" data-bundle-id="${bundle.id}">Edit variant</button>`}
        </div>
      </header>

      <section class="detail-meta-card">
        <div class="meta-row">
          ${badge(bundle.toolchain, "muted")}
          ${badge(bundle.bundleKind === "official" ? "Official" : bundle.bundleKind === "personal_example" ? "Example" : "Variant", bundle.bundleKind === "official" ? "brand" : bundle.bundleKind === "personal_example" ? "accent" : "muted")}
          ${badge(bundle.source === "built_in" ? "Built-in" : "User", bundle.source === "built_in" ? "muted" : "accent")}
          ${badge(`${bundle.stepCount} steps`, "muted")}
          ${badge(`${bundle.variableCount} vars`, "muted")}
        </div>
        <div class="tag-row">${bundle.tags.map((tag) => badge(tag, "ghost")).join("")}</div>
      </section>

      ${state.view === "map" ? renderWorkflowMap(bundle, steps) : ""}

      <section class="detail-grid">
        <aside class="step-rail">
          <div class="step-rail__header">
            <p class="eyebrow">Step rail</p>
            <span class="muted-text">Main path + optional branches</span>
          </div>
          ${steps.map((candidate) => renderStepRailItem(candidate)).join("")}
        </aside>

        <div class="step-body">
          ${step ? renderCurrentStep(step, selectedVariables) : emptyState("Select a step", "Choose a step from the rail to fill variables and preview the final prompt.")}
        </div>
      </section>
    </div>
  `;
}

function renderWorkflowMap(bundle: TemplateBundle, steps: TemplateStep[]): string {
  return `
    <section class="workflow-map-card">
      <div class="workflow-map-card__header">
        <div>
          <p class="eyebrow">Workflow map</p>
          <h4>${escapeHtml(bundle.title)} map</h4>
        </div>
        <p class="muted-text">Recommended path stays on the main lane. Optional branches offset to the right.</p>
      </div>
      <div class="workflow-map-grid">
        ${steps.map((step) => {
          const branchClass = step.branchKey && step.branchKey !== "main" ? "is-branch" : "is-main";
          const selected = step.id === state.selectedStepId ? " is-selected" : "";
          return `
            <article class="workflow-node ${branchClass}${selected}">
              <div class="workflow-node__top">
                <span class="pill pill--muted">${escapeHtml(String(step.recommendedOrder + 1))}</span>
                ${step.branchLabel ? badge(step.branchLabel, "accent") : badge("Main", "brand")}
              </div>
              <h5>${escapeHtml(step.title)}</h5>
              <p>${escapeHtml(step.description)}</p>
              <div class="meta-row">${badge(step.triggerType, "muted")}${badge(nextStepSummary(step), "ghost")}</div>
            </article>
          `;
        }).join("")}
      </div>
    </section>
  `;
}

function renderCurrentStep(step: TemplateStep, variables: TemplateVariable[]): string {
  const previewMarkup = renderPreviewPanel();
  return `
    <section class="step-card">
      <header class="step-card__header">
        <div>
          <p class="eyebrow">Current step</p>
          <h4>${escapeHtml(step.title)}</h4>
          <p class="muted-text">${escapeHtml(step.description)}</p>
        </div>
        <div class="meta-row">
          ${badge(step.triggerType, "muted")}
          ${badge(step.copyMode, "muted")}
          ${step.branchLabel ? badge(step.branchLabel, "accent") : badge("Main path", "brand")}
        </div>
      </header>

      <section class="step-card__section">
        <div class="section-heading">
          <h5>Template body</h5>
          <span class="muted-text">Source text stays read-only until you save a variant.</span>
        </div>
        <pre class="code-surface">${escapeHtml(step.promptBody)}</pre>
      </section>

      <section class="detail-grid detail-grid--preview">
        <div class="step-card__section">
          <div class="section-heading">
            <h5>Fill variables</h5>
            <div class="meta-row">
              <button class="secondary" type="button" data-action="reset-values">Reset to defaults</button>
              <button type="button" data-action="copy-step" ${state.preview?.canCopy ? "" : "disabled"}>Copy rendered prompt</button>
            </div>
          </div>
          ${variables.length ? renderVariableFields(variables) : `<div class="empty-inline"><strong>No placeholders for this step.</strong><p>You can copy it directly.</p></div>`}
          <div class="step-card__submeta">
            <span>${escapeHtml(nextStepSummary(step))}</span>
            <span>Using profile: ${escapeHtml(currentProfile()?.title ?? "none")}</span>
          </div>
        </div>

        ${previewMarkup}
      </section>
    </section>
  `;
}

function renderVariableFields(variables: TemplateVariable[]): string {
  return `
    <div class="field-grid">
      ${variables.map((variable) => renderVariableField(variable)).join("")}
    </div>
  `;
}

function renderVariableField(variable: TemplateVariable): string {
  const value = currentFieldValue(variable);
  const help = variable.helpText || variable.example;
  const requiredMarker = variable.required ? `<span class="required-pill">Required</span>` : "";

  switch (variable.kind) {
    case "textarea":
      return `
        <label class="field-card field-card--full">
          <span class="field-label">${escapeHtml(variable.label)} ${requiredMarker}</span>
          <textarea rows="4" data-var-key="${variable.variableKey}" placeholder="${escapeHtml(variable.example || variable.defaultValue || "")}">${escapeHtml(value)}</textarea>
          ${help ? `<small>${escapeHtml(help)}</small>` : ""}
        </label>
      `;
    case "enum":
      return `
        <label class="field-card">
          <span class="field-label">${escapeHtml(variable.label)} ${requiredMarker}</span>
          <select data-var-key="${variable.variableKey}">
            ${!variable.required ? `<option value="">Select…</option>` : ""}
            ${variable.options.map((option) => `<option value="${escapeHtml(option.value)}" ${option.value === value ? "selected" : ""}>${escapeHtml(option.label)}</option>`).join("")}
          </select>
          ${help ? `<small>${escapeHtml(help)}</small>` : ""}
        </label>
      `;
    case "boolean": {
      const checked = value === "true";
      return `
        <label class="field-card checkbox-row field-card--full">
          <input type="checkbox" data-var-key="${variable.variableKey}" ${checked ? "checked" : ""} />
          <span>
            <strong>${escapeHtml(variable.label)}</strong>
            <small>${escapeHtml(help || "Toggle to include or exclude this behavior in the rendered prompt.")}</small>
          </span>
        </label>
      `;
    }
    default:
      return `
        <label class="field-card">
          <span class="field-label">${escapeHtml(variable.label)} ${requiredMarker}</span>
          <input data-var-key="${variable.variableKey}" value="${escapeHtml(value)}" placeholder="${escapeHtml(variable.example || variable.defaultValue || "")}" />
          ${help ? `<small>${escapeHtml(help)}</small>` : ""}
        </label>
      `;
  }
}

function renderPreviewPanel(): string {
  const preview = state.preview;
  const warnings = preview?.warnings ?? [];
  const missing = preview?.missingRequired ?? [];
  const tone = preview?.canCopy ? "is-ready" : "is-blocked";
  const header = preview?.canCopy ? "Ready to copy" : missing.length ? "Fill required variables before copy" : "Preview updates as you type";

  return `
    <section class="step-card__section preview-card ${tone}">
      <div class="section-heading">
        <div>
          <h5>Rendered preview</h5>
          <p class="muted-text">Preview is always generated by the Rust render layer so copy output matches exactly.</p>
        </div>
        <span class="pill ${preview?.canCopy ? "pill--brand" : "pill--accent"}">${escapeHtml(header)}</span>
      </div>
      ${missing.length ? `<div class="alert alert--danger"><strong>Missing:</strong> ${escapeHtml(missing.join(", "))}</div>` : ""}
      ${warnings.length ? `<div class="alert alert--warning"><strong>Warnings:</strong><ul>${warnings.map((warning) => `<li>${escapeHtml(warning)}</li>`).join("")}</ul></div>` : ""}
      <pre class="code-surface code-surface--preview">${escapeHtml(preview?.renderedBody ?? "Select a step to generate a preview.")}</pre>
    </section>
  `;
}

function renderProfilesDetail(): string {
  const profile = state.profileEditorId ? profileById(state.profileEditorId) : null;
  const defaults = profile?.defaults ?? {};
  return `
    <div class="detail-stack">
      <header class="detail-header-card">
        <div>
          <p class="eyebrow">Profiles</p>
          <h3>${escapeHtml(profile?.title ?? "Create a new profile")}</h3>
          <p class="muted-text">Profiles prefill repo paths, branch names, PRD paths, and other high-frequency variables.</p>
        </div>
        <div class="detail-actions">
          <button type="button" class="secondary" data-action="new-profile">New profile</button>
          ${profile ? `<button type="button" data-action="set-active-profile" data-profile-id="${profile.id}">${profile.id === state.selectedProfileId ? "Active profile" : "Use for rendering"}</button>` : ""}
        </div>
      </header>

      <section class="step-card">
        <div class="field-grid">
          <label class="field-card">
            <span class="field-label">Profile title</span>
            <input id="profile-editor-title" value="${escapeHtml(profile?.title ?? "")}" />
          </label>
          <label class="field-card">
            <span class="field-label">Scope</span>
            <select id="profile-editor-scope">
              <option value="global" ${(profile?.scope ?? "global") === "global" ? "selected" : ""}>global</option>
              <option value="project" ${(profile?.scope ?? "global") === "project" ? "selected" : ""}>project</option>
            </select>
          </label>
          <label class="field-card field-card--full">
            <span class="field-label">Repo path</span>
            <input id="profile-editor-repo" value="${escapeHtml(profile?.repoPath ?? "")}" placeholder="/Users/me/project" />
          </label>
        </div>

        <section class="step-card__section">
          <div class="section-heading">
            <h5>Default values</h5>
            <p class="muted-text">Only the keys you care about need values. Everything else can stay empty.</p>
          </div>
          <div class="field-grid">
            ${PROFILE_DEFAULT_KEYS.map((key) => `
              <label class="field-card">
                <span class="field-label">${escapeHtml(key)}</span>
                <input data-profile-default-key="${key}" value="${escapeHtml(defaults[key] ?? "")}" />
              </label>
            `).join("")}
          </div>
        </section>

        <div class="detail-actions">
          <button type="button" data-action="save-profile">${profile ? "Save profile" : "Create profile"}</button>
        </div>
      </section>
    </div>
  `;
}

function renderSettingsDetail(): string {
  const settings = state.snapshot?.settings;
  if (!settings) {
    return emptyState("Settings unavailable.", "Refresh the workspace to load local settings.");
  }
  return `
    <div class="detail-stack">
      <header class="detail-header-card">
        <div>
          <p class="eyebrow">Settings</p>
          <h3>Local-first boundaries</h3>
          <p class="muted-text">This app renders prompts and stores workflow bundles locally. It never executes shell commands or calls an LLM directly.</p>
        </div>
      </header>

      <section class="step-card">
        <div class="field-grid">
          <label class="field-card">
            <span class="field-label">Picker hotkey</span>
            <input id="settings-picker-hotkey" value="${escapeHtml(settings.pickerHotkey)}" />
          </label>
          <label class="field-card">
            <span class="field-label">Save hotkey</span>
            <input id="settings-save-hotkey" value="${escapeHtml(settings.saveHotkey)}" />
          </label>
          <label class="field-card">
            <span class="field-label">Built-in prompt seed version</span>
            <input value="${escapeHtml(settings.builtInSeedVersion)}" disabled />
          </label>
          <label class="field-card">
            <span class="field-label">Workflow seed version</span>
            <input value="${escapeHtml(settings.workflowSeedVersion)}" disabled />
          </label>
        </div>
        <section class="step-card__section">
          <div class="info-card">
            <strong>In scope</strong>
            <p>Workflow bundles, placeholder schema, fill-before-copy, rendered preview, user variants, official generic packs, and personal example packs.</p>
          </div>
          <div class="info-card info-card--muted">
            <strong>Out of scope</strong>
            <p>No shell execution, no built-in LLM, no cloud sync, no online collaboration, and no auto-context scraping.</p>
          </div>
        </section>
        <div class="detail-actions">
          <button type="button" data-action="save-settings">Save settings</button>
        </div>
      </section>
    </div>
  `;
}

function renderStepRailItem(step: TemplateStep): string {
  const selected = step.id === state.selectedStepId;
  const badgeTone = step.branchKey && step.branchKey !== "main" ? "accent" : "brand";
  return `
    <button class="step-rail__item${selected ? " is-selected" : ""}" type="button" data-action="pick-step" data-step-id="${step.id}">
      <div class="step-rail__item-top">
        <span class="pill pill--muted">${escapeHtml(String(step.recommendedOrder + 1))}</span>
        ${badge(step.branchLabel ?? "Main", badgeTone)}
      </div>
      <strong>${escapeHtml(step.title)}</strong>
      <small>${escapeHtml(step.description)}</small>
      <span class="muted-text">${escapeHtml(nextStepSummary(step))}</span>
    </button>
  `;
}

async function handleDetailAction(action: string, data: DOMStringMap): Promise<void> {
  switch (action) {
    case "pick-step": {
      const stepId = data.stepId ?? null;
      if (!stepId) return;
      state.selectedStepId = stepId;
      seedFormValuesForCurrentStep();
      state.preview = null;
      renderDetail();
      schedulePreview();
      break;
    }
    case "toggle-favorite": {
      const bundleId = data.bundleId ?? null;
      const favorite = data.favorite === "true";
      if (!bundleId) return;
      try {
        await invoke<TemplateBundle>("toggle_bundle_favorite", { bundleId, favorite });
        await refreshSnapshot(false);
        setStatus(favorite ? "Bundle marked as favorite." : "Bundle removed from favorites.");
      } catch (error) {
        setStatus(errorMessage(error), true);
      }
      break;
    }
    case "save-as-variant": {
      const bundleId = data.bundleId ?? null;
      if (!bundleId) return;
      try {
        const bundle = await invoke<TemplateBundle>("save_bundle_variant", { input: { bundleId } });
        await refreshSnapshot(false);
        state.selectedBundleId = bundle.id;
        ensureVisibleSelection();
        renderAll();
        setStatus(`Saved ${bundle.title} as a user variant.`);
      } catch (error) {
        setStatus(errorMessage(error), true);
      }
      break;
    }
    case "open-variant-editor": {
      const bundleId = data.bundleId ?? null;
      if (!bundleId) return;
      openVariantDialog(bundleId);
      break;
    }
    case "copy-step": {
      const step = currentStep();
      if (!step) return;
      try {
        const outcome = await invoke<CopyRenderedStepOutcome>("copy_rendered_step_prompt", {
          stepId: step.id,
          variablesJson: variablePayloadForCurrentStep(),
          profileId: state.selectedProfileId,
        });
        state.preview = outcome.preview;
        await refreshSnapshot(false);
        setStatus(`Copied ${step.title} to the clipboard.`);
      } catch (error) {
        setStatus(errorMessage(error), true);
      }
      break;
    }
    case "reset-values": {
      seedFormValuesForCurrentStep();
      renderDetail();
      schedulePreview();
      break;
    }
    case "new-profile": {
      state.profileEditorId = null;
      renderDetail();
      break;
    }
    case "set-active-profile": {
      const profileId = data.profileId ?? null;
      if (!profileId) return;
      state.selectedProfileId = profileId;
      seedFormValuesForCurrentStep();
      renderAll();
      schedulePreview();
      setStatus(`Using profile ${profileById(profileId)?.title ?? profileId} for preview and copy.`);
      break;
    }
    case "save-profile": {
      await saveProfileFromDetail();
      break;
    }
    case "save-settings": {
      await saveSettingsFromDetail();
      break;
    }
    default:
      break;
  }
}

function openVariantDialog(bundleId: string): void {
  const bundle = bundleById(bundleId);
  if (!bundle || bundle.source !== "user") return;
  state.variantEditingBundleId = bundleId;
  refs.variantTitle.value = bundle.title;
  refs.variantToolchain.value = bundle.toolchain;
  refs.variantCategory.value = bundle.categoryId;
  refs.variantTags.value = bundle.tags.join(", ");
  refs.variantDescription.value = bundle.description;
  refs.variantFavorite.checked = bundle.favorite;
  refs.variantSteps.innerHTML = stepsForBundle(bundle.id)
    .map((step) => `
      <section class="variant-step-card" data-step-id="${step.id}">
        <div class="variant-step-card__top">
          <h5>${escapeHtml(step.title)}</h5>
          <span class="pill pill--muted">${escapeHtml(step.triggerType)}</span>
        </div>
        <label>
          Step title
          <input data-step-field="title" value="${escapeHtml(step.title)}" />
        </label>
        <label>
          Description
          <textarea rows="2" data-step-field="description">${escapeHtml(step.description)}</textarea>
        </label>
        <div class="dialog-grid dialog-grid--two">
          <label>
            Trigger type
            <input data-step-field="triggerType" value="${escapeHtml(step.triggerType)}" />
          </label>
          <label>
            Copy mode
            <input data-step-field="copyMode" value="${escapeHtml(step.copyMode)}" />
          </label>
        </div>
        <label>
          Prompt body
          <textarea rows="6" data-step-field="promptBody">${escapeHtml(step.promptBody)}</textarea>
        </label>
      </section>
    `)
    .join("");
  refs.variantDialog.showModal();
}

async function submitVariantDialog(): Promise<void> {
  const bundleId = state.variantEditingBundleId;
  if (!bundleId) return;
  const steps: VariantStepForm[] = Array.from(refs.variantSteps.querySelectorAll<HTMLElement>("[data-step-id]")).map((card) => ({
    id: card.dataset.stepId ?? "",
    title: valueOf(card, '[data-step-field="title"]'),
    description: valueOf(card, '[data-step-field="description"]'),
    triggerType: valueOf(card, '[data-step-field="triggerType"]'),
    copyMode: valueOf(card, '[data-step-field="copyMode"]'),
    promptBody: valueOf(card, '[data-step-field="promptBody"]'),
  }));

  try {
    const updated = await invoke<TemplateBundle>("update_user_bundle", {
      input: {
        bundleId,
        title: refs.variantTitle.value,
        description: refs.variantDescription.value,
        toolchain: refs.variantToolchain.value,
        categoryId: refs.variantCategory.value,
        tags: splitTags(refs.variantTags.value),
        favorite: refs.variantFavorite.checked,
        steps,
      },
    });
    refs.variantDialog.close();
    await refreshSnapshot(false);
    state.selectedBundleId = updated.id;
    ensureVisibleSelection();
    renderAll();
    schedulePreview();
    setStatus(`Saved variant ${updated.title}.`);
  } catch (error) {
    setStatus(errorMessage(error), true);
  }
}

async function saveProfileFromDetail(): Promise<void> {
  const title = valueFromDetail<HTMLInputElement>("profile-editor-title");
  const scope = valueFromDetail<HTMLSelectElement>("profile-editor-scope");
  const repoPath = valueFromDetail<HTMLInputElement>("profile-editor-repo");
  const defaults = collectProfileDefaults();
  try {
    if (state.profileEditorId) {
      const updated = await invoke<TemplateProfile>("update_profile", {
        input: { id: state.profileEditorId, title, scope, repoPath, defaults },
      });
      state.selectedProfileId = updated.id;
      state.profileEditorId = updated.id;
      setStatus(`Saved profile ${updated.title}.`);
    } else {
      const created = await invoke<TemplateProfile>("create_profile", {
        input: { title, scope, repoPath, defaults },
      });
      state.selectedProfileId = created.id;
      state.profileEditorId = created.id;
      setStatus(`Created profile ${created.title}.`);
    }
    await refreshSnapshot(false);
    seedFormValuesForCurrentStep();
    renderAll();
    schedulePreview();
  } catch (error) {
    setStatus(errorMessage(error), true);
  }
}

async function saveSettingsFromDetail(): Promise<void> {
  const snapshot = state.snapshot;
  if (!snapshot) return;
  const pickerHotkey = valueFromDetail<HTMLInputElement>("settings-picker-hotkey");
  const saveHotkey = valueFromDetail<HTMLInputElement>("settings-save-hotkey");
  try {
    await invoke<AppSettings>("update_settings", {
      update: {
        pickerHotkey,
        saveHotkey,
        defaultCategoryId: snapshot.settings.defaultCategoryId,
      },
    });
    await refreshSnapshot(false);
    setStatus("Local settings saved.");
  } catch (error) {
    setStatus(errorMessage(error), true);
  }
}

function schedulePreview(): void {
  if (!currentStep()) {
    state.preview = null;
    renderDetail();
    return;
  }
  if (state.previewTimer !== null) {
    window.clearTimeout(state.previewTimer);
  }
  state.previewTimer = window.setTimeout(() => {
    state.previewTimer = null;
    void refreshPreview();
  }, 120);
}

async function refreshPreview(): Promise<void> {
  const step = currentStep();
  if (!step) {
    state.preview = null;
    renderDetail();
    return;
  }
  const token = ++state.previewToken;
  try {
    const preview = await invoke<RenderPreview>("render_step_prompt", {
      stepId: step.id,
      variablesJson: variablePayloadForCurrentStep(),
      profileId: state.selectedProfileId,
    });
    if (token !== state.previewToken || step.id !== currentStep()?.id) {
      return;
    }
    state.preview = preview;
    const previewSection = refs.detailContent.querySelector<HTMLElement>(".preview-card");
    const previewMarkup = renderPreviewPanel();
    if (previewSection) {
      previewSection.outerHTML = previewMarkup;
    } else {
      renderDetail();
    }
    const copyButton = refs.detailContent.querySelector<HTMLButtonElement>('[data-action="copy-step"]');
    if (copyButton) {
      copyButton.disabled = !preview.canCopy;
    }
  } catch (error) {
    if (token !== state.previewToken) {
      return;
    }
    setStatus(errorMessage(error), true);
  }
}

function selectBundle(bundleId: string, stepId: string | null): void {
  state.view = state.view === "recent" ? "bundles" : state.view;
  state.selectedBundleId = bundleId;
  const steps = stepsForBundle(bundleId);
  state.selectedStepId = stepId && steps.some((item) => item.id === stepId)
    ? stepId
    : steps[0]?.id ?? null;
  seedFormValuesForCurrentStep();
  state.preview = null;
  renderAll();
  schedulePreview();
}

function selectRecentHistory(historyId: string): void {
  const item = state.snapshot?.recentRenders.find((history) => history.id === historyId);
  if (!item?.bundleId || !item.stepId) return;
  state.view = "recent";
  state.selectedBundleId = item.bundleId;
  state.selectedStepId = item.stepId;
  state.formValues = { ...item.variables };
  if (item.profileId) {
    state.selectedProfileId = item.profileId;
  }
  state.preview = null;
  renderAll();
  schedulePreview();
}

function seedFormValuesForCurrentStep(preserveExisting = false): void {
  const step = currentStep();
  if (!step) {
    state.formValues = {};
    return;
  }
  const variables = variablesForStep(step.id);
  const profileDefaults = currentProfile()?.defaults ?? {};
  const nextValues: Record<string, string> = {};
  for (const variable of variables) {
    const fallback = profileDefaults[variable.variableKey] ?? variable.defaultValue ?? "";
    nextValues[variable.variableKey] = preserveExisting
      ? state.formValues[variable.variableKey] ?? fallback
      : fallback;
  }
  state.formValues = nextValues;
}

function hasAllCurrentVariableKeys(): boolean {
  const step = currentStep();
  if (!step) return true;
  return variablesForStep(step.id).every((variable) => variable.variableKey in state.formValues);
}

function variablePayloadForCurrentStep(): Record<string, string> {
  const step = currentStep();
  if (!step) return {};
  return variablesForStep(step.id).reduce<Record<string, string>>((accumulator, variable) => {
    accumulator[variable.variableKey] = currentFieldValue(variable);
    return accumulator;
  }, {});
}

function currentFieldValue(variable: TemplateVariable): string {
  if (variable.variableKey in state.formValues) {
    return state.formValues[variable.variableKey] ?? "";
  }
  return currentProfile()?.defaults[variable.variableKey] ?? variable.defaultValue ?? "";
}

function visibleBundles(): TemplateBundle[] {
  const bundles = state.snapshot?.bundles ?? [];
  return bundles.filter((bundle) => {
    if (bundle.isHidden) return false;
    if (state.packFilter === "official" && bundle.bundleKind !== "official") return false;
    if (state.packFilter === "personal_example" && bundle.bundleKind !== "personal_example") return false;
    if (state.packFilter === "user" && bundle.source !== "user") return false;
    if (state.packFilter === "favorites" && !bundle.favorite) return false;
    if (state.toolchainFilter !== "all" && bundle.toolchain !== state.toolchainFilter) return false;
    if (!state.search) return true;
    const haystack = [bundle.title, bundle.description, bundle.toolchain, bundle.categoryId, ...bundle.tags]
      .join(" ")
      .toLowerCase();
    return haystack.includes(state.search.toLowerCase());
  });
}

function filteredTemplates(): Array<{ step: TemplateStep; bundle: TemplateBundle }> {
  const bundlesById = new Map((state.snapshot?.bundles ?? []).map((bundle) => [bundle.id, bundle]));
  return (state.snapshot?.steps ?? [])
    .map((step) => {
      const bundle = bundlesById.get(step.bundleId);
      return bundle ? { step, bundle } : null;
    })
    .filter((entry): entry is { step: TemplateStep; bundle: TemplateBundle } => Boolean(entry))
    .filter(({ bundle, step }) => {
      if (!visibleBundles().some((candidate) => candidate.id === bundle.id)) return false;
      if (!state.search) return true;
      const haystack = [step.title, step.description, step.promptBody, bundle.title, ...bundle.tags]
        .join(" ")
        .toLowerCase();
      return haystack.includes(state.search.toLowerCase());
    });
}

function filteredRecentRenders(): RenderHistoryItem[] {
  return (state.snapshot?.recentRenders ?? []).filter((item) => {
    const bundle = item.bundleId ? bundleById(item.bundleId) : null;
    if (bundle && !visibleBundles().some((candidate) => candidate.id === bundle.id)) {
      return false;
    }
    if (!state.search) return true;
    const haystack = [item.bundleTitle, item.stepTitle, item.renderedBody, ...Object.values(item.variables)]
      .filter(Boolean)
      .join(" ")
      .toLowerCase();
    return haystack.includes(state.search.toLowerCase());
  });
}

function currentBundle(): TemplateBundle | null {
  return state.selectedBundleId ? bundleById(state.selectedBundleId) : visibleBundles()[0] ?? null;
}

function currentStep(): TemplateStep | null {
  if (!state.selectedStepId) return selectedBundleSteps()[0] ?? null;
  return stepById(state.selectedStepId);
}

function currentProfile(): TemplateProfile | null {
  return state.selectedProfileId ? profileById(state.selectedProfileId) : null;
}

function selectedBundleSteps(): TemplateStep[] {
  const bundle = currentBundle();
  return bundle ? stepsForBundle(bundle.id) : [];
}

function bundleById(bundleId: string): TemplateBundle | null {
  return state.snapshot?.bundles.find((bundle) => bundle.id === bundleId) ?? null;
}

function stepById(stepId: string): TemplateStep | null {
  return state.snapshot?.steps.find((step) => step.id === stepId) ?? null;
}

function profileById(profileId: string): TemplateProfile | null {
  return state.snapshot?.profiles.find((profile) => profile.id === profileId) ?? null;
}

function stepsForBundle(bundleId: string): TemplateStep[] {
  return (state.snapshot?.steps ?? []).filter((step) => step.bundleId === bundleId);
}

function variablesForStep(stepId: string): TemplateVariable[] {
  return (state.snapshot?.variables ?? []).filter((variable) => variable.stepId === stepId);
}

function nextStepSummary(step: TemplateStep): string {
  if (!step.nextSteps.length) {
    return "Next: complete";
  }
  const titles = step.nextSteps
    .map((nextStepId) => stepById(nextStepId)?.title)
    .filter((value): value is string => Boolean(value));
  return titles.length ? `Next: ${titles.join(" · ")}` : "Next: linked step";
}

function renderVariablesSummary(values: Record<string, string>): string {
  const entries = Object.entries(values).filter(([, value]) => value.trim().length > 0).slice(0, 3);
  if (!entries.length) {
    return "No stored variables";
  }
  return entries.map(([key, value]) => `${key}: ${value}`).join(" · ");
}

function collectProfileDefaults(): Record<string, string> {
  const defaults: Record<string, string> = {};
  for (const key of PROFILE_DEFAULT_KEYS) {
    const input = refs.detailContent.querySelector<HTMLInputElement>(`[data-profile-default-key="${key}"]`);
    if (!input) continue;
    defaults[key] = input.value.trim();
  }
  return defaults;
}

function splitTags(raw: string): string[] {
  return raw
    .split(",")
    .map((item) => item.trim())
    .filter(Boolean);
}

function valueFromDetail<T extends HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement>(id: string): string {
  const element = refs.detailContent.querySelector<T>(`#${id}`);
  if (!element) {
    throw new Error(`Missing detail field #${id}`);
  }
  return element.value.trim();
}

function valueOf(container: ParentNode, selector: string): string {
  const element = container.querySelector<HTMLInputElement | HTMLTextAreaElement>(selector);
  return element?.value.trim() ?? "";
}

function badge(text: string, tone: "brand" | "accent" | "muted" | "ghost"): string {
  return `<span class="pill pill--${tone}">${escapeHtml(text)}</span>`;
}

function emptyState(title: string, body: string): string {
  return `<div class="empty-state"><strong>${escapeHtml(title)}</strong><p>${escapeHtml(body)}</p></div>`;
}

function setStatus(message: string, isError = false): void {
  state.status = message;
  refs.statusText.textContent = message;
  refs.statusText.dataset.tone = isError ? "error" : "info";
}

function formatDate(raw: string): string {
  const date = new Date(raw);
  if (Number.isNaN(date.getTime())) return raw;
  return date.toLocaleString(undefined, {
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}

function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Unknown error";
}

function escapeHtml(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

function byId<T extends HTMLElement>(id: string): T {
  const element = document.getElementById(id);
  if (!element) {
    throw new Error(`Missing element #${id}`);
  }
  return element as T;
}
