import { invoke } from "@tauri-apps/api/core";

type WorkspaceTab = "recent" | "category-prompts" | "workflow-bundles";
type PageId = "workspace" | "workflow-detail" | "workflow-editor" | "settings";
type SettingsSection = "categories" | "profiles" | "app";
type StatusTone = "info" | "success" | "warning" | "error";
type PromptSource = "built_in" | "user_saved";
type TemplateSource = "built_in" | "user";
type BundleKind = "official" | "personal_example" | "user";
type VariableKind = "text" | "textarea" | "path" | "enum" | "boolean";
type CustomWorkflowStatus = "draft" | "saved";
type CustomStepKind = "main" | "branch" | "closure";

type Category = {
  id: string;
  slug: string;
  name: string;
  sortOrder: number;
  source: string;
  isDeletable: boolean;
  createdAt: string;
  updatedAt: string;
};

type Prompt = {
  id: string;
  title: string;
  body: string;
  bodyNormalized: string;
  contentHash: string;
  categoryId: string;
  categoryName: string;
  tags: string[];
  favorite: boolean;
  source: PromptSource;
  sourcePromptId?: string | null;
  isHidden: boolean;
  usageCount: number;
  duplicateHits: number;
  createdAt: string;
  updatedAt: string;
  lastCopiedAt?: string | null;
};

type AppSettings = {
  pickerHotkey: string;
  saveHotkey: string;
  defaultCategoryId: string;
  builtInSeedVersion: string;
  workflowSeedVersion: string;
};

type AppCapabilities = {
  autoPasteSupported: boolean;
  cloudSyncEnabled: boolean;
  llmExecutionEnabled: boolean;
  mcpExposureEnabled: boolean;
};

type ClipboardHistoryItem = {
  id: string;
  title: string;
  body: string;
  bodyNormalized: string;
  contentHash: string;
  seenCount: number;
  createdAt: string;
  updatedAt: string;
  lastSeenAt: string;
};

type LibrarySnapshot = {
  recentHistory: ClipboardHistoryItem[];
  prompts: Prompt[];
  categories: Category[];
  settings: AppSettings;
  capabilities: AppCapabilities;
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
  capabilities: AppCapabilities;
};

type CopyRenderedStepOutcome = {
  preview: RenderPreview;
  historyItem: RenderHistoryItem;
  clipboardText: string;
};

type PromptDraft = {
  mode: "create" | "edit";
  id: string | null;
  title: string;
  body: string;
  categoryId: string;
  tagsText: string;
  favorite: boolean;
  source: PromptSource | "new";
};

type SettingsDraft = {
  pickerHotkey: string;
  saveHotkey: string;
  defaultCategoryId: string;
};

type ProfileDraft = {
  id: string | null;
  title: string;
  scope: "global" | "project";
  repoPath: string;
  defaults: Record<string, string>;
};

type CustomWorkflowStep = {
  id: string;
  sourcePromptId: string | null;
  sourceBundleId: string | null;
  sourceStepId: string | null;
  title: string;
  description: string;
  body: string;
  branchType: CustomStepKind;
  branchParentId: string | null;
  branchLabel: string;
  order: number;
  categoryId: string | null;
  categoryName: string;
  tags: string[];
  triggerLabel: string;
  copyLabel: string;
};

type CustomWorkflow = {
  id: string;
  title: string;
  description: string;
  status: CustomWorkflowStatus;
  entryStepId: string | null;
  createdAt: string;
  updatedAt: string;
  steps: CustomWorkflowStep[];
};

type WorkflowEditorState = {
  workflowId: string | null;
  title: string;
  description: string;
  entryStepId: string | null;
  sourceCategoryId: string | null;
  selectedStepId: string | null;
  replaceStepId: string | null;
  steps: CustomWorkflowStep[];
  statusOnSave: CustomWorkflowStatus;
  dirty: boolean;
};

type CustomRecentItem = {
  id: string;
  workflowId: string;
  workflowTitle: string;
  stepId: string;
  stepTitle: string;
  body: string;
  copiedAt: string;
  branchLabel: string;
};

type ModalState =
  | { kind: "help" }
  | { kind: "fill-prompt"; promptId: string }
  | { kind: "fill-backend-step"; bundleId: string; stepId: string }
  | { kind: "fill-custom-step"; workflowId: string; stepId: string }
  | {
      kind: "import-skill";
      sourceCategoryId: string | null;
      targetMode: "existing" | "new";
      targetCategoryId: string | null;
      newCategoryName: string;
      createWorkflowAfterImport: boolean;
      pending: boolean;
    }
  | {
      kind: "join-existing-workflow";
      promptIds: string[];
      workflowId: string | null;
    }
  | {
      kind: "prompt-editor";
      draft: PromptDraft;
    };

type StatusState = {
  tone: StatusTone;
  message: string;
};

type AppState = {
  library: LibrarySnapshot | null;
  workflowSnapshot: WorkflowWorkspaceSnapshot | null;
  customWorkflows: CustomWorkflow[];
  customRecentHistory: CustomRecentItem[];
  page: PageId;
  workspaceTab: WorkspaceTab;
  lastWorkspaceTab: WorkspaceTab;
  settingsSection: SettingsSection;
  search: string;
  selectedCategoryId: string | null;
  selectedPromptId: string | null;
  selectedPromptIds: string[];
  selectedWorkflowKey: string | null;
  selectedWorkflowStepId: string | null;
  selectedRecentKey: string | null;
  selectedProfileId: string | null;
  status: StatusState;
  modal: ModalState | null;
  editor: WorkflowEditorState | null;
  profileDraft: ProfileDraft | null;
  settingsDraft: SettingsDraft | null;
  categoryDraftName: string;
  backendFormValues: Record<string, Record<string, string>>;
  backendPreviewCache: Record<string, RenderPreview | null>;
};

type WorkflowCard = {
  key: string;
  source: "backend" | "custom";
  title: string;
  description: string;
  stepCount: number;
  updatedAt: string;
  tags: string[];
  badgeLabel: string;
  badgeTone: "brand" | "accent" | "muted" | "ghost";
  isDraft: boolean;
};

type RecentListItem =
  | {
      key: string;
      source: "clipboard";
      title: string;
      subtitle: string;
      body: string;
      timestamp: string;
      raw: ClipboardHistoryItem;
    }
  | {
      key: string;
      source: "backend-workflow";
      title: string;
      subtitle: string;
      body: string;
      timestamp: string;
      raw: RenderHistoryItem;
    }
  | {
      key: string;
      source: "custom-workflow";
      title: string;
      subtitle: string;
      body: string;
      timestamp: string;
      raw: CustomRecentItem;
    };

const PROFILE_KEYS = [
  "repo_path",
  "branch_name",
  "docs_root",
  "prd_path",
  "version",
  "feature_name",
  "service_name",
  "ticket_id",
] as const;

const STORAGE_KEYS = {
  customWorkflows: "mac-ai-agent-clipboard:v0.2.1:custom-workflows",
  customRecentHistory: "mac-ai-agent-clipboard:v0.2.1:custom-recent-history",
} as const;

const WORKSPACE_TABS: Array<{ id: WorkspaceTab; label: string; summary: string }> = [
  { id: "recent", label: "最近使用", summary: "快速回放最近复制的提示词与 workflow step。" },
  { id: "category-prompts", label: "分类提示词", summary: "把完整 prompt 作为素材资产管理，并可直接复制。" },
  { id: "workflow-bundles", label: "提示词工作流", summary: "把多个提示词组织成闭环流程，再进入详情与填写。" },
];

const SETTINGS_SECTIONS: Array<{ id: SettingsSection; label: string }> = [
  { id: "categories", label: "分类管理" },
  { id: "profiles", label: "Profile 管理" },
  { id: "app", label: "基础设置" },
];

const root = document.querySelector<HTMLDivElement>("#app");
if (!root) {
  throw new Error("Missing #app root");
}
const appRoot = root;

const state: AppState = {
  library: null,
  workflowSnapshot: null,
  customWorkflows: loadCustomWorkflows(),
  customRecentHistory: loadCustomRecentHistory(),
  page: "workspace",
  workspaceTab: "recent",
  lastWorkspaceTab: "recent",
  settingsSection: "categories",
  search: "",
  selectedCategoryId: null,
  selectedPromptId: null,
  selectedPromptIds: [],
  selectedWorkflowKey: null,
  selectedWorkflowStepId: null,
  selectedRecentKey: null,
  selectedProfileId: null,
  status: { tone: "info", message: "正在加载 v0.2.1 工作台…" },
  modal: null,
  editor: null,
  profileDraft: null,
  settingsDraft: null,
  categoryDraftName: "",
  backendFormValues: {},
  backendPreviewCache: {},
};

let backendPreviewTimer: number | null = null;

void boot();

async function boot(): Promise<void> {
  wireEvents();
  await refreshSnapshots(false);
}

function wireEvents(): void {
  document.addEventListener("click", (event) => {
    const target = (event.target as HTMLElement).closest<HTMLElement>("[data-action]");
    if (!target) return;
    const action = target.dataset.action ?? "";
    void handleAction(action, target.dataset);
  });

  document.addEventListener("input", (event) => {
    const target = event.target;
    if (!(target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement || target instanceof HTMLSelectElement)) {
      return;
    }
    handleInput(target);
  });

  document.addEventListener("change", (event) => {
    const target = event.target;
    if (!(target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement || target instanceof HTMLSelectElement)) {
      return;
    }
    handleChange(target);
  });
}

async function refreshSnapshots(showToast: boolean): Promise<void> {
  try {
    if (showToast) {
      setStatus("正在刷新本地数据…");
    }
    const [library, workflowSnapshot] = await Promise.all([
      invoke<LibrarySnapshot>("load_library_snapshot"),
      invoke<WorkflowWorkspaceSnapshot>("load_workflow_snapshot"),
    ]);
    state.library = library;
    state.workflowSnapshot = workflowSnapshot;
    hydrateDraftsFromSnapshots();
    ensureSelections();
    render();
    if (showToast) {
      setStatus("本地数据已刷新。", "success");
    }
    void ensureCurrentBackendPreview();
  } catch (error) {
    setStatus(errorMessage(error), "error");
    render();
  }
}

function hydrateDraftsFromSnapshots(): void {
  const settings = state.library?.settings;
  if (settings && !state.settingsDraft) {
    state.settingsDraft = {
      pickerHotkey: settings.pickerHotkey,
      saveHotkey: settings.saveHotkey,
      defaultCategoryId: settings.defaultCategoryId,
    };
  }
  if (!state.selectedProfileId) {
    state.selectedProfileId = state.workflowSnapshot?.profiles[0]?.id ?? null;
  }
  if (!state.profileDraft && state.workflowSnapshot?.profiles.length) {
    state.profileDraft = draftFromProfile(state.workflowSnapshot.profiles[0]);
  }
}

function ensureSelections(): void {
  const categories = sortedCategories();
  if (!state.selectedCategoryId || !categories.some((category) => category.id === state.selectedCategoryId)) {
    state.selectedCategoryId = categories[0]?.id ?? null;
  }

  const prompts = visiblePrompts();
  if (!state.selectedPromptId || !prompts.some((prompt) => prompt.id === state.selectedPromptId)) {
    state.selectedPromptId = prompts[0]?.id ?? null;
  }
  state.selectedPromptIds = state.selectedPromptIds.filter((promptId) => promptExists(promptId));

  const workflows = visibleWorkflowCards();
  if (!state.selectedWorkflowKey || !workflows.some((workflow) => workflow.key === state.selectedWorkflowKey)) {
    state.selectedWorkflowKey = workflows[0]?.key ?? null;
  }

  const steps = currentWorkflowSteps();
  if (!state.selectedWorkflowStepId || !steps.some((step) => step.id === state.selectedWorkflowStepId)) {
    state.selectedWorkflowStepId = steps[0]?.id ?? null;
  }

  const recent = visibleRecentItems();
  if (!state.selectedRecentKey || !recent.some((item) => item.key === state.selectedRecentKey)) {
    state.selectedRecentKey = recent[0]?.key ?? null;
  }

  if (state.selectedProfileId && !profileExists(state.selectedProfileId)) {
    state.selectedProfileId = state.workflowSnapshot?.profiles[0]?.id ?? null;
  }
  if (state.profileDraft?.id && !profileExists(state.profileDraft.id)) {
    state.profileDraft = state.workflowSnapshot?.profiles[0]
      ? draftFromProfile(state.workflowSnapshot.profiles[0])
      : emptyProfileDraft();
  }

  if (state.page === "workflow-detail" && !state.selectedWorkflowKey) {
    state.page = "workspace";
    state.workspaceTab = "workflow-bundles";
  }
}

function render(): void {
  appRoot.innerHTML = `
    <div class="shell">
      ${renderHeader()}
      <main class="main-shell">
        ${renderPage()}
      </main>
      ${renderStatusBar()}
      ${renderModal()}
    </div>
  `;
}

function renderHeader(): string {
  return `
    <header class="app-header">
      <div>
        <p class="eyebrow">v0.2.1 中文优先工作台</p>
        <h1>AI 工作流提示词剪贴板</h1>
        <p class="subtitle">保留最近使用 + 分类提示词路径，并把 workflow 作为新的组织层引入。</p>
      </div>
      <div class="header-actions">
        <label class="search-shell">
          <span>搜索</span>
          <input type="search" placeholder="搜索提示词、workflow、标签或分类" value="${escapeHtml(state.search)}" data-input="search" />
        </label>
        <button type="button" class="secondary" data-action="open-settings">设置</button>
        <button type="button" class="secondary" data-action="open-help">帮助</button>
        <button type="button" class="secondary" data-action="refresh">刷新</button>
      </div>
    </header>
  `;
}

function renderPage(): string {
  switch (state.page) {
    case "workflow-detail":
      return renderWorkflowDetailPage();
    case "workflow-editor":
      return renderWorkflowEditorPage();
    case "settings":
      return renderSettingsPage();
    default:
      return renderWorkspacePage();
  }
}

function renderWorkspacePage(): string {
  return `
    <section class="workspace-layout">
      <aside class="workspace-sidebar card">
        <div class="sidebar-block">
          <p class="eyebrow">当前 Profile</p>
          <strong>${escapeHtml(currentProfile()?.title ?? "未选择 Profile")}</strong>
          <p class="muted">${escapeHtml(currentProfile()?.repoPath || "可在设置中维护 repo_path / branch / docs_root 等默认值。")}</p>
        </div>
        <div class="sidebar-block">
          <p class="eyebrow">工作台入口</p>
          <div class="tab-summary-list">
            ${WORKSPACE_TABS.map((tab) => `
              <button type="button" class="nav-chip${state.workspaceTab === tab.id ? " is-active" : ""}" data-action="switch-tab" data-tab="${tab.id}">
                <span>${escapeHtml(tab.label)}</span>
                <small>${escapeHtml(tab.summary)}</small>
              </button>
            `).join("")}
          </div>
        </div>
        <div class="sidebar-block sidebar-note">
          <p class="eyebrow">内容边界</p>
          <strong>官方建议 Pack 保持通用。</strong>
          <p class="muted">Beacon / OMX / OMC / rolo-dev 只作为个人示例 Pack 或 Skill 提示词来源展示，不作为官方唯一中心。</p>
        </div>
      </aside>

      <section class="workspace-content">
        <div class="tab-strip card">
          ${WORKSPACE_TABS.map((tab) => `
            <button type="button" class="tab-button${state.workspaceTab === tab.id ? " is-active" : ""}" data-action="switch-tab" data-tab="${tab.id}">
              ${escapeHtml(tab.label)}
            </button>
          `).join("")}
        </div>
        <div class="workspace-grid">
          ${renderWorkspaceColumns()}
        </div>
      </section>
    </section>
  `;
}

function renderWorkspaceColumns(): string {
  switch (state.workspaceTab) {
    case "category-prompts":
      return renderCategoryPromptWorkspace();
    case "workflow-bundles":
      return renderWorkflowWorkspace();
    default:
      return renderRecentWorkspace();
  }
}

function renderRecentWorkspace(): string {
  const items = visibleRecentItems();
  const selected = currentRecentItem();
  return `
    <div class="three-col-grid">
      <section class="card list-card-shell">
        <div class="section-header">
          <div>
            <p class="eyebrow">最近使用</p>
            <h2>复制/使用记录</h2>
          </div>
          <span class="pill muted">${items.length} 条</span>
        </div>
        <div class="stack-list">
          ${items.length ? items.map(renderRecentRow).join("") : renderEmpty("还没有最近使用记录", "复制任意完整提示词或 workflow step 后，这里会自动出现记录。")}
        </div>
      </section>

      <section class="card detail-shell detail-shell--wide">
        ${selected ? renderRecentDetail(selected) : renderEmpty("选择一条记录", "最近使用 Tab 会展示最近复制的完整提示词、workflow step 与自定义 workflow 使用记录。")}
      </section>
    </div>
  `;
}

function renderCategoryPromptWorkspace(): string {
  const categories = sortedCategories();
  const prompts = visiblePrompts();
  const selected = currentPrompt();
  const checkedCount = state.selectedPromptIds.length;
  return `
    <div class="three-col-grid">
      <section class="card list-card-shell sidebar-list-shell">
        <div class="section-header">
          <div>
            <p class="eyebrow">分类提示词</p>
            <h2>分类</h2>
          </div>
          <button type="button" class="secondary" data-action="open-settings" data-section="categories">管理分类</button>
        </div>
        <div class="stack-list">
          ${categories.length ? categories.map((category) => renderCategoryRow(category)).join("") : renderEmpty("当前没有分类", "先在设置页新增一个分类，或导入一组 Skill 提示词。")}
        </div>
        <div class="inline-actions compact-top-gap">
          <input type="text" placeholder="新增分类名称" value="${escapeHtml(state.categoryDraftName)}" data-input="category-draft-name" />
          <button type="button" data-action="create-category">新增分类</button>
        </div>
      </section>

      <section class="card list-card-shell">
        <div class="section-header">
          <div>
            <p class="eyebrow">完整提示词资产</p>
            <h2>${escapeHtml(currentCategory()?.name ?? "分类提示词")}</h2>
          </div>
          <div class="inline-actions">
            <button type="button" class="secondary" data-action="open-import-skill">导入 Skill 提示词</button>
            <button type="button" class="secondary" data-action="open-prompt-editor">新建提示词</button>
          </div>
        </div>
        ${checkedCount ? `
          <div class="batch-bar">
            <span>已勾选 ${checkedCount} 条</span>
            <div class="inline-actions">
              <button type="button" class="secondary" data-action="clear-prompt-selection">取消选择</button>
              <button type="button" data-action="start-workflow-from-selected">创建工作流</button>
              <button type="button" class="secondary" data-action="join-existing-workflow">加入已有 workflow</button>
            </div>
          </div>
        ` : ""}
        <div class="stack-list">
          ${prompts.length ? prompts.map(renderPromptRow).join("") : renderEmpty("当前分类下还没有提示词", "可以直接新建提示词，或导入一组 Skill 提示词作为素材库。")}
        </div>
      </section>

      <section class="card detail-shell detail-shell--wide">
        ${selected ? renderPromptDetail(selected) : renderEmpty("选择一条完整提示词", "这里会显示完整 prompt 正文，并保留复制完整提示词作为主动作。")}
      </section>
    </div>
  `;
}

function renderWorkflowWorkspace(): string {
  const workflows = visibleWorkflowCards();
  const selected = currentWorkflowCard();
  return `
    <div class="three-col-grid">
      <section class="card list-card-shell">
        <div class="section-header">
          <div>
            <p class="eyebrow">提示词工作流</p>
            <h2>workflow 列表</h2>
          </div>
          <div class="inline-actions">
            <button type="button" class="secondary" data-action="open-import-skill" data-create-workflow="true">从 Skill 提示词创建</button>
            <button type="button" data-action="start-empty-workflow-editor">新建工作流</button>
          </div>
        </div>
        <div class="stack-list">
          ${workflows.length ? workflows.map(renderWorkflowRow).join("") : renderEmpty("还没有 workflow", "可以从分类提示词批量勾选生成初稿，也可以直接新建一个工作流。")}
        </div>
      </section>

      <section class="card detail-shell detail-shell--wide">
        ${selected ? renderWorkflowWorkspaceDetail(selected) : renderEmpty("选择一个 workflow", "这里会先展示 workflow 的摘要、来源边界和进入详情页的入口。")}
      </section>
    </div>
  `;
}

function renderWorkflowDetailPage(): string {
  const workflowCard = currentWorkflowCard();
  if (!workflowCard) {
    return renderSinglePage(renderBackHeader("工作流详情", "当前 workflow 不存在或已被移除。"), renderEmpty("没有可展示的 workflow", "返回工作台后重新选择一个 workflow。"));
  }

  const steps = currentWorkflowSteps();
  const currentStep = currentWorkflowStep();
  const preview = currentPreviewText();
  return renderSinglePage(
    renderBackHeader(
      workflowCard.title,
      workflowCard.source === "custom" ? (workflowCard.isDraft ? "草稿 workflow，可继续编辑后正式保存。" : "我的 workflow，支持继续编辑与复用。") : "官方/示例 workflow 只读展示，可直接填写变量并复制。",
      workflowCard.source === "custom"
        ? `<button type="button" data-action="edit-current-workflow">编辑工作流</button>`
        : `<button type="button" class="secondary" data-action="start-workflow-editor-from-current">基于此创建我的工作流</button>`
    ),
    `
      <section class="detail-page-grid">
        <aside class="card structure-shell">
          <div class="section-header">
            <div>
              <p class="eyebrow">Workflow 结构</p>
              <h2>Step Rail</h2>
            </div>
            <span class="pill ${workflowCard.badgeTone}">${escapeHtml(workflowCard.badgeLabel)}</span>
          </div>
          ${steps.length ? `
            <div class="step-rail">
              ${steps.map(renderStepRailButton).join("")}
            </div>
            <div class="mini-map">
              <p class="eyebrow">Workflow 小地图</p>
              ${renderMiniMap(steps)}
            </div>
          ` : renderEmpty("workflow 还没有步骤", "请返回编辑页补充步骤，或直接从分类提示词快速生成。")}
        </aside>
        <section class="card detail-shell detail-shell--wide">
          ${currentStep ? renderWorkflowStepDetail(currentStep, preview) : renderEmpty("选择一个步骤", "点击左侧 Step Rail 查看当前步骤、上一/下一步与最终预览。")}
        </section>
      </section>
    `,
  );
}

function renderWorkflowEditorPage(): string {
  const editor = state.editor;
  if (!editor) {
    return renderSinglePage(renderBackHeader("工作流编辑页", "当前没有可编辑的 workflow 草稿。"), renderEmpty("请从工作台重新进入", "可以从分类提示词勾选多条生成初稿，或直接新建一个空 workflow。"));
  }
  const libraryPrompts = editorVisiblePrompts(editor.sourceCategoryId);
  const selectedStep = editorCurrentStep();
  return renderSinglePage(
    renderBackHeader(
      editor.title || "新建工作流",
      "从分类提示词中挑步骤、组织顺序、设置主线/支线，再保存为草稿或正式 workflow。",
      `<div class="inline-actions">
        <button type="button" class="secondary" data-action="save-editor-draft">保存草稿</button>
        <button type="button" data-action="save-editor-workflow">保存工作流</button>
      </div>`,
      "back-from-editor"
    ),
    `
      <section class="editor-grid">
        <aside class="card list-card-shell">
          <div class="section-header">
            <div>
              <p class="eyebrow">分类提示词素材库</p>
              <h2>${escapeHtml(editorCurrentCategory()?.name ?? "选择分类")}</h2>
            </div>
            <button type="button" class="secondary" data-action="open-import-skill">导入 Skill</button>
          </div>
          <div class="chip-row">
            ${sortedCategories().map((category) => `
              <button type="button" class="chip${editor.sourceCategoryId === category.id ? " is-active" : ""}" data-action="select-editor-category" data-category-id="${category.id}">
                ${escapeHtml(category.name)}
              </button>
            `).join("")}
          </div>
          <div class="stack-list compact-top-gap">
            ${libraryPrompts.length ? libraryPrompts.map((prompt) => renderEditorPromptRow(prompt, editor.replaceStepId)).join("") : renderEmpty("当前分类没有提示词", "可以先导入一组 Skill 提示词，或者切换到其他分类。")}
          </div>
        </aside>

        <section class="card detail-shell detail-shell--wide">
          <div class="section-header">
            <div>
              <p class="eyebrow">workflow 编排区</p>
              <h2>步骤结构</h2>
            </div>
            <span class="pill muted">${editor.steps.length} 步</span>
          </div>
          <div class="editor-step-list">
            ${editor.steps.length ? editorOrderedSteps().map(renderEditorStepRow).join("") : renderEmpty("先加入至少一个步骤", "所有新步骤默认进入主线末尾，可再改成支线或收口。")}
          </div>
          ${selectedStep ? renderEditorInspector(selectedStep) : ""}
        </section>

        <aside class="card detail-shell">
          <div class="section-header">
            <div>
              <p class="eyebrow">workflow 配置区</p>
              <h2>基础信息</h2>
            </div>
            <span class="pill ${editor.dirty ? "accent" : "muted"}">${editor.dirty ? "未保存" : "已同步"}</span>
          </div>
          <div class="form-stack">
            <label>
              <span>标题</span>
              <input type="text" value="${escapeHtml(editor.title)}" data-input="editor-title" />
            </label>
            <label>
              <span>简介</span>
              <textarea rows="4" data-input="editor-description">${escapeHtml(editor.description)}</textarea>
            </label>
            <label>
              <span>默认入口步骤</span>
              <select data-input="editor-entry-step">
                <option value="">自动选择第一步</option>
                ${editorOrderedSteps().map((step) => `<option value="${step.id}" ${editor.entryStepId === step.id ? "selected" : ""}>${escapeHtml(step.title)}</option>`).join("")}
              </select>
            </label>
          </div>
          <div class="info-callout compact-top-gap">
            <strong>最小实现规则</strong>
            <p>优先支持：从分类提示词生成初稿、上移/下移、设为支线、删除步骤、保存草稿/保存 workflow。</p>
          </div>
        </aside>
      </section>
    `,
  );
}

function renderSettingsPage(): string {
  const section = state.settingsSection;
  return renderSinglePage(
    renderBackHeader("设置与分类", "把分类、Profile 与基础设置拆开管理，避免和 workflow 结构混在一起。", `<button type="button" data-action="save-settings-page">保存修改</button>`, "back-from-settings"),
    `
      <section class="settings-grid">
        <aside class="card list-card-shell">
          <div class="section-header">
            <div>
              <p class="eyebrow">二级导航</p>
              <h2>设置模块</h2>
            </div>
          </div>
          <div class="stack-list">
            ${SETTINGS_SECTIONS.map((item) => `
              <button type="button" class="nav-chip${item.id === section ? " is-active" : ""}" data-action="switch-settings-section" data-section="${item.id}">
                <span>${escapeHtml(item.label)}</span>
              </button>
            `).join("")}
          </div>
        </aside>
        <section class="card detail-shell detail-shell--wide">
          ${renderSettingsSection()}
        </section>
      </section>
    `,
  );
}

function renderSettingsSection(): string {
  switch (state.settingsSection) {
    case "profiles":
      return renderProfilesSection();
    case "app":
      return renderAppSettingsSection();
    default:
      return renderCategoriesSection();
  }
}

function renderCategoriesSection(): string {
  const categories = sortedCategories();
  return `
    <div class="section-header">
      <div>
        <p class="eyebrow">分类管理</p>
        <h2>分类用于保存完整提示词</h2>
      </div>
      <span class="pill muted">${categories.length} 个分类</span>
    </div>
    <div class="settings-split">
      <div class="stack-list">
        ${categories.map((category) => `
          <article class="list-row">
            <div>
              <strong>${escapeHtml(category.name)}</strong>
              <p class="muted">${escapeHtml(category.slug)} · ${category.isDeletable ? "可删除" : "系统分类"}</p>
            </div>
            ${category.isDeletable ? `<button type="button" class="secondary danger" data-action="delete-category" data-category-id="${category.id}">删除</button>` : `<span class="pill muted">系统</span>`}
          </article>
        `).join("")}
      </div>
      <aside class="info-panel">
        <strong>说明</strong>
        <p>分类承载的是完整 prompt 资产，不等于 workflow 结构；workflow 只是从分类提示词中选择步骤后形成的组织层。</p>
        <div class="inline-actions compact-top-gap">
          <input type="text" placeholder="新增分类名称" value="${escapeHtml(state.categoryDraftName)}" data-input="category-draft-name" />
          <button type="button" data-action="create-category">新增分类</button>
        </div>
      </aside>
    </div>
  `;
}

function renderProfilesSection(): string {
  const profiles = state.workflowSnapshot?.profiles ?? [];
  const draft = state.profileDraft ?? emptyProfileDraft();
  return `
    <div class="section-header">
      <div>
        <p class="eyebrow">Profile 管理</p>
        <h2>Profile 只负责预填默认值</h2>
      </div>
      <div class="inline-actions">
        <button type="button" class="secondary" data-action="new-profile">新建 Profile</button>
        <button type="button" data-action="save-profile">保存 Profile</button>
      </div>
    </div>
    <div class="settings-split">
      <div class="stack-list">
        ${profiles.length ? profiles.map((profile) => `
          <button type="button" class="list-row button-row${profile.id === draft.id ? " is-selected" : ""}" data-action="select-profile" data-profile-id="${profile.id}">
            <div>
              <strong>${escapeHtml(profile.title)}</strong>
              <p class="muted">${escapeHtml(profile.scope)}${profile.id === state.selectedProfileId ? " · 当前使用中" : ""}</p>
            </div>
            ${profile.id === state.selectedProfileId ? `<span class="pill brand">当前</span>` : ""}
          </button>
        `).join("") : renderEmpty("暂无 Profile", "新建一个 Profile，用于预填 repo_path、branch_name、docs_root 等高频变量。")}
      </div>
      <div class="form-stack">
        <label>
          <span>Profile 名称</span>
          <input type="text" value="${escapeHtml(draft.title)}" data-input="profile-title" />
        </label>
        <label>
          <span>作用域</span>
          <select data-input="profile-scope">
            <option value="global" ${draft.scope === "global" ? "selected" : ""}>global</option>
            <option value="project" ${draft.scope === "project" ? "selected" : ""}>project</option>
          </select>
        </label>
        <label>
          <span>repo_path</span>
          <input type="text" value="${escapeHtml(draft.repoPath)}" data-input="profile-repo-path" />
        </label>
        <div class="field-grid two-col">
          ${PROFILE_KEYS.map((key) => `
            <label>
              <span>${escapeHtml(key)}</span>
              <input type="text" value="${escapeHtml(draft.defaults[key] ?? "")}" data-input="profile-default" data-key="${key}" />
            </label>
          `).join("")}
        </div>
      </div>
    </div>
  `;
}

function renderAppSettingsSection(): string {
  const draft = state.settingsDraft ?? emptySettingsDraft();
  return `
    <div class="section-header">
      <div>
        <p class="eyebrow">基础设置</p>
        <h2>这里只影响应用行为，不会修改 workflow 内容</h2>
      </div>
      <button type="button" data-action="save-app-settings">保存设置</button>
    </div>
    <div class="settings-split">
      <div class="form-stack">
        <label>
          <span>picker hotkey</span>
          <input type="text" value="${escapeHtml(draft.pickerHotkey)}" data-input="setting-picker-hotkey" />
        </label>
        <label>
          <span>save hotkey</span>
          <input type="text" value="${escapeHtml(draft.saveHotkey)}" data-input="setting-save-hotkey" />
        </label>
        <label>
          <span>默认分类</span>
          <select data-input="setting-default-category">
            ${sortedCategories().map((category) => `<option value="${category.id}" ${draft.defaultCategoryId === category.id ? "selected" : ""}>${escapeHtml(category.name)}</option>`).join("")}
          </select>
        </label>
      </div>
      <aside class="info-panel">
        <strong>边界说明</strong>
        <p>本应用是本地优先的提示词工作台：负责分类、workflow、填写与复制，不负责执行 shell、调用 LLM 或云端协作。</p>
      </aside>
    </div>
  `;
}

function renderStatusBar(): string {
  return `<footer class="status-bar status-bar--${state.status.tone}"><span>${escapeHtml(state.status.message)}</span></footer>`;
}

function renderModal(): string {
  const modal = state.modal;
  if (!modal) return "";
  switch (modal.kind) {
    case "help":
      return renderOverlay("帮助", `
        <div class="help-grid">
          <div class="info-callout">
            <strong>最近使用</strong>
            <p>快速回放最近复制的完整提示词、workflow step，以及自定义 workflow 的使用记录。</p>
          </div>
          <div class="info-callout">
            <strong>分类提示词</strong>
            <p>这里保存完整 prompt 资产，可直接复制，也可勾选多条后快速创建 workflow。</p>
          </div>
          <div class="info-callout">
            <strong>提示词工作流</strong>
            <p>workflow 是组织层，不替代分类。你可以从分类提示词中挑步骤，形成主线/支线闭环。</p>
          </div>
        </div>
      `);
    case "fill-prompt": {
      const prompt = promptById(modal.promptId);
      if (!prompt) return "";
      return renderOverlay("完整提示词预览", `
        <div class="modal-stack">
          <div>
            <p class="eyebrow">${escapeHtml(prompt.categoryName)}</p>
            <h3>${escapeHtml(prompt.title)}</h3>
          </div>
          <pre class="preview-surface">${escapeHtml(prompt.body)}</pre>
          <div class="inline-actions align-end">
            <button type="button" class="secondary" data-action="close-modal">关闭</button>
            <button type="button" data-action="copy-prompt" data-prompt-id="${prompt.id}">复制完整提示词</button>
          </div>
        </div>
      `);
    }
    case "fill-backend-step": {
      const bundle = backendBundleById(modal.bundleId);
      const step = backendStepById(modal.stepId);
      if (!bundle || !step) return "";
      const variables = variablesForStep(step.id);
      const preview = state.backendPreviewCache[step.id];
      return renderOverlay("填写关键变量", `
        <div class="modal-stack">
          <div>
            <p class="eyebrow">${escapeHtml(bundle.title)} / ${escapeHtml(step.title)}</p>
            <h3>Fill Panel</h3>
            <p class="muted">${escapeHtml(step.description)}</p>
          </div>
          <div class="fill-grid">
            <div class="form-stack">
              ${variables.length ? variables.map((variable) => renderFillField(variable, currentBackendFieldValue(step.id, variable))).join("") : `<div class="empty-inline"><strong>当前步骤没有变量。</strong><p>可直接查看预览并复制。</p></div>`}
            </div>
            <div class="preview-column">
              ${renderPreviewPanel(preview ?? null)}
            </div>
          </div>
          <div class="inline-actions align-end">
            <button type="button" class="secondary" data-action="reset-backend-step" data-step-id="${step.id}">恢复默认值</button>
            <button type="button" class="secondary" data-action="close-modal">关闭</button>
            <button type="button" ${preview?.canCopy ? "" : "disabled"} data-action="copy-backend-step" data-step-id="${step.id}">复制最终文本</button>
          </div>
        </div>
      `);
    }
    case "fill-custom-step": {
      const workflow = customWorkflowById(modal.workflowId);
      const step = workflow?.steps.find((item) => item.id === modal.stepId);
      if (!workflow || !step) return "";
      return renderOverlay("填写关键变量", `
        <div class="modal-stack">
          <div>
            <p class="eyebrow">${escapeHtml(workflow.title)} / ${escapeHtml(step.title)}</p>
            <h3>Fill Panel</h3>
            <p class="muted">当前步骤采用引用完整提示词的 MVP 方案，因此无需额外变量填写。</p>
          </div>
          <pre class="preview-surface">${escapeHtml(step.body)}</pre>
          <div class="inline-actions align-end">
            <button type="button" class="secondary" data-action="close-modal">关闭</button>
            <button type="button" data-action="copy-custom-step" data-workflow-id="${workflow.id}" data-step-id="${step.id}">复制最终文本</button>
          </div>
        </div>
      `);
    }
    case "import-skill": {
      const sourcePrompts = importSourcePrompts(modal.sourceCategoryId);
      return renderOverlay("导入 Skill 提示词", `
        <div class="modal-stack">
          <div class="field-grid two-col">
            <label>
              <span>导入来源</span>
              <select data-input="import-source-category">
                <option value="">选择来源分类</option>
                ${importableSkillCategories().map((category) => `<option value="${category.id}" ${modal.sourceCategoryId === category.id ? "selected" : ""}>${escapeHtml(category.name)}</option>`).join("")}
              </select>
            </label>
            <label>
              <span>目标分类模式</span>
              <select data-input="import-target-mode">
                <option value="existing" ${modal.targetMode === "existing" ? "selected" : ""}>选择已有分类</option>
                <option value="new" ${modal.targetMode === "new" ? "selected" : ""}>新建分类</option>
              </select>
            </label>
            ${modal.targetMode === "existing" ? `
              <label>
                <span>目标分类</span>
                <select data-input="import-target-category">
                  <option value="">选择分类</option>
                  ${sortedCategories().map((category) => `<option value="${category.id}" ${modal.targetCategoryId === category.id ? "selected" : ""}>${escapeHtml(category.name)}</option>`).join("")}
                </select>
              </label>
            ` : `
              <label>
                <span>新分类名称</span>
                <input type="text" value="${escapeHtml(modal.newCategoryName)}" data-input="import-new-category" />
              </label>
            `}
            <label class="checkbox-row full-width">
              <input type="checkbox" ${modal.createWorkflowAfterImport ? "checked" : ""} data-input="import-create-workflow" />
              <span>导入后直接创建 workflow</span>
            </label>
          </div>
          <div>
            <p class="eyebrow">导入结果预览</p>
            <div class="stack-list compact-top-gap">
              ${sourcePrompts.length ? sourcePrompts.map((prompt) => `<article class="list-row"><div><strong>${escapeHtml(prompt.title)}</strong><p class="muted">${escapeHtml(prompt.tags.join(" / "))}</p></div></article>`).join("") : renderEmpty("请选择一个 Skill 分类", "当前仅提供已内置的 Skill 提示词集合（Beacon / OMX / OMC / Rolo Dev）作为 MVP 导入来源。")}
            </div>
          </div>
          <div class="inline-actions align-end">
            <button type="button" class="secondary" data-action="close-modal">取消</button>
            <button type="button" ${modal.pending ? "disabled" : ""} data-action="submit-import-skill">${modal.pending ? "导入中…" : "开始导入"}</button>
          </div>
        </div>
      `);
    }
    case "join-existing-workflow": {
      const candidates = state.customWorkflows.filter((workflow) => workflow.status !== "draft" || workflow.steps.length > 0);
      return renderOverlay("加入已有 workflow", `
        <div class="modal-stack">
          <p class="muted">把当前选择的 ${modal.promptIds.length} 条提示词追加到某个已有 workflow 的末尾。</p>
          <label>
            <span>选择 workflow</span>
            <select data-input="join-workflow-id">
              <option value="">选择一个 workflow</option>
              ${candidates.map((workflow) => `<option value="${workflow.id}" ${modal.workflowId === workflow.id ? "selected" : ""}>${escapeHtml(workflow.title)}${workflow.status === "draft" ? "（草稿）" : ""}</option>`).join("")}
            </select>
          </label>
          <div class="inline-actions align-end">
            <button type="button" class="secondary" data-action="close-modal">取消</button>
            <button type="button" data-action="confirm-join-workflow">加入 workflow</button>
          </div>
        </div>
      `);
    }
    case "prompt-editor": {
      const draft = modal.draft;
      return renderOverlay(draft.mode === "create" ? "新建提示词" : "编辑提示词", `
        <div class="modal-stack">
          <div class="field-grid two-col">
            <label class="full-width">
              <span>标题</span>
              <input type="text" value="${escapeHtml(draft.title)}" data-input="prompt-draft-title" />
            </label>
            <label>
              <span>分类</span>
              <select data-input="prompt-draft-category">
                ${sortedCategories().map((category) => `<option value="${category.id}" ${draft.categoryId === category.id ? "selected" : ""}>${escapeHtml(category.name)}</option>`).join("")}
              </select>
            </label>
            <label>
              <span>标签（逗号分隔）</span>
              <input type="text" value="${escapeHtml(draft.tagsText)}" data-input="prompt-draft-tags" />
            </label>
            <label class="checkbox-row full-width">
              <input type="checkbox" ${draft.favorite ? "checked" : ""} data-input="prompt-draft-favorite" />
              <span>收藏这条提示词</span>
            </label>
            <label class="full-width">
              <span>正文</span>
              <textarea rows="10" data-input="prompt-draft-body">${escapeHtml(draft.body)}</textarea>
            </label>
          </div>
          <div class="inline-actions align-end">
            <button type="button" class="secondary" data-action="close-modal">取消</button>
            <button type="button" data-action="save-prompt-draft">保存提示词</button>
          </div>
        </div>
      `);
    }
  }
}

function renderOverlay(title: string, body: string): string {
  return `
    <div class="overlay">
      <div class="overlay-backdrop" data-action="close-modal"></div>
      <section class="overlay-panel card">
        <div class="section-header">
          <div>
            <p class="eyebrow">浮层</p>
            <h2>${escapeHtml(title)}</h2>
          </div>
          <button type="button" class="secondary" data-action="close-modal">关闭</button>
        </div>
        ${body}
      </section>
    </div>
  `;
}

function renderSinglePage(header: string, body: string): string {
  return `<section class="single-page">${header}${body}</section>`;
}

function renderBackHeader(title: string, subtitle: string, actions = "", backAction = "back-to-workspace"): string {
  return `
    <header class="page-header card">
      <button type="button" class="secondary" data-action="${backAction}">← 返回工作台</button>
      <div>
        <p class="eyebrow">页面</p>
        <h1>${escapeHtml(title)}</h1>
        <p class="subtitle">${escapeHtml(subtitle)}</p>
      </div>
      <div class="header-actions">${actions}</div>
    </header>
  `;
}

function renderCategoryRow(category: Category): string {
  const count = promptCountByCategory(category.id);
  const active = state.selectedCategoryId === category.id;
  return `
    <button type="button" class="list-row button-row${active ? " is-selected" : ""}" data-action="select-category" data-category-id="${category.id}">
      <div>
        <strong>${escapeHtml(category.name)}</strong>
        <p class="muted">${count} 条提示词</p>
      </div>
      ${category.source === "system" ? `<span class="pill muted">系统</span>` : `<span class="pill ghost">自定义</span>`}
    </button>
  `;
}

function renderPromptRow(prompt: Prompt): string {
  const checked = state.selectedPromptIds.includes(prompt.id);
  const selected = state.selectedPromptId === prompt.id;
  return `
    <article class="list-row prompt-row${selected ? " is-selected" : ""}">
      <label class="checkbox-wrap">
        <input type="checkbox" ${checked ? "checked" : ""} data-input="toggle-prompt-selection" data-prompt-id="${prompt.id}" />
        <span></span>
      </label>
      <button type="button" class="button-row button-row--fill" data-action="select-prompt" data-prompt-id="${prompt.id}">
        <div>
          <strong>${escapeHtml(prompt.title)}</strong>
          <p class="muted">${escapeHtml(prompt.tags.join(" / ") || "无标签")} · ${escapeHtml(relativeTime(prompt.lastCopiedAt ?? prompt.updatedAt))}</p>
        </div>
        <div class="meta-inline">
          ${prompt.favorite ? `<span class="pill brand">收藏</span>` : ""}
          <span class="pill ${prompt.source === "built_in" ? "muted" : "accent"}">${prompt.source === "built_in" ? "官方" : "我的"}</span>
        </div>
      </button>
    </article>
  `;
}

function renderPromptDetail(prompt: Prompt): string {
  return `
    <div class="detail-stack">
      <div class="section-header">
        <div>
          <p class="eyebrow">完整提示词详情</p>
          <h2>${escapeHtml(prompt.title)}</h2>
        </div>
        <div class="inline-actions">
          <span class="pill ${prompt.source === "built_in" ? "muted" : "accent"}">${prompt.source === "built_in" ? "官方" : "我的模板"}</span>
          ${prompt.favorite ? `<span class="pill brand">收藏</span>` : ""}
        </div>
      </div>
      <div class="meta-grid">
        <div><strong>分类</strong><p>${escapeHtml(prompt.categoryName)}</p></div>
        <div><strong>标签</strong><p>${escapeHtml(prompt.tags.join(" / ") || "无")}</p></div>
        <div><strong>最近复制</strong><p>${escapeHtml(relativeTime(prompt.lastCopiedAt ?? prompt.updatedAt))}</p></div>
      </div>
      <pre class="preview-surface">${escapeHtml(prompt.body)}</pre>
      <div class="inline-actions align-end">
        <button type="button" class="secondary" data-action="open-prompt-fill" data-prompt-id="${prompt.id}">预览后复制</button>
        ${prompt.source === "built_in"
          ? `<button type="button" class="secondary" data-action="duplicate-built-in-prompt" data-prompt-id="${prompt.id}">另存为我的提示词</button>`
          : `<button type="button" class="secondary" data-action="open-prompt-editor" data-prompt-id="${prompt.id}">编辑</button>`}
        <button type="button" class="secondary" data-action="start-workflow-from-single" data-prompt-id="${prompt.id}">加入工作流</button>
        <button type="button" data-action="copy-prompt" data-prompt-id="${prompt.id}">复制完整提示词</button>
      </div>
    </div>
  `;
}

function renderWorkflowRow(workflow: WorkflowCard): string {
  const active = workflow.key === state.selectedWorkflowKey;
  return `
    <button type="button" class="list-row button-row${active ? " is-selected" : ""}" data-action="select-workflow" data-workflow-key="${workflow.key}">
      <div>
        <strong>${escapeHtml(workflow.title)}</strong>
        <p class="muted">${escapeHtml(workflow.description || "暂无简介")} · ${workflow.stepCount} 步</p>
      </div>
      <div class="meta-inline">
        ${workflow.isDraft ? `<span class="pill accent">草稿</span>` : ""}
        <span class="pill ${workflow.badgeTone}">${escapeHtml(workflow.badgeLabel)}</span>
      </div>
    </button>
  `;
}

function renderWorkflowWorkspaceDetail(workflow: WorkflowCard): string {
  const steps = workflow.source === "backend" ? backendStepsForCurrentBundle() : customStepsForCurrentWorkflow();
  return `
    <div class="detail-stack">
      <div class="section-header">
        <div>
          <p class="eyebrow">workflow 摘要</p>
          <h2>${escapeHtml(workflow.title)}</h2>
          <p class="muted">${escapeHtml(workflow.description || "暂无简介")}</p>
        </div>
        <span class="pill ${workflow.badgeTone}">${escapeHtml(workflow.badgeLabel)}</span>
      </div>
      <div class="meta-grid">
        <div><strong>步骤数</strong><p>${workflow.stepCount}</p></div>
        <div><strong>更新时间</strong><p>${escapeHtml(relativeTime(workflow.updatedAt))}</p></div>
        <div><strong>标签</strong><p>${escapeHtml(workflow.tags.join(" / ") || "无")}</p></div>
      </div>
      <div class="mini-map">
        <p class="eyebrow">结构预览</p>
        ${steps.length ? renderMiniMap(steps) : `<p class="muted">当前 workflow 还没有步骤。</p>`}
      </div>
      <div class="inline-actions align-end">
        <button type="button" class="secondary" data-action="open-workflow-detail">进入详情页</button>
        ${workflow.source === "custom"
          ? `<button type="button" data-action="edit-current-workflow">编辑工作流</button>`
          : `<button type="button" class="secondary" data-action="start-workflow-editor-from-current">基于此创建我的 workflow</button>`}
      </div>
    </div>
  `;
}

function renderRecentRow(item: RecentListItem): string {
  const active = state.selectedRecentKey === item.key;
  return `
    <button type="button" class="list-row button-row${active ? " is-selected" : ""}" data-action="select-recent" data-recent-key="${item.key}">
      <div>
        <strong>${escapeHtml(item.title)}</strong>
        <p class="muted">${escapeHtml(item.subtitle)} · ${escapeHtml(relativeTime(item.timestamp))}</p>
      </div>
      <span class="pill ${item.source === "backend-workflow" ? "brand" : item.source === "custom-workflow" ? "accent" : "muted"}">${item.source === "backend-workflow" ? "workflow" : item.source === "custom-workflow" ? "我的 workflow" : "剪贴板"}</span>
    </button>
  `;
}

function renderRecentDetail(item: RecentListItem): string {
  const common = `
    <div class="detail-stack">
      <div class="section-header">
        <div>
          <p class="eyebrow">最近使用详情</p>
          <h2>${escapeHtml(item.title)}</h2>
          <p class="muted">${escapeHtml(item.subtitle)}</p>
        </div>
        <span class="pill muted">${escapeHtml(relativeTime(item.timestamp))}</span>
      </div>
      <pre class="preview-surface">${escapeHtml(item.body)}</pre>
      <div class="inline-actions align-end">
  `;
  if (item.source === "backend-workflow") {
    return `${common}
        <button type="button" class="secondary" data-action="open-workflow-from-recent" data-workflow-key="backend:${item.raw.bundleId ?? ""}" data-step-id="${item.raw.stepId ?? ""}">打开 workflow</button>
        <button type="button" data-action="copy-backend-recent" data-step-id="${item.raw.stepId ?? ""}">再次复制</button>
      </div>
    </div>`;
  }
  if (item.source === "custom-workflow") {
    return `${common}
        <button type="button" class="secondary" data-action="open-workflow-from-recent" data-workflow-key="custom:${item.raw.workflowId}" data-step-id="${item.raw.stepId}">打开 workflow</button>
        <button type="button" data-action="copy-custom-recent" data-recent-id="${item.raw.id}">再次复制</button>
      </div>
    </div>`;
  }
  return `${common}
      <button type="button" data-action="copy-clipboard-history" data-history-id="${item.raw.id}">再次复制</button>
    </div>
  </div>`;
}

function renderStepRailButton(step: TemplateStep | CustomWorkflowStep): string {
  const active = step.id === state.selectedWorkflowStepId;
  const label = stepBranchLabel(step);
  return `
    <button type="button" class="step-rail-row${active ? " is-selected" : ""}" data-action="select-workflow-step" data-step-id="${step.id}">
      <div class="meta-inline">
        <span class="pill muted">${escapeHtml(stepIndexLabel(step))}</span>
        <span class="pill ${label.tone}">${escapeHtml(label.text)}</span>
      </div>
      <strong>${escapeHtml(step.title)}</strong>
      <small>${escapeHtml(step.description || "暂无说明")}</small>
      <span class="muted">${escapeHtml(nextStepSummary(step))}</span>
    </button>
  `;
}

function renderWorkflowStepDetail(step: TemplateStep | CustomWorkflowStep, preview: string): string {
  const label = stepBranchLabel(step);
  const isBackend = isBackendStep(step);
  const previousStep = previousWorkflowStep(step.id);
  const nextLabel = nextStepSummary(step);
  return `
    <div class="detail-stack">
      <div class="section-header">
        <div>
          <p class="eyebrow">当前步骤</p>
          <h2>${escapeHtml(step.title)}</h2>
          <p class="muted">${escapeHtml(step.description || "这是当前 workflow 中的一个步骤，可先看预览，再决定是否打开填写面板。")}</p>
        </div>
        <div class="meta-inline">
          <span class="pill ${label.tone}">${escapeHtml(label.text)}</span>
          ${isBackend ? `<span class="pill ghost">${escapeHtml((step as TemplateStep).triggerType)}</span>` : ""}
        </div>
      </div>
      <div class="meta-grid">
        <div><strong>上一步</strong><p>${escapeHtml(previousStep?.title ?? "无")}</p></div>
        <div><strong>下一步</strong><p>${escapeHtml(nextLabel)}</p></div>
        <div><strong>来源</strong><p>${escapeHtml(isBackend ? "workflow pack" : (step as CustomWorkflowStep).categoryName || "自定义 workflow")}</p></div>
      </div>
      <div class="preview-card-shell">
        <div class="section-header">
          <div>
            <p class="eyebrow">最终预览</p>
            <h3>Preview</h3>
          </div>
          <button type="button" class="secondary" data-action="${isBackend ? "open-backend-fill" : "open-custom-fill"}" data-step-id="${step.id}">打开填写面板</button>
        </div>
        <pre class="preview-surface">${escapeHtml(preview)}</pre>
      </div>
      <div class="inline-actions align-end">
        ${isBackend
          ? `<button type="button" data-action="copy-backend-step" data-step-id="${step.id}" ${state.backendPreviewCache[step.id]?.canCopy ? "" : "disabled"}>复制当前步骤</button>`
          : `<button type="button" data-action="copy-custom-step" data-workflow-id="${currentCustomWorkflow()?.id ?? ""}" data-step-id="${step.id}">复制当前步骤</button>`}
      </div>
    </div>
  `;
}

function renderMiniMap(steps: Array<TemplateStep | CustomWorkflowStep>): string {
  return `<div class="mini-map-flow">${steps.map((step) => {
    const label = stepBranchLabel(step);
    return `<span class="mini-node ${step.id === state.selectedWorkflowStepId ? "is-selected" : ""}">${escapeHtml(step.title)}<em>${escapeHtml(label.text)}</em></span>`;
  }).join(`<span class="mini-arrow">→</span>`)}</div>`;
}

function renderEditorPromptRow(prompt: Prompt, replacingStepId: string | null): string {
  const actionLabel = replacingStepId ? "替换当前步骤" : "加入";
  return `
    <article class="list-row">
      <div>
        <strong>${escapeHtml(prompt.title)}</strong>
        <p class="muted">${escapeHtml(prompt.categoryName)} · ${escapeHtml(prompt.tags.join(" / ") || "无标签")}</p>
      </div>
      <button type="button" class="secondary" data-action="editor-add-prompt" data-prompt-id="${prompt.id}">${escapeHtml(actionLabel)}</button>
    </article>
  `;
}

function renderEditorStepRow(step: CustomWorkflowStep): string {
  const active = state.editor?.selectedStepId === step.id;
  const label = stepBranchLabel(step);
  return `
    <article class="editor-step-card${active ? " is-selected" : ""}">
      <button type="button" class="editor-step-main" data-action="editor-select-step" data-step-id="${step.id}">
        <div class="meta-inline">
          <span class="pill muted">${escapeHtml(stepIndexLabel(step))}</span>
          <span class="pill ${label.tone}">${escapeHtml(label.text)}</span>
        </div>
        <strong>${escapeHtml(step.title)}</strong>
        <p class="muted">${escapeHtml(step.description || step.categoryName || "引用完整提示词")}</p>
      </button>
      <div class="inline-actions wrap-actions">
        <button type="button" class="secondary" data-action="editor-move-step" data-step-id="${step.id}" data-direction="up">上移</button>
        <button type="button" class="secondary" data-action="editor-move-step" data-step-id="${step.id}" data-direction="down">下移</button>
        <button type="button" class="secondary" data-action="editor-set-step-kind" data-step-id="${step.id}" data-kind="main">设为主线</button>
        <button type="button" class="secondary" data-action="editor-set-step-kind" data-step-id="${step.id}" data-kind="branch">设为支线</button>
        <button type="button" class="secondary" data-action="editor-set-step-kind" data-step-id="${step.id}" data-kind="closure">设为收口</button>
        <button type="button" class="secondary" data-action="editor-begin-replace-step" data-step-id="${step.id}">替换步骤</button>
        <button type="button" class="secondary danger" data-action="editor-delete-step" data-step-id="${step.id}">删除</button>
      </div>
    </article>
  `;
}

function renderEditorInspector(step: CustomWorkflowStep): string {
  const mainCandidates = editorOrderedSteps().filter((item) => item.branchType !== "branch" || item.id === step.id);
  return `
    <section class="editor-inspector card-in-card">
      <div class="section-header">
        <div>
          <p class="eyebrow">当前选中步骤</p>
          <h3>${escapeHtml(step.title)}</h3>
        </div>
        ${state.editor?.replaceStepId === step.id ? `<span class="pill accent">替换模式中</span>` : ""}
      </div>
      <div class="form-stack">
        <label>
          <span>步骤标题</span>
          <input type="text" value="${escapeHtml(step.title)}" data-input="editor-step-title" data-step-id="${step.id}" />
        </label>
        <label>
          <span>步骤说明</span>
          <textarea rows="3" data-input="editor-step-description" data-step-id="${step.id}">${escapeHtml(step.description)}</textarea>
        </label>
        <label>
          <span>正文预览（引用完整提示词）</span>
          <textarea rows="6" disabled>${escapeHtml(step.body)}</textarea>
        </label>
        ${step.branchType === "branch" ? `
          <label>
            <span>支线依附的主线步骤</span>
            <select data-input="editor-step-branch-parent" data-step-id="${step.id}">
              <option value="">选择主线步骤</option>
              ${mainCandidates
                .filter((candidate) => candidate.id !== step.id)
                .map((candidate) => `<option value="${candidate.id}" ${step.branchParentId === candidate.id ? "selected" : ""}>${escapeHtml(candidate.title)}</option>`)
                .join("")}
            </select>
          </label>
          <label>
            <span>支线标签</span>
            <input type="text" value="${escapeHtml(step.branchLabel)}" data-input="editor-step-branch-label" data-step-id="${step.id}" placeholder="例如：评审支线" />
          </label>
        ` : ""}
      </div>
    </section>
  `;
}

function renderPreviewPanel(preview: RenderPreview | null): string {
  return `
    <div class="preview-shell ${preview?.canCopy ? "is-ready" : ""}">
      ${preview?.missingRequired.length ? `<div class="alert alert-danger">缺少必填项：${escapeHtml(preview.missingRequired.join(" / "))}</div>` : ""}
      ${preview?.warnings.length ? `<div class="alert alert-warning">${preview.warnings.map((warning) => escapeHtml(warning)).join("<br />")}</div>` : ""}
      <pre class="preview-surface">${escapeHtml(preview?.renderedBody ?? "填写变量后，这里会显示最终复制出去的文本。")}</pre>
    </div>
  `;
}

function renderFillField(variable: TemplateVariable, value: string): string {
  const required = variable.required ? `<span class="pill accent">必填</span>` : "";
  if (variable.kind === "textarea") {
    return `
      <label>
        <span>${escapeHtml(variable.label)} ${required}</span>
        <textarea rows="4" data-input="backend-fill" data-step-id="${variable.stepId}" data-key="${variable.variableKey}">${escapeHtml(value)}</textarea>
        <small>${escapeHtml(variable.helpText || variable.example || "")}</small>
      </label>
    `;
  }
  if (variable.kind === "enum") {
    return `
      <label>
        <span>${escapeHtml(variable.label)} ${required}</span>
        <select data-input="backend-fill" data-step-id="${variable.stepId}" data-key="${variable.variableKey}">
          ${!variable.required ? `<option value="">请选择</option>` : ""}
          ${variable.options.map((option) => `<option value="${escapeHtml(option.value)}" ${value === option.value ? "selected" : ""}>${escapeHtml(option.label)}</option>`).join("")}
        </select>
        <small>${escapeHtml(variable.helpText || variable.example || "")}</small>
      </label>
    `;
  }
  if (variable.kind === "boolean") {
    return `
      <label class="checkbox-row">
        <input type="checkbox" ${value === "true" ? "checked" : ""} data-input="backend-fill-checkbox" data-step-id="${variable.stepId}" data-key="${variable.variableKey}" />
        <span>${escapeHtml(variable.label)} ${required}</span>
      </label>
    `;
  }
  return `
    <label>
      <span>${escapeHtml(variable.label)} ${required}</span>
      <input type="text" value="${escapeHtml(value)}" data-input="backend-fill" data-step-id="${variable.stepId}" data-key="${variable.variableKey}" placeholder="${escapeHtml(variable.example || variable.defaultValue || "")}" />
      <small>${escapeHtml(variable.helpText || variable.example || "")}</small>
    </label>
  `;
}

async function handleAction(action: string, dataset: DOMStringMap): Promise<void> {
  switch (action) {
    case "refresh":
      await refreshSnapshots(true);
      break;
    case "open-help":
      state.modal = { kind: "help" };
      render();
      break;
    case "close-modal":
      state.modal = null;
      render();
      break;
    case "switch-tab":
      state.workspaceTab = (dataset.tab as WorkspaceTab) ?? "recent";
      state.lastWorkspaceTab = state.workspaceTab;
      state.page = "workspace";
      ensureSelections();
      render();
      void ensureCurrentBackendPreview();
      break;
    case "open-settings":
      state.page = "settings";
      state.settingsSection = (dataset.section as SettingsSection) ?? "categories";
      render();
      break;
    case "switch-settings-section":
      state.settingsSection = (dataset.section as SettingsSection) ?? "categories";
      render();
      break;
    case "back-to-workspace":
      state.page = "workspace";
      state.workspaceTab = state.lastWorkspaceTab;
      ensureSelections();
      render();
      void ensureCurrentBackendPreview();
      break;
    case "back-from-settings":
      state.page = "workspace";
      state.workspaceTab = state.lastWorkspaceTab;
      render();
      break;
    case "back-from-editor":
      if (state.editor?.dirty) {
        const decision = window.confirm("当前 workflow 还有未保存修改。确认放弃并返回工作台吗？");
        if (!decision) return;
      }
      state.page = "workspace";
      state.workspaceTab = "workflow-bundles";
      state.editor = null;
      render();
      break;
    case "select-category":
      state.selectedCategoryId = dataset.categoryId ?? null;
      state.selectedPromptId = visiblePrompts()[0]?.id ?? null;
      render();
      break;
    case "create-category":
      await createCategoryFromDraft();
      break;
    case "delete-category":
      await deleteCategory(dataset.categoryId ?? "");
      break;
    case "select-prompt":
      state.selectedPromptId = dataset.promptId ?? null;
      render();
      break;
    case "clear-prompt-selection":
      state.selectedPromptIds = [];
      render();
      break;
    case "copy-prompt":
      await copyPrompt(dataset.promptId ?? "");
      break;
    case "copy-clipboard-history":
      await copyClipboardHistory(dataset.historyId ?? "");
      break;
    case "open-prompt-fill":
      state.modal = { kind: "fill-prompt", promptId: dataset.promptId ?? "" };
      render();
      break;
    case "open-prompt-editor":
      openPromptEditor(dataset.promptId ?? null);
      break;
    case "save-prompt-draft":
      await savePromptDraft();
      break;
    case "duplicate-built-in-prompt":
      await duplicateBuiltInPrompt(dataset.promptId ?? "");
      break;
    case "start-workflow-from-single":
      startEditorFromPromptIds([dataset.promptId ?? ""].filter(Boolean));
      break;
    case "start-workflow-from-selected":
      startEditorFromPromptIds(state.selectedPromptIds);
      break;
    case "join-existing-workflow":
      if (!state.selectedPromptIds.length) {
        setStatus("请先勾选至少一条提示词。", "warning");
        render();
        return;
      }
      state.modal = { kind: "join-existing-workflow", promptIds: [...state.selectedPromptIds], workflowId: null };
      render();
      break;
    case "confirm-join-workflow":
      appendSelectedPromptsToWorkflow();
      break;
    case "start-empty-workflow-editor":
      state.editor = emptyEditorState();
      state.page = "workflow-editor";
      render();
      break;
    case "select-workflow":
      state.selectedWorkflowKey = dataset.workflowKey ?? null;
      state.selectedWorkflowStepId = currentWorkflowSteps()[0]?.id ?? null;
      render();
      void ensureCurrentBackendPreview();
      break;
    case "open-workflow-detail":
      state.page = "workflow-detail";
      render();
      void ensureCurrentBackendPreview();
      break;
    case "select-workflow-step":
      state.selectedWorkflowStepId = dataset.stepId ?? null;
      render();
      void ensureCurrentBackendPreview();
      break;
    case "open-backend-fill": {
      const workflow = currentBackendBundle();
      const stepId = dataset.stepId ?? state.selectedWorkflowStepId ?? "";
      if (!workflow || !stepId) return;
      seedBackendFormValues(stepId);
      state.modal = { kind: "fill-backend-step", bundleId: workflow.id, stepId };
      render();
      void ensureBackendPreview(stepId);
      break;
    }
    case "open-custom-fill": {
      const workflow = currentCustomWorkflow();
      const stepId = dataset.stepId ?? state.selectedWorkflowStepId ?? "";
      if (!workflow || !stepId) return;
      state.modal = { kind: "fill-custom-step", workflowId: workflow.id, stepId };
      render();
      break;
    }
    case "copy-backend-step": {
      const stepId = dataset.stepId ?? state.selectedWorkflowStepId ?? "";
      if (!stepId) return;
      await copyBackendStep(stepId);
      break;
    }
    case "copy-custom-step": {
      const workflowId = dataset.workflowId ?? currentCustomWorkflow()?.id ?? "";
      const stepId = dataset.stepId ?? state.selectedWorkflowStepId ?? "";
      await copyCustomStep(workflowId, stepId);
      break;
    }
    case "copy-backend-recent":
      await copyBackendRecent(dataset.stepId ?? "");
      break;
    case "copy-custom-recent":
      await copyCustomRecent(dataset.recentId ?? "");
      break;
    case "select-recent":
      state.selectedRecentKey = dataset.recentKey ?? null;
      render();
      break;
    case "open-workflow-from-recent":
      state.selectedWorkflowKey = dataset.workflowKey ?? null;
      state.selectedWorkflowStepId = dataset.stepId ?? null;
      state.page = "workflow-detail";
      render();
      void ensureCurrentBackendPreview();
      break;
    case "select-profile": {
      const profile = profileById(dataset.profileId ?? "");
      if (!profile) return;
      state.profileDraft = draftFromProfile(profile);
      render();
      break;
    }
    case "new-profile":
      state.profileDraft = emptyProfileDraft();
      render();
      break;
    case "save-profile":
      await saveProfileDraft();
      break;
    case "save-app-settings":
    case "save-settings-page":
      await saveAppSettings();
      break;
    case "open-import-skill":
      state.modal = {
        kind: "import-skill",
        sourceCategoryId: dataset.sourceCategoryId ?? importableSkillCategories()[0]?.id ?? null,
        targetMode: "existing",
        targetCategoryId: state.selectedCategoryId,
        newCategoryName: "",
        createWorkflowAfterImport: dataset.createWorkflow === "true",
        pending: false,
      };
      render();
      break;
    case "submit-import-skill":
      await submitImportSkill();
      break;
    case "start-workflow-editor-from-current":
      startEditorFromCurrentWorkflow();
      break;
    case "edit-current-workflow":
      startEditorFromCurrentWorkflow(true);
      break;
    case "editor-add-prompt":
      editorAddPrompt(dataset.promptId ?? "");
      break;
    case "editor-select-step":
      if (!state.editor) return;
      state.editor.selectedStepId = dataset.stepId ?? null;
      render();
      break;
    case "editor-move-step":
      moveEditorStep(dataset.stepId ?? "", dataset.direction === "down" ? 1 : -1);
      break;
    case "editor-set-step-kind":
      setEditorStepKind(dataset.stepId ?? "", (dataset.kind as CustomStepKind) ?? "main");
      break;
    case "editor-begin-replace-step":
      if (!state.editor) return;
      state.editor.replaceStepId = dataset.stepId ?? null;
      state.editor.selectedStepId = dataset.stepId ?? null;
      render();
      break;
    case "editor-delete-step":
      deleteEditorStep(dataset.stepId ?? "");
      break;
    case "save-editor-draft":
      saveEditor("draft");
      break;
    case "save-editor-workflow":
      saveEditor("saved");
      break;
    case "reset-backend-step":
      resetBackendStep(dataset.stepId ?? "");
      break;
    default:
      break;
  }
}

function handleInput(element: HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement): void {
  const inputType = element.dataset.input;
  if (!inputType) return;
  switch (inputType) {
    case "search":
      state.search = element.value.trim();
      ensureSelections();
      render();
      break;
    case "category-draft-name":
      state.categoryDraftName = element.value;
      break;
    case "profile-title":
      if (state.profileDraft) state.profileDraft.title = element.value;
      break;
    case "profile-scope":
      if (state.profileDraft) state.profileDraft.scope = element.value as "global" | "project";
      break;
    case "profile-repo-path":
      if (state.profileDraft) state.profileDraft.repoPath = element.value;
      break;
    case "profile-default":
      if (state.profileDraft) {
        const key = element.dataset.key ?? "";
        state.profileDraft.defaults[key] = element.value;
      }
      break;
    case "setting-picker-hotkey":
      if (state.settingsDraft) state.settingsDraft.pickerHotkey = element.value;
      break;
    case "setting-save-hotkey":
      if (state.settingsDraft) state.settingsDraft.saveHotkey = element.value;
      break;
    case "setting-default-category":
      if (state.settingsDraft) state.settingsDraft.defaultCategoryId = element.value;
      break;
    case "import-source-category":
      if (state.modal?.kind === "import-skill") {
        state.modal.sourceCategoryId = element.value || null;
        render();
      }
      break;
    case "import-target-mode":
      if (state.modal?.kind === "import-skill") {
        state.modal.targetMode = element.value === "new" ? "new" : "existing";
        render();
      }
      break;
    case "import-target-category":
      if (state.modal?.kind === "import-skill") {
        state.modal.targetCategoryId = element.value || null;
      }
      break;
    case "import-new-category":
      if (state.modal?.kind === "import-skill") {
        state.modal.newCategoryName = element.value;
      }
      break;
    case "join-workflow-id":
      if (state.modal?.kind === "join-existing-workflow") {
        state.modal.workflowId = element.value || null;
      }
      break;
    case "prompt-draft-title":
      if (state.modal?.kind === "prompt-editor") state.modal.draft.title = element.value;
      break;
    case "prompt-draft-body":
      if (state.modal?.kind === "prompt-editor") state.modal.draft.body = element.value;
      break;
    case "prompt-draft-category":
      if (state.modal?.kind === "prompt-editor") state.modal.draft.categoryId = element.value;
      break;
    case "prompt-draft-tags":
      if (state.modal?.kind === "prompt-editor") state.modal.draft.tagsText = element.value;
      break;
    case "editor-title":
      if (state.editor) {
        state.editor.title = element.value;
        state.editor.dirty = true;
      }
      break;
    case "editor-description":
      if (state.editor) {
        state.editor.description = element.value;
        state.editor.dirty = true;
      }
      break;
    case "editor-entry-step":
      if (state.editor) {
        state.editor.entryStepId = element.value || null;
        state.editor.dirty = true;
      }
      break;
    case "editor-step-title":
      updateEditorStep(datasetRequired(element.dataset.stepId), (step) => {
        step.title = element.value;
      });
      break;
    case "editor-step-description":
      updateEditorStep(datasetRequired(element.dataset.stepId), (step) => {
        step.description = element.value;
      });
      break;
    case "editor-step-branch-parent":
      updateEditorStep(datasetRequired(element.dataset.stepId), (step) => {
        step.branchParentId = element.value || null;
      });
      break;
    case "editor-step-branch-label":
      updateEditorStep(datasetRequired(element.dataset.stepId), (step) => {
        step.branchLabel = element.value;
      });
      break;
    case "backend-fill": {
      const stepId = datasetRequired(element.dataset.stepId);
      const key = datasetRequired(element.dataset.key);
      setBackendFormValue(stepId, key, element.value);
      scheduleBackendPreview(stepId);
      break;
    }
    default:
      break;
  }
}

function handleChange(element: HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement): void {
  const inputType = element.dataset.input;
  if (!inputType) return;
  switch (inputType) {
    case "toggle-prompt-selection": {
      const promptId = datasetRequired(element.dataset.promptId);
      toggleSelection(state.selectedPromptIds, promptId, element instanceof HTMLInputElement ? element.checked : true);
      render();
      break;
    }
    case "prompt-draft-favorite":
      if (state.modal?.kind === "prompt-editor" && element instanceof HTMLInputElement) {
        state.modal.draft.favorite = element.checked;
      }
      break;
    case "import-create-workflow":
      if (state.modal?.kind === "import-skill" && element instanceof HTMLInputElement) {
        state.modal.createWorkflowAfterImport = element.checked;
      }
      break;
    case "backend-fill-checkbox": {
      if (!(element instanceof HTMLInputElement)) return;
      const stepId = datasetRequired(element.dataset.stepId);
      const key = datasetRequired(element.dataset.key);
      setBackendFormValue(stepId, key, String(element.checked));
      scheduleBackendPreview(stepId);
      break;
    }
    default:
      break;
  }
}

async function createCategoryFromDraft(): Promise<void> {
  const name = state.categoryDraftName.trim();
  if (!name) {
    setStatus("请输入分类名称。", "warning");
    render();
    return;
  }
  try {
    await invoke<Category>("create_category", { name });
    state.categoryDraftName = "";
    await refreshSnapshots(false);
    setStatus(`已新增分类：${name}`, "success");
    render();
  } catch (error) {
    setStatus(errorMessage(error), "error");
    render();
  }
}

async function deleteCategory(categoryId: string): Promise<void> {
  const category = categoryById(categoryId);
  if (!category) return;
  const confirmed = window.confirm(`确认删除分类“${category.name}”吗？如果分类下仍有内容，系统会阻止删除。`);
  if (!confirmed) return;
  try {
    await invoke<void>("delete_category", { categoryId });
    await refreshSnapshots(false);
    setStatus(`已删除分类：${category.name}`, "success");
    render();
  } catch (error) {
    setStatus(errorMessage(error), "error");
    render();
  }
}

async function copyPrompt(promptId: string): Promise<void> {
  if (!promptId) return;
  try {
    await invoke("copy_prompt_to_clipboard", { promptId });
    await refreshSnapshots(false);
    setStatus("完整提示词已复制。", "success");
    render();
  } catch (error) {
    setStatus(errorMessage(error), "error");
    render();
  }
}

async function copyClipboardHistory(historyId: string): Promise<void> {
  if (!historyId) return;
  try {
    await invoke("copy_history_item_to_clipboard", { historyId });
    await refreshSnapshots(false);
    setStatus("已重新复制这条历史记录。", "success");
    render();
  } catch (error) {
    setStatus(errorMessage(error), "error");
    render();
  }
}

function openPromptEditor(promptId: string | null): void {
  if (!promptId) {
    state.modal = {
      kind: "prompt-editor",
      draft: {
        mode: "create",
        id: null,
        title: "",
        body: "",
        categoryId: state.selectedCategoryId ?? state.library?.settings.defaultCategoryId ?? sortedCategories()[0]?.id ?? "",
        tagsText: "",
        favorite: false,
        source: "new",
      },
    };
    render();
    return;
  }
  const prompt = promptById(promptId);
  if (!prompt || prompt.source === "built_in") return;
  state.modal = {
    kind: "prompt-editor",
    draft: {
      mode: "edit",
      id: prompt.id,
      title: prompt.title,
      body: prompt.body,
      categoryId: prompt.categoryId,
      tagsText: prompt.tags.join(", "),
      favorite: prompt.favorite,
      source: prompt.source,
    },
  };
  render();
}

async function savePromptDraft(): Promise<void> {
  if (state.modal?.kind !== "prompt-editor") return;
  const draft = state.modal.draft;
  try {
    if (draft.mode === "create") {
      await invoke("save_prompt_with_body", {
        payload: {
          title: draft.title,
          body: draft.body,
          categoryId: draft.categoryId,
          tags: splitTags(draft.tagsText),
          favorite: draft.favorite,
        },
      });
      setStatus(`已创建提示词：${draft.title}`, "success");
    } else {
      await invoke("update_user_prompt", {
        input: {
          id: draft.id,
          title: draft.title,
          body: draft.body,
          categoryId: draft.categoryId,
          tags: splitTags(draft.tagsText),
          favorite: draft.favorite,
        },
      });
      setStatus(`已更新提示词：${draft.title}`, "success");
    }
    state.modal = null;
    await refreshSnapshots(false);
    render();
  } catch (error) {
    setStatus(errorMessage(error), "error");
    render();
  }
}

async function duplicateBuiltInPrompt(promptId: string): Promise<void> {
  if (!promptId) return;
  try {
    const prompt = await invoke<Prompt>("save_builtin_as_user_prompt", { promptId });
    state.selectedPromptId = prompt.id;
    await refreshSnapshots(false);
    setStatus("已另存为我的提示词，可继续编辑。", "success");
    openPromptEditor(prompt.id);
  } catch (error) {
    setStatus(errorMessage(error), "error");
    render();
  }
}

function startEditorFromPromptIds(promptIds: string[]): void {
  const prompts = promptIds.map((id) => promptById(id)).filter((prompt): prompt is Prompt => Boolean(prompt));
  if (!prompts.length) {
    setStatus("请先选择至少一条提示词。", "warning");
    render();
    return;
  }
  state.editor = {
    workflowId: null,
    title: prompts[0]?.title ? `${prompts[0].title} 工作流` : "新建工作流",
    description: "从分类提示词快速生成的 workflow 初稿。",
    entryStepId: null,
    sourceCategoryId: prompts[0]?.categoryId ?? state.selectedCategoryId,
    selectedStepId: null,
    replaceStepId: null,
    statusOnSave: "draft",
    dirty: true,
    steps: prompts.map((prompt, index) => stepFromPrompt(prompt, index)),
  };
  state.editor.entryStepId = state.editor.steps[0]?.id ?? null;
  state.editor.selectedStepId = state.editor.steps[0]?.id ?? null;
  state.page = "workflow-editor";
  state.modal = null;
  render();
}

function appendSelectedPromptsToWorkflow(): void {
  if (state.modal?.kind !== "join-existing-workflow" || !state.modal.workflowId) {
    setStatus("请选择一个已有 workflow。", "warning");
    render();
    return;
  }
  const workflow = customWorkflowById(state.modal.workflowId);
  if (!workflow) {
    setStatus("选中的 workflow 不存在。", "error");
    render();
    return;
  }
  const prompts = state.modal.promptIds.map((id) => promptById(id)).filter((prompt): prompt is Prompt => Boolean(prompt));
  const nextOrderBase = workflow.steps.length;
  const appended = prompts.map((prompt, index) => stepFromPrompt(prompt, nextOrderBase + index));
  workflow.steps = reindexSteps([...workflow.steps, ...appended]);
  workflow.updatedAt = nowIso();
  persistCustomWorkflows(state.customWorkflows);
  state.selectedWorkflowKey = `custom:${workflow.id}`;
  state.selectedWorkflowStepId = workflow.steps[0]?.id ?? null;
  state.workspaceTab = "workflow-bundles";
  state.page = "workspace";
  state.modal = null;
  state.selectedPromptIds = [];
  setStatus(`已把 ${prompts.length} 条提示词追加到“${workflow.title}”。`, "success");
  render();
}

function startEditorFromCurrentWorkflow(forceEditExisting = false): void {
  const workflowCard = currentWorkflowCard();
  if (!workflowCard) return;
  if (workflowCard.source === "custom") {
    const workflow = currentCustomWorkflow();
    if (!workflow) return;
    state.editor = editorFromCustomWorkflow(workflow);
    state.page = "workflow-editor";
    render();
    return;
  }
  const bundle = currentBackendBundle();
  if (!bundle) return;
  const steps = backendStepsForCurrentBundle().map((step, index) => stepFromBackendStep(step, index));
  state.editor = {
    workflowId: forceEditExisting ? null : null,
    title: `${bundle.title}（我的 workflow）`,
    description: bundle.description,
    entryStepId: steps[0]?.id ?? null,
    sourceCategoryId: state.selectedCategoryId,
    selectedStepId: steps[0]?.id ?? null,
    replaceStepId: null,
    statusOnSave: "draft",
    dirty: true,
    steps,
  };
  state.page = "workflow-editor";
  render();
}

function editorAddPrompt(promptId: string): void {
  if (!state.editor) return;
  const prompt = promptById(promptId);
  if (!prompt) return;
  if (state.editor.replaceStepId) {
    updateEditorStep(state.editor.replaceStepId, (step) => {
      step.sourcePromptId = prompt.id;
      step.title = prompt.title;
      step.description = `引用自分类：${prompt.categoryName}`;
      step.body = prompt.body;
      step.categoryId = prompt.categoryId;
      step.categoryName = prompt.categoryName;
      step.tags = [...prompt.tags];
      step.branchLabel = step.branchType === "branch" ? step.branchLabel || `${prompt.categoryName} 支线` : step.branchLabel;
    });
    if (state.editor) {
      state.editor.replaceStepId = null;
    }
    render();
    return;
  }
  const next = stepFromPrompt(prompt, state.editor.steps.length);
  state.editor.steps = reindexSteps([...state.editor.steps, next]);
  state.editor.selectedStepId = next.id;
  state.editor.entryStepId ??= next.id;
  state.editor.dirty = true;
  render();
}

function moveEditorStep(stepId: string, delta: number): void {
  if (!state.editor) return;
  const ordered = editorOrderedSteps();
  const index = ordered.findIndex((step) => step.id === stepId);
  const targetIndex = index + delta;
  if (index < 0 || targetIndex < 0 || targetIndex >= ordered.length) return;
  const clone = [...ordered];
  const [item] = clone.splice(index, 1);
  clone.splice(targetIndex, 0, item);
  state.editor.steps = reindexSteps(clone);
  state.editor.dirty = true;
  render();
}

function setEditorStepKind(stepId: string, kind: CustomStepKind): void {
  updateEditorStep(stepId, (step) => {
    step.branchType = kind;
    if (kind === "main") {
      step.branchParentId = null;
      step.branchLabel = "";
    }
    if (kind === "branch" && !step.branchParentId) {
      const fallback = editorOrderedSteps().find((candidate) => candidate.id !== step.id && candidate.branchType !== "branch");
      step.branchParentId = fallback?.id ?? null;
      step.branchLabel = step.branchLabel || "支线";
    }
    if (kind === "closure") {
      step.branchParentId = null;
      step.branchLabel = "收口";
    }
  });
  if (!state.editor) return;
  if (kind === "closure") {
    const closure = state.editor.steps.find((step) => step.id === stepId);
    const others = state.editor.steps.filter((step) => step.id !== stepId);
    state.editor.steps = reindexSteps([...others, closure!]);
  }
  render();
}

function deleteEditorStep(stepId: string): void {
  if (!state.editor) return;
  state.editor.steps = reindexSteps(state.editor.steps.filter((step) => step.id !== stepId));
  if (state.editor.selectedStepId === stepId) {
    state.editor.selectedStepId = state.editor.steps[0]?.id ?? null;
  }
  if (state.editor.entryStepId === stepId) {
    state.editor.entryStepId = state.editor.steps[0]?.id ?? null;
  }
  state.editor.dirty = true;
  render();
}

function saveEditor(status: CustomWorkflowStatus): void {
  const editor = state.editor;
  if (!editor) return;
  const title = editor.title.trim() || `${editor.steps[0]?.title ?? "新建工作流"}${status === "draft" ? "（草稿）" : ""}`;
  if (status === "saved") {
    if (!title.trim()) {
      setStatus("workflow 标题不能为空。", "warning");
      render();
      return;
    }
    if (!editor.steps.length) {
      setStatus("至少需要一个步骤才能保存 workflow。", "warning");
      render();
      return;
    }
    const invalidBranch = editor.steps.find((step) => step.branchType === "branch" && !step.branchParentId);
    if (invalidBranch) {
      setStatus(`支线步骤“${invalidBranch.title}”还没有绑定主线节点。`, "warning");
      render();
      return;
    }
  }

  const workflow: CustomWorkflow = {
    id: editor.workflowId ?? `workflow-${crypto.randomUUID()}`,
    title,
    description: editor.description.trim(),
    status,
    entryStepId: editor.entryStepId ?? editor.steps[0]?.id ?? null,
    createdAt: existingWorkflow(editor.workflowId)?.createdAt ?? nowIso(),
    updatedAt: nowIso(),
    steps: reindexSteps(editor.steps),
  };

  upsertCustomWorkflow(workflow);
  state.selectedWorkflowKey = `custom:${workflow.id}`;
  state.selectedWorkflowStepId = workflow.entryStepId ?? workflow.steps[0]?.id ?? null;
  state.workspaceTab = "workflow-bundles";
  state.lastWorkspaceTab = "workflow-bundles";
  state.editor = null;
  state.page = status === "saved" ? "workflow-detail" : "workspace";
  persistCustomWorkflows(state.customWorkflows);
  setStatus(status === "saved" ? `已保存 workflow：${workflow.title}` : `已保存草稿：${workflow.title}`, "success");
  render();
}

async function saveProfileDraft(): Promise<void> {
  if (!state.profileDraft) return;
  const draft = state.profileDraft;
  try {
    const profile = draft.id
      ? await invoke<TemplateProfile>("update_profile", {
          input: {
            id: draft.id,
            title: draft.title,
            scope: draft.scope,
            repoPath: draft.repoPath,
            defaults: draft.defaults,
          },
        })
      : await invoke<TemplateProfile>("create_profile", {
          input: {
            title: draft.title,
            scope: draft.scope,
            repoPath: draft.repoPath,
            defaults: draft.defaults,
          },
        });
    state.selectedProfileId = profile.id;
    state.profileDraft = draftFromProfile(profile);
    await refreshSnapshots(false);
    setStatus(`Profile 已保存：${profile.title}`, "success");
    render();
  } catch (error) {
    setStatus(errorMessage(error), "error");
    render();
  }
}

async function saveAppSettings(): Promise<void> {
  if (!state.settingsDraft) return;
  try {
    await invoke<AppSettings>("update_settings", { update: state.settingsDraft });
    await refreshSnapshots(false);
    setStatus("基础设置已保存。", "success");
    render();
  } catch (error) {
    setStatus(errorMessage(error), "error");
    render();
  }
}

async function submitImportSkill(): Promise<void> {
  if (state.modal?.kind !== "import-skill") return;
  const modal = state.modal;
  const sourceCategoryId = modal.sourceCategoryId;
  const sourcePrompts = importSourcePrompts(sourceCategoryId);
  if (!sourceCategoryId || !sourcePrompts.length) {
    setStatus("请选择一个包含 Skill 提示词的来源分类。", "warning");
    render();
    return;
  }
  let targetCategoryId = modal.targetCategoryId;
  if (modal.targetMode === "new") {
    const name = modal.newCategoryName.trim();
    if (!name) {
      setStatus("请输入要创建的目标分类名称。", "warning");
      render();
      return;
    }
    try {
      const created = await invoke<Category>("create_category", { name });
      targetCategoryId = created.id;
    } catch (error) {
      setStatus(errorMessage(error), "error");
      render();
      return;
    }
  }
  if (!targetCategoryId) {
    setStatus("请选择一个目标分类。", "warning");
    render();
    return;
  }

  modal.pending = true;
  render();

  try {
    const importedPromptIds: string[] = [];
    for (const sourcePrompt of sourcePrompts) {
      const existing = state.library?.prompts.find((prompt) => prompt.sourcePromptId === sourcePrompt.id && prompt.categoryId === targetCategoryId);
      if (existing) {
        importedPromptIds.push(existing.id);
        continue;
      }
      const duplicated = await invoke<Prompt>("save_builtin_as_user_prompt", { promptId: sourcePrompt.id });
      const finalPrompt = duplicated.categoryId === targetCategoryId
        ? duplicated
        : await invoke<Prompt>("update_user_prompt", {
            input: {
              id: duplicated.id,
              title: duplicated.title,
              body: duplicated.body,
              categoryId: targetCategoryId,
              tags: duplicated.tags,
              favorite: duplicated.favorite,
            },
          });
      importedPromptIds.push(finalPrompt.id);
    }
    state.modal = null;
    await refreshSnapshots(false);
    state.selectedCategoryId = targetCategoryId;
    state.selectedPromptIds = importedPromptIds;
    state.selectedPromptId = importedPromptIds[0] ?? null;
    if (modal.createWorkflowAfterImport) {
      startEditorFromPromptIds(importedPromptIds);
      setStatus(`已导入 ${importedPromptIds.length} 条 Skill 提示词，并生成 workflow 初稿。`, "success");
    } else {
      state.page = "workspace";
      state.workspaceTab = "category-prompts";
      setStatus(`已导入 ${importedPromptIds.length} 条 Skill 提示词。`, "success");
      render();
    }
  } catch (error) {
    if (state.modal?.kind === "import-skill") {
      state.modal.pending = false;
    }
    setStatus(errorMessage(error), "error");
    render();
  }
}

function seedBackendFormValues(stepId: string): void {
  const step = backendStepById(stepId);
  if (!step) return;
  if (state.backendFormValues[stepId]) return;
  const nextValues: Record<string, string> = {};
  const profileDefaults = currentProfile()?.defaults ?? {};
  for (const variable of variablesForStep(stepId)) {
    nextValues[variable.variableKey] = profileDefaults[variable.variableKey] ?? variable.defaultValue ?? "";
  }
  state.backendFormValues[stepId] = nextValues;
}

function resetBackendStep(stepId: string): void {
  delete state.backendFormValues[stepId];
  seedBackendFormValues(stepId);
  render();
  void ensureBackendPreview(stepId);
}

function currentBackendFieldValue(stepId: string, variable: TemplateVariable): string {
  seedBackendFormValues(stepId);
  return state.backendFormValues[stepId]?.[variable.variableKey] ?? "";
}

function setBackendFormValue(stepId: string, key: string, value: string): void {
  seedBackendFormValues(stepId);
  state.backendFormValues[stepId][key] = value;
}

function scheduleBackendPreview(stepId: string): void {
  if (backendPreviewTimer !== null) {
    window.clearTimeout(backendPreviewTimer);
  }
  backendPreviewTimer = window.setTimeout(() => {
    backendPreviewTimer = null;
    void ensureBackendPreview(stepId, true);
  }, 120);
}

async function ensureCurrentBackendPreview(): Promise<void> {
  const bundle = currentBackendBundle();
  const step = currentBackendStep();
  if (!bundle || !step) return;
  await ensureBackendPreview(step.id);
}

async function ensureBackendPreview(stepId: string, force = false): Promise<void> {
  if (!force && state.backendPreviewCache[stepId]) return;
  const step = backendStepById(stepId);
  if (!step) return;
  seedBackendFormValues(stepId);
  try {
    const preview = await invoke<RenderPreview>("render_step_prompt", {
      stepId,
      variablesJson: state.backendFormValues[stepId] ?? {},
      profileId: state.selectedProfileId,
    });
    state.backendPreviewCache[stepId] = preview;
    render();
  } catch (error) {
    setStatus(errorMessage(error), "error");
    render();
  }
}

async function copyBackendStep(stepId: string): Promise<void> {
  if (!stepId) return;
  seedBackendFormValues(stepId);
  try {
    const outcome = await invoke<CopyRenderedStepOutcome>("copy_rendered_step_prompt", {
      stepId,
      variablesJson: state.backendFormValues[stepId] ?? {},
      profileId: state.selectedProfileId,
    });
    state.backendPreviewCache[stepId] = outcome.preview;
    await refreshSnapshots(false);
    setStatus(`已复制步骤：${backendStepById(stepId)?.title ?? "当前步骤"}`, "success");
    render();
  } catch (error) {
    setStatus(errorMessage(error), "error");
    render();
  }
}

async function copyBackendRecent(stepId: string): Promise<void> {
  if (!stepId) return;
  await copyBackendStep(stepId);
}

async function copyCustomStep(workflowId: string, stepId: string): Promise<void> {
  const workflow = customWorkflowById(workflowId);
  const step = workflow?.steps.find((item) => item.id === stepId);
  if (!workflow || !step) return;
  try {
    await writeClipboard(step.body);
    const recent: CustomRecentItem = {
      id: `custom-recent-${crypto.randomUUID()}`,
      workflowId: workflow.id,
      workflowTitle: workflow.title,
      stepId: step.id,
      stepTitle: step.title,
      body: step.body,
      copiedAt: nowIso(),
      branchLabel: stepBranchLabel(step).text,
    };
    state.customRecentHistory = [recent, ...state.customRecentHistory].slice(0, 25);
    persistCustomRecentHistory(state.customRecentHistory);
    state.selectedRecentKey = `custom:${recent.id}`;
    setStatus(`已复制 workflow step：${step.title}`, "success");
    render();
  } catch (error) {
    setStatus(errorMessage(error), "error");
    render();
  }
}

async function copyCustomRecent(recentId: string): Promise<void> {
  const item = state.customRecentHistory.find((entry) => entry.id === recentId);
  if (!item) return;
  try {
    await writeClipboard(item.body);
    const replay = { ...item, id: `custom-recent-${crypto.randomUUID()}`, copiedAt: nowIso() };
    state.customRecentHistory = [replay, ...state.customRecentHistory].slice(0, 25);
    persistCustomRecentHistory(state.customRecentHistory);
    setStatus(`已重新复制：${item.stepTitle}`, "success");
    render();
  } catch (error) {
    setStatus(errorMessage(error), "error");
    render();
  }
}

function currentCategory(): Category | null {
  return categoryById(state.selectedCategoryId ?? "");
}

function currentPrompt(): Prompt | null {
  return promptById(state.selectedPromptId ?? "");
}

function currentWorkflowCard(): WorkflowCard | null {
  return visibleWorkflowCards().find((workflow) => workflow.key === state.selectedWorkflowKey) ?? null;
}

function currentBackendBundle(): TemplateBundle | null {
  const key = state.selectedWorkflowKey ?? "";
  if (!key.startsWith("backend:")) return null;
  return backendBundleById(key.replace(/^backend:/, ""));
}

function currentCustomWorkflow(): CustomWorkflow | null {
  const key = state.selectedWorkflowKey ?? "";
  if (!key.startsWith("custom:")) return null;
  return customWorkflowById(key.replace(/^custom:/, ""));
}

function currentWorkflowSteps(): Array<TemplateStep | CustomWorkflowStep> {
  const backend = currentBackendBundle();
  if (backend) return backendStepsForBundle(backend.id);
  const custom = currentCustomWorkflow();
  if (custom) return orderedCustomSteps(custom.steps);
  return [];
}

function currentWorkflowStep(): TemplateStep | CustomWorkflowStep | null {
  return currentWorkflowSteps().find((step) => step.id === state.selectedWorkflowStepId) ?? currentWorkflowSteps()[0] ?? null;
}

function currentBackendStep(): TemplateStep | null {
  const step = currentWorkflowStep();
  return step && isBackendStep(step) ? step : null;
}

function backendStepsForCurrentBundle(): TemplateStep[] {
  const bundle = currentBackendBundle();
  return bundle ? backendStepsForBundle(bundle.id) : [];
}

function customStepsForCurrentWorkflow(): CustomWorkflowStep[] {
  return currentCustomWorkflow() ? orderedCustomSteps(currentCustomWorkflow()!.steps) : [];
}

function currentRecentItem(): RecentListItem | null {
  return visibleRecentItems().find((item) => item.key === state.selectedRecentKey) ?? null;
}

function currentPreviewText(): string {
  const step = currentWorkflowStep();
  if (!step) return "";
  if (isBackendStep(step)) {
    return state.backendPreviewCache[step.id]?.renderedBody ?? step.promptBody;
  }
  return step.body;
}

function promptById(promptId: string): Prompt | null {
  return state.library?.prompts.find((prompt) => prompt.id === promptId) ?? null;
}

function promptExists(promptId: string): boolean {
  return Boolean(promptById(promptId));
}

function categoryById(categoryId: string): Category | null {
  return state.library?.categories.find((category) => category.id === categoryId) ?? null;
}

function profileById(profileId: string): TemplateProfile | null {
  return state.workflowSnapshot?.profiles.find((profile) => profile.id === profileId) ?? null;
}

function profileExists(profileId: string): boolean {
  return Boolean(profileById(profileId));
}

function currentProfile(): TemplateProfile | null {
  return state.selectedProfileId ? profileById(state.selectedProfileId) : null;
}

function backendBundleById(bundleId: string): TemplateBundle | null {
  return state.workflowSnapshot?.bundles.find((bundle) => bundle.id === bundleId) ?? null;
}

function backendStepById(stepId: string): TemplateStep | null {
  return state.workflowSnapshot?.steps.find((step) => step.id === stepId) ?? null;
}

function backendStepsForBundle(bundleId: string): TemplateStep[] {
  return (state.workflowSnapshot?.steps ?? [])
    .filter((step) => step.bundleId === bundleId)
    .sort((left, right) => left.recommendedOrder - right.recommendedOrder || left.title.localeCompare(right.title, "zh-CN"));
}

function variablesForStep(stepId: string): TemplateVariable[] {
  return (state.workflowSnapshot?.variables ?? [])
    .filter((variable) => variable.stepId === stepId)
    .sort((left, right) => left.sortOrder - right.sortOrder || left.label.localeCompare(right.label, "zh-CN"));
}

function visiblePrompts(): Prompt[] {
  const query = state.search.toLowerCase();
  const categoryId = state.selectedCategoryId;
  return (state.library?.prompts ?? [])
    .filter((prompt) => (categoryId ? prompt.categoryId === categoryId : true))
    .filter((prompt) => {
      if (!query) return true;
      return [prompt.title, prompt.body, prompt.categoryName, ...prompt.tags].join(" ").toLowerCase().includes(query);
    })
    .sort((left, right) => compareByRecent(left.lastCopiedAt ?? left.updatedAt, right.lastCopiedAt ?? right.updatedAt) || left.title.localeCompare(right.title, "zh-CN"));
}

function sortedCategories(): Category[] {
  return [...(state.library?.categories ?? [])].sort((left, right) => left.sortOrder - right.sortOrder || left.name.localeCompare(right.name, "zh-CN"));
}

function promptCountByCategory(categoryId: string): number {
  return (state.library?.prompts ?? []).filter((prompt) => prompt.categoryId === categoryId).length;
}

function visibleWorkflowCards(): WorkflowCard[] {
  const query = state.search.toLowerCase();
  const backendCards = (state.workflowSnapshot?.bundles ?? []).map<WorkflowCard>((bundle) => ({
    key: `backend:${bundle.id}`,
    source: "backend",
    title: bundle.title,
    description: bundle.description,
    stepCount: bundle.stepCount,
    updatedAt: bundle.updatedAt,
    tags: bundle.tags,
    badgeLabel: bundle.bundleKind === "official" ? "官方建议 Pack" : bundle.bundleKind === "personal_example" ? "个人示例 Pack" : "我的模板包",
    badgeTone: bundle.bundleKind === "official" ? "brand" : bundle.bundleKind === "personal_example" ? "accent" : "muted",
    isDraft: false,
  }));
  const customCards = state.customWorkflows.map<WorkflowCard>((workflow) => ({
    key: `custom:${workflow.id}`,
    source: "custom",
    title: workflow.title,
    description: workflow.description,
    stepCount: workflow.steps.length,
    updatedAt: workflow.updatedAt,
    tags: workflow.steps.flatMap((step) => step.tags).slice(0, 6),
    badgeLabel: workflow.status === "draft" ? "草稿 workflow" : "我的 workflow",
    badgeTone: workflow.status === "draft" ? "accent" : "muted",
    isDraft: workflow.status === "draft",
  }));
  return [...customCards, ...backendCards]
    .filter((workflow) => {
      if (!query) return true;
      return [workflow.title, workflow.description, ...workflow.tags].join(" ").toLowerCase().includes(query);
    })
    .sort((left, right) => compareByRecent(left.updatedAt, right.updatedAt) || left.title.localeCompare(right.title, "zh-CN"));
}

function visibleRecentItems(): RecentListItem[] {
  const query = state.search.toLowerCase();
  const items: RecentListItem[] = [
    ...(state.library?.recentHistory ?? []).map<RecentListItem>((item) => ({
      key: `clipboard:${item.id}`,
      source: "clipboard",
      title: item.title,
      subtitle: "最近复制的完整提示词 / 剪贴板内容",
      body: item.body,
      timestamp: item.lastSeenAt,
      raw: item,
    })),
    ...(state.workflowSnapshot?.recentRenders ?? []).map<RecentListItem>((item) => ({
      key: `backend-render:${item.id}`,
      source: "backend-workflow",
      title: item.stepTitle ?? item.bundleTitle ?? "workflow step",
      subtitle: item.bundleTitle ?? "workflow",
      body: item.renderedBody,
      timestamp: item.copiedAt,
      raw: item,
    })),
    ...state.customRecentHistory.map<RecentListItem>((item) => ({
      key: `custom:${item.id}`,
      source: "custom-workflow",
      title: item.stepTitle,
      subtitle: item.workflowTitle,
      body: item.body,
      timestamp: item.copiedAt,
      raw: item,
    })),
  ];
  return items
    .filter((item) => {
      if (!query) return true;
      return [item.title, item.subtitle, item.body].join(" ").toLowerCase().includes(query);
    })
    .sort((left, right) => compareByRecent(left.timestamp, right.timestamp));
}

function importableSkillCategories(): Category[] {
  return sortedCategories().filter((category) => /^cat-system-(beacon|omx|omc|rolo-dev)$/.test(category.id));
}

function importSourcePrompts(categoryId: string | null): Prompt[] {
  if (!categoryId) return [];
  return (state.library?.prompts ?? [])
    .filter((prompt) => prompt.categoryId === categoryId)
    .sort((left, right) => left.title.localeCompare(right.title, "zh-CN"));
}

function editorVisiblePrompts(categoryId: string | null): Prompt[] {
  const query = state.search.toLowerCase();
  return (state.library?.prompts ?? [])
    .filter((prompt) => (categoryId ? prompt.categoryId === categoryId : true))
    .filter((prompt) => {
      if (!query) return true;
      return [prompt.title, prompt.body, prompt.categoryName, ...prompt.tags].join(" ").toLowerCase().includes(query);
    })
    .sort((left, right) => left.title.localeCompare(right.title, "zh-CN"));
}

function editorOrderedSteps(): CustomWorkflowStep[] {
  return state.editor ? orderedCustomSteps(state.editor.steps) : [];
}

function editorCurrentStep(): CustomWorkflowStep | null {
  return state.editor?.steps.find((step) => step.id === state.editor?.selectedStepId) ?? state.editor?.steps[0] ?? null;
}

function editorCurrentCategory(): Category | null {
  return categoryById(state.editor?.sourceCategoryId ?? "");
}

function customWorkflowById(workflowId: string): CustomWorkflow | null {
  return state.customWorkflows.find((workflow) => workflow.id === workflowId) ?? null;
}

function existingWorkflow(workflowId: string | null): CustomWorkflow | null {
  return workflowId ? customWorkflowById(workflowId) : null;
}

function orderedCustomSteps(steps: CustomWorkflowStep[]): CustomWorkflowStep[] {
  const sorted = [...steps].sort((left, right) => left.order - right.order || left.title.localeCompare(right.title, "zh-CN"));
  const output: CustomWorkflowStep[] = [];
  const used = new Set<string>();
  for (const step of sorted.filter((item) => item.branchType !== "branch")) {
    output.push(step);
    used.add(step.id);
    const branches = sorted.filter((candidate) => candidate.branchType === "branch" && candidate.branchParentId === step.id);
    for (const branch of branches) {
      output.push(branch);
      used.add(branch.id);
    }
  }
  for (const remaining of sorted) {
    if (!used.has(remaining.id)) {
      output.push(remaining);
    }
  }
  return output;
}

function stepIndexLabel(step: TemplateStep | CustomWorkflowStep): string {
  const ordered = currentWorkflowSteps();
  const index = ordered.findIndex((candidate) => candidate.id === step.id);
  if (index < 0) return "-";
  if (isBackendStep(step)) {
    return String(step.recommendedOrder + 1);
  }
  const customStep = step as CustomWorkflowStep;
  if (customStep.branchType === "branch") {
    const parentIndex = ordered.findIndex((candidate) => candidate.id === customStep.branchParentId);
    return parentIndex >= 0 ? `${parentIndex + 1}B` : `${index + 1}B`;
  }
  return String(index + 1);
}

function stepBranchLabel(step: TemplateStep | CustomWorkflowStep): { text: string; tone: "brand" | "accent" | "muted" | "ghost" } {
  if (isBackendStep(step)) {
    if (step.branchKey && step.branchKey !== "main") {
      return { text: step.branchLabel ?? "支线", tone: step.branchKey === "closure" ? "muted" : "accent" };
    }
    return { text: "主线", tone: "brand" };
  }
  const customStep = step as CustomWorkflowStep;
  if (customStep.branchType === "branch") {
    return { text: customStep.branchLabel || "支线", tone: "accent" };
  }
  if (customStep.branchType === "closure") {
    return { text: "收口", tone: "muted" };
  }
  return { text: "主线", tone: "brand" };
}

function nextStepSummary(step: TemplateStep | CustomWorkflowStep): string {
  const ordered = currentWorkflowSteps();
  const index = ordered.findIndex((candidate) => candidate.id === step.id);
  const next = index >= 0 ? ordered[index + 1] : null;
  return next ? next.title : "流程结束";
}

function previousWorkflowStep(stepId: string): TemplateStep | CustomWorkflowStep | null {
  const ordered = currentWorkflowSteps();
  const index = ordered.findIndex((candidate) => candidate.id === stepId);
  return index > 0 ? ordered[index - 1] : null;
}

function isBackendStep(step: TemplateStep | CustomWorkflowStep): step is TemplateStep {
  return "bundleId" in step;
}

function stepFromPrompt(prompt: Prompt, order: number): CustomWorkflowStep {
  return {
    id: `step-${crypto.randomUUID()}`,
    sourcePromptId: prompt.id,
    sourceBundleId: null,
    sourceStepId: null,
    title: prompt.title,
    description: `引用自分类：${prompt.categoryName}`,
    body: prompt.body,
    branchType: "main",
    branchParentId: null,
    branchLabel: "",
    order,
    categoryId: prompt.categoryId,
    categoryName: prompt.categoryName,
    tags: [...prompt.tags],
    triggerLabel: "直接复制",
    copyLabel: "完整提示词",
  };
}

function stepFromBackendStep(step: TemplateStep, order: number): CustomWorkflowStep {
  const branchType: CustomStepKind = step.branchKey && step.branchKey !== "main"
    ? (step.branchKey === "closure" ? "closure" : "branch")
    : "main";
  return {
    id: `step-${crypto.randomUUID()}`,
    sourcePromptId: null,
    sourceBundleId: step.bundleId,
    sourceStepId: step.id,
    title: step.title,
    description: step.description,
    body: step.promptBody,
    branchType,
    branchParentId: null,
    branchLabel: step.branchLabel ?? (branchType === "branch" ? "支线" : branchType === "closure" ? "收口" : ""),
    order,
    categoryId: null,
    categoryName: "workflow pack",
    tags: [],
    triggerLabel: step.triggerType,
    copyLabel: step.copyMode,
  };
}

function emptyEditorState(): WorkflowEditorState {
  return {
    workflowId: null,
    title: "新建工作流",
    description: "",
    entryStepId: null,
    sourceCategoryId: state.selectedCategoryId,
    selectedStepId: null,
    replaceStepId: null,
    steps: [],
    statusOnSave: "draft",
    dirty: false,
  };
}

function editorFromCustomWorkflow(workflow: CustomWorkflow): WorkflowEditorState {
  return {
    workflowId: workflow.id,
    title: workflow.title,
    description: workflow.description,
    entryStepId: workflow.entryStepId,
    sourceCategoryId: workflow.steps[0]?.categoryId ?? state.selectedCategoryId,
    selectedStepId: workflow.steps[0]?.id ?? null,
    replaceStepId: null,
    statusOnSave: workflow.status,
    dirty: false,
    steps: workflow.steps.map((step) => ({ ...step, tags: [...step.tags] })),
  };
}

function upsertCustomWorkflow(workflow: CustomWorkflow): void {
  const index = state.customWorkflows.findIndex((item) => item.id === workflow.id);
  if (index >= 0) {
    state.customWorkflows.splice(index, 1, workflow);
  } else {
    state.customWorkflows.unshift(workflow);
  }
}

function updateEditorStep(stepId: string, updater: (step: CustomWorkflowStep) => void): void {
  if (!state.editor) return;
  const target = state.editor.steps.find((step) => step.id === stepId);
  if (!target) return;
  updater(target);
  state.editor.dirty = true;
}

function reindexSteps(steps: CustomWorkflowStep[]): CustomWorkflowStep[] {
  return steps.map((step, index) => ({ ...step, order: index }));
}

function draftFromProfile(profile: TemplateProfile): ProfileDraft {
  return {
    id: profile.id,
    title: profile.title,
    scope: profile.scope,
    repoPath: profile.repoPath,
    defaults: { ...profile.defaults },
  };
}

function emptyProfileDraft(): ProfileDraft {
  return {
    id: null,
    title: "",
    scope: "global",
    repoPath: "",
    defaults: PROFILE_KEYS.reduce<Record<string, string>>((accumulator, key) => {
      accumulator[key] = "";
      return accumulator;
    }, {}),
  };
}

function emptySettingsDraft(): SettingsDraft {
  return {
    pickerHotkey: "Alt+Space",
    saveHotkey: "Ctrl+Alt+S",
    defaultCategoryId: sortedCategories()[0]?.id ?? "",
  };
}

function loadCustomWorkflows(): CustomWorkflow[] {
  return safeJsonParse<CustomWorkflow[]>(window.localStorage.getItem(STORAGE_KEYS.customWorkflows), []).map((workflow) => ({
    ...workflow,
    steps: workflow.steps.map((step) => ({ ...step, tags: [...(step.tags ?? [])] })),
  }));
}

function loadCustomRecentHistory(): CustomRecentItem[] {
  return safeJsonParse<CustomRecentItem[]>(window.localStorage.getItem(STORAGE_KEYS.customRecentHistory), []);
}

function persistCustomWorkflows(workflows: CustomWorkflow[]): void {
  window.localStorage.setItem(STORAGE_KEYS.customWorkflows, JSON.stringify(workflows));
}

function persistCustomRecentHistory(items: CustomRecentItem[]): void {
  window.localStorage.setItem(STORAGE_KEYS.customRecentHistory, JSON.stringify(items));
}

function safeJsonParse<T>(raw: string | null, fallback: T): T {
  if (!raw) return fallback;
  try {
    return JSON.parse(raw) as T;
  } catch {
    return fallback;
  }
}

function splitTags(raw: string): string[] {
  return raw
    .split(",")
    .map((item) => item.trim())
    .filter(Boolean);
}

function toggleSelection(values: string[], nextValue: string, checked: boolean): void {
  const existingIndex = values.indexOf(nextValue);
  if (checked && existingIndex < 0) {
    values.push(nextValue);
  }
  if (!checked && existingIndex >= 0) {
    values.splice(existingIndex, 1);
  }
}

function datasetRequired(value: string | undefined): string {
  return value ?? "";
}

function compareByRecent(left: string, right: string): number {
  return new Date(right).getTime() - new Date(left).getTime();
}

function relativeTime(value: string): string {
  const timestamp = new Date(value).getTime();
  if (!Number.isFinite(timestamp)) return value;
  const diff = Date.now() - timestamp;
  const minutes = Math.round(diff / 60000);
  if (minutes < 1) return "刚刚";
  if (minutes < 60) return `${minutes} 分钟前`;
  const hours = Math.round(minutes / 60);
  if (hours < 24) return `${hours} 小时前`;
  const days = Math.round(hours / 24);
  if (days < 7) return `${days} 天前`;
  return new Date(value).toLocaleDateString("zh-CN");
}

function nowIso(): string {
  return new Date().toISOString();
}

function renderEmpty(title: string, body: string): string {
  return `<div class="empty-state"><strong>${escapeHtml(title)}</strong><p>${escapeHtml(body)}</p></div>`;
}

function setStatus(message: string, tone: StatusTone = "info"): void {
  state.status = { message, tone };
}

async function writeClipboard(text: string): Promise<void> {
  if (navigator.clipboard?.writeText) {
    await navigator.clipboard.writeText(text);
    return;
  }
  const area = document.createElement("textarea");
  area.value = text;
  area.style.position = "fixed";
  area.style.opacity = "0";
  document.body.appendChild(area);
  area.focus();
  area.select();
  document.execCommand("copy");
  document.body.removeChild(area);
}

function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "发生未知错误";
}

function escapeHtml(value: string): string {
  return String(value)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/\"/g, "&quot;")
    .replace(/'/g, "&#39;");
}
