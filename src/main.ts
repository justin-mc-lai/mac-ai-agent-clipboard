import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

type PromptSource = "built_in" | "user_saved";
type TabId = "recent" | `category:${string}`;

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

type Prompt = {
  id: string;
  title: string;
  body: string;
  categoryId: string;
  categoryName: string;
  tags: string[];
  favorite: boolean;
  source: PromptSource;
  sourcePromptId?: string | null;
  isHidden: boolean;
  usageCount: number;
  duplicateHits: number;
  updatedAt: string;
  lastCopiedAt?: string | null;
};

type Category = {
  id: string;
  name: string;
  source: string;
  isDeletable: boolean;
};

type AppSettings = {
  pickerHotkey: string;
  saveHotkey: string;
  defaultCategoryId: string;
  builtInSeedVersion: string;
};

type ClipboardDraft = {
  title: string;
  body: string;
  categoryId: string;
  tags: string[];
  favorite: boolean;
};

type LibrarySnapshot = {
  recentHistory: ClipboardHistoryItem[];
  prompts: Prompt[];
  categories: Category[];
  settings: AppSettings;
};

type SavePromptOutcome = {
  status: "created" | "deduped";
  prompt: Prompt;
};

type UpdatePromptInput = {
  id: string;
  title: string;
  body: string;
  categoryId: string;
  tags: string[];
  favorite: boolean;
};

const OPEN_SAVE_DRAFT_EVENT = "shell:open-save-draft";
const OPEN_SETTINGS_EVENT = "shell:open-settings";
const LIBRARY_CHANGED_EVENT = "shell:library-changed";
const DEFAULT_STATUS = "应用运行期间会自动记录新的 Command+C 文本，按内容去重存储在本地。";

const state = {
  snapshot: undefined as LibrarySnapshot | undefined,
  activeTab: "recent" as TabId,
  search: "",
  sidebarOpen: true,
  saveMode: "create" as "create" | "edit",
  editingPromptId: "",
};

const appShellEl = document.querySelector<HTMLElement>(".app-shell")!;
const sidebarEl = document.querySelector<HTMLElement>(".sidebar")!;
const sidebarBackdropEl = document.querySelector<HTMLElement>("#sidebar-backdrop")!;
const tabStripEl = document.querySelector<HTMLElement>("#tab-strip")!;
const listEl = document.querySelector<HTMLElement>("#prompt-list")!;
const listTitleEl = document.querySelector<HTMLElement>("#list-title")!;
const listLabelEl = document.querySelector<HTMLElement>("#active-tab-label")!;
const listSummaryEl = document.querySelector<HTMLElement>("#list-summary")!;
const searchEl = document.querySelector<HTMLInputElement>("#search-input")!;
const toggleSidebarEl = document.querySelector<HTMLButtonElement>("#toggle-sidebar")!;
const savePanelEl = document.querySelector<HTMLDialogElement>("#save-panel")!;
const settingsPanelEl = document.querySelector<HTMLDialogElement>("#settings-panel")!;
const categoryPanelEl = document.querySelector<HTMLDialogElement>("#category-panel")!;
const statusEl = document.querySelector<HTMLElement>("#status-text")!;
const saveFormEl = document.querySelector<HTMLFormElement>("#save-form")!;
const settingsFormEl = document.querySelector<HTMLFormElement>("#settings-form")!;
const categoryNameEl = document.querySelector<HTMLInputElement>("#new-category-name")!;
const categoriesListEl = document.querySelector<HTMLElement>("#settings-categories")!;
const narrowSidebarMedia = window.matchMedia("(max-width: 1120px)");

async function run() {
  wireEvents();
  renderSidebarState();
  await refreshSnapshot();
  await bindShellEvents();
}

function wireEvents() {
  searchEl.addEventListener("input", () => {
    state.search = searchEl.value.trim();
    renderList();
  });

  toggleSidebarEl.addEventListener("click", () => {
    state.sidebarOpen = !state.sidebarOpen;
    renderSidebarState();
  });
  sidebarBackdropEl.addEventListener("click", () => {
    if (!narrowSidebarMedia.matches) return;
    state.sidebarOpen = false;
    renderSidebarState();
  });
  narrowSidebarMedia.addEventListener("change", () => {
    renderSidebarState();
  });
  window.addEventListener("keydown", (event) => {
    if (event.key !== "Escape") return;
    if (!narrowSidebarMedia.matches || !state.sidebarOpen) return;
    state.sidebarOpen = false;
    renderSidebarState();
  });

  document.querySelector("#open-save-panel")?.addEventListener("click", () => {
    void openSavePanel();
  });
  document.querySelector("#open-settings")?.addEventListener("click", () => {
    settingsPanelEl.showModal();
  });
  document.querySelector("#close-settings")?.addEventListener("click", () => {
    settingsPanelEl.close();
  });
  document.querySelector("#open-category-panel")?.addEventListener("click", () => {
    categoryPanelEl.showModal();
  });
  document.querySelector("#close-category-panel")?.addEventListener("click", () => {
    categoryPanelEl.close();
  });
  document.querySelector("#cancel-save")?.addEventListener("click", () => {
    savePanelEl.close();
  });

  saveFormEl.addEventListener("submit", async (event) => {
    event.preventDefault();
    await submitSaveForm();
  });

  settingsFormEl.addEventListener("submit", async (event) => {
    event.preventDefault();
    await submitSettings();
  });

  document.querySelector("#create-category")?.addEventListener("click", async () => {
    const name = categoryNameEl.value.trim();
    if (!name) return;
    try {
      const category = await invoke<Category>("create_category", { name });
      categoryNameEl.value = "";
      state.activeTab = `category:${category.id}`;
      await refreshSnapshot(false);
      toast(`已创建分类：${name}`);
    } catch (error) {
      toast(errorMessage(error));
    }
  });
}

function renderSidebarState() {
  const isNarrow = narrowSidebarMedia.matches;
  const sidebarVisible = state.sidebarOpen;
  appShellEl.classList.toggle("is-narrow", isNarrow);
  appShellEl.classList.toggle("is-sidebar-open", sidebarVisible);
  appShellEl.classList.toggle("is-sidebar-collapsed", !sidebarVisible && !isNarrow);
  appShellEl.classList.toggle("is-sidebar-drawer-open", sidebarVisible && isNarrow);

  toggleSidebarEl.textContent = sidebarVisible ? "收起信息侧栏" : "打开信息侧栏";
  toggleSidebarEl.setAttribute("aria-expanded", String(sidebarVisible));
  toggleSidebarEl.setAttribute("aria-controls", "app-info-sidebar");

  sidebarEl.id = "app-info-sidebar";
  sidebarEl.hidden = !sidebarVisible;
  sidebarEl.toggleAttribute("inert", !sidebarVisible);
  sidebarEl.setAttribute("aria-hidden", String(!sidebarVisible));

  const drawerVisible = isNarrow && sidebarVisible;
  sidebarBackdropEl.hidden = !drawerVisible;
  sidebarBackdropEl.setAttribute("aria-hidden", String(!drawerVisible));
  document.body.style.overflow = drawerVisible ? "hidden" : "";
}

async function bindShellEvents() {
  await listen<ClipboardDraft>(OPEN_SAVE_DRAFT_EVENT, async (event) => {
    openSavePanelWithDraft(event.payload);
  });

  await listen(OPEN_SETTINGS_EVENT, async () => {
    settingsPanelEl.showModal();
  });

  await listen(LIBRARY_CHANGED_EVENT, async () => {
    await refreshSnapshot(false);
  });
}

async function refreshSnapshot(resetTab = true) {
  const snapshot = await invoke<LibrarySnapshot>("load_library_snapshot", {
    filters: {
      query: null,
      categoryId: null,
      view: "all",
    },
  });

  state.snapshot = snapshot;
  if (
    resetTab ||
    (activeCategoryId() &&
      !snapshot.categories.some((category) => category.id === activeCategoryId()))
  ) {
    state.activeTab = "recent";
  }

  renderTabs();
  renderSettings();
  renderCategories();
  renderList();
}

function renderTabs() {
  const snapshot = state.snapshot;
  if (!snapshot) return;

  const tabs = [
    {
      id: "recent" as TabId,
      label: "最近使用",
      count: snapshot.recentHistory.length,
    },
    ...snapshot.categories.map((category) => ({
      id: `category:${category.id}` as TabId,
      label: category.name,
      count: categoryPrompts(category.id).length,
    })),
  ];

  tabStripEl.innerHTML = tabs
    .map(
      (tab) => `
        <button class="tab-chip ${tab.id === state.activeTab ? "is-active" : ""}" data-tab-id="${tab.id}">
          <span>${escapeHtml(tab.label)}</span>
          <strong>${String(tab.count).padStart(2, "0")}</strong>
        </button>
      `,
    )
    .join("");

  tabStripEl.querySelectorAll<HTMLElement>("[data-tab-id]").forEach((element) => {
    element.addEventListener("click", () => {
      const tabId = element.dataset.tabId as TabId;
      if (!tabId) return;
      state.activeTab = tabId;
      renderList();
    });
  });
}

function renderList() {
  const snapshot = state.snapshot;
  if (!snapshot) return;

  if (state.activeTab === "recent") {
    const items = filteredRecentHistory();
    listLabelEl.textContent = "Recent History";
    listTitleEl.textContent = "最近使用";
    listSummaryEl.textContent = `${items.length} 条去重后的复制记录`;
    listEl.innerHTML = items.length
      ? items.map(renderHistoryCard).join("")
      : renderEmptyState(
          "最近历史为空",
          "应用保持运行后，新复制的文本会自动进入这里。相同内容只保留一条。",
        );

    listEl.querySelectorAll<HTMLElement>("[data-history-id]").forEach((element) => {
      element.addEventListener("click", (event) => {
        if ((event.target as HTMLElement).closest("[data-row-action]")) return;
        const historyId = element.dataset.historyId ?? "";
        void copyHistoryItem(historyId);
      });
    });

    listEl.querySelectorAll<HTMLElement>("[data-save-history-id]").forEach((element) => {
      element.addEventListener("click", (event) => {
        event.stopPropagation();
        const historyId = element.dataset.saveHistoryId ?? "";
        const item = snapshot.recentHistory.find((entry) => entry.id === historyId);
        if (item) {
          openSavePanelWithDraft({
            title: item.title,
            body: item.body,
            categoryId: activeCategoryId() ?? snapshot.settings.defaultCategoryId,
            tags: [],
            favorite: false,
          });
        }
      });
    });

    return;
  }

  const category = activeCategory();
  const prompts = filteredCategoryPrompts();
  listLabelEl.textContent = "Saved Category";
  listTitleEl.textContent = category?.name ?? "分类";
  listSummaryEl.textContent = `${prompts.length} 条分类内容，点击即可替换当前剪贴板`;
  listEl.innerHTML = prompts.length
    ? prompts.map(renderPromptCard).join("")
    : renderEmptyState(
        "该分类还没有内容",
        "先在最近历史中选择一条内容并保存到这个分类，或直接保存当前剪贴板。",
      );

  listEl.querySelectorAll<HTMLElement>("[data-prompt-id]").forEach((element) => {
    element.addEventListener("click", (event) => {
      if ((event.target as HTMLElement).closest("[data-row-action]")) return;
      const promptId = element.dataset.promptId ?? "";
      void copyPrompt(promptId);
    });
  });

  listEl.querySelectorAll<HTMLElement>("[data-edit-prompt-id]").forEach((element) => {
    element.addEventListener("click", (event) => {
      event.stopPropagation();
      const prompt = userSavedPrompts().find((entry) => entry.id === element.dataset.editPromptId);
      if (prompt) {
        openEditPanel(prompt);
      }
    });
  });

  listEl.querySelectorAll<HTMLElement>("[data-delete-prompt-id]").forEach((element) => {
    element.addEventListener("click", (event) => {
      event.stopPropagation();
      const promptId = element.dataset.deletePromptId ?? "";
      void deletePrompt(promptId);
    });
  });

  listEl.querySelectorAll<HTMLElement>("[data-save-copy-prompt-id]").forEach((element) => {
    element.addEventListener("click", async (event) => {
      event.stopPropagation();
      const promptId = element.dataset.saveCopyPromptId ?? "";
      try {
        await invoke("save_builtin_as_user_prompt", { promptId });
        toast("已另存为我的版本");
        await refreshSnapshot(false);
      } catch (error) {
        toast(errorMessage(error));
      }
    });
  });

  listEl.querySelectorAll<HTMLElement>("[data-hide-prompt-id]").forEach((element) => {
    element.addEventListener("click", async (event) => {
      event.stopPropagation();
      const promptId = element.dataset.hidePromptId ?? "";
      try {
        await invoke("hide_builtin_prompt", { promptId });
        toast("已隐藏内置提示词");
        await refreshSnapshot(false);
      } catch (error) {
        toast(errorMessage(error));
      }
    });
  });
}

function renderSettings() {
  const snapshot = state.snapshot;
  if (!snapshot) return;

  (document.querySelector<HTMLInputElement>("#picker-hotkey")!).value = snapshot.settings.pickerHotkey;
  (document.querySelector<HTMLInputElement>("#save-hotkey")!).value = snapshot.settings.saveHotkey;
  (document.querySelector<HTMLSelectElement>("#default-category")!).innerHTML = snapshot.categories
    .map(
      (category) =>
        `<option value="${category.id}" ${category.id === snapshot.settings.defaultCategoryId ? "selected" : ""}>${escapeHtml(category.name)}</option>`,
    )
    .join("");
}

function renderCategories() {
  const snapshot = state.snapshot;
  if (!snapshot) return;

  const counts = new Map<string, number>();
  (state.snapshot?.prompts ?? []).forEach((prompt) => {
    counts.set(prompt.categoryId, (counts.get(prompt.categoryId) ?? 0) + 1);
  });

  categoriesListEl.innerHTML = snapshot.categories
    .map((category) => renderCategoryRow(category, counts.get(category.id) ?? 0))
    .join("");

  categoriesListEl.querySelectorAll<HTMLElement>("[data-delete-category-id]").forEach((element) => {
    element.addEventListener("click", async () => {
      const categoryId = element.dataset.deleteCategoryId ?? "";
      const categoryName = element.dataset.categoryName ?? "该分类";
      await deleteCategory(categoryId, categoryName);
    });
  });
}

async function copyHistoryItem(historyId: string) {
  try {
    await invoke("copy_history_item_to_clipboard", { historyId });
    toast("已替换当前剪贴板");
    await refreshSnapshot(false);
  } catch (error) {
    toast(errorMessage(error));
  }
}

async function copyPrompt(promptId: string) {
  try {
    await invoke("copy_prompt_to_clipboard", { promptId });
    toast("已替换当前剪贴板");
    await refreshSnapshot(false);
  } catch (error) {
    toast(errorMessage(error));
  }
}

async function deletePrompt(promptId: string) {
  if (!window.confirm("删除后不可恢复，继续吗？")) return;
  try {
    await invoke("delete_user_prompt", { promptId });
    toast("已删除内容");
    await refreshSnapshot(false);
  } catch (error) {
    toast(errorMessage(error));
  }
}

async function deleteCategory(categoryId: string, categoryName: string) {
  if (!categoryId) return;
  if (!window.confirm(`确认删除分类「${categoryName}」？`)) return;
  try {
    await invoke("delete_category", { categoryId });
    toast(`已删除分类：${categoryName}`);
    await refreshSnapshot(false);
  } catch (error) {
    toast(errorMessage(error));
  }
}

async function openSavePanel() {
  try {
    const draft = await invoke<ClipboardDraft>("prepare_clipboard_draft");
    openSavePanelWithDraft({
      ...draft,
      categoryId: activeCategoryId() ?? draft.categoryId,
    });
  } catch (error) {
    toast(errorMessage(error));
  }
}

function openSavePanelWithDraft(draft: ClipboardDraft) {
  state.saveMode = "create";
  state.editingPromptId = "";
  fillSaveForm(draft);
  savePanelEl.showModal();
}

function openEditPanel(prompt: Prompt) {
  state.saveMode = "edit";
  state.editingPromptId = prompt.id;
  fillSaveForm({
    title: prompt.title,
    body: prompt.body,
    categoryId: prompt.categoryId,
    tags: prompt.tags,
    favorite: prompt.favorite,
  });
  savePanelEl.showModal();
}

function fillSaveForm(draft: ClipboardDraft) {
  const categories = state.snapshot?.categories ?? [];
  (document.querySelector<HTMLElement>("#save-mode-label")!).textContent =
    state.saveMode === "create" ? "保存内容到分类" : "编辑分类内容";

  const categoryEl = document.querySelector<HTMLSelectElement>("#save-category")!;
  categoryEl.innerHTML = categories
    .map(
      (category) =>
        `<option value="${category.id}" ${category.id === draft.categoryId ? "selected" : ""}>${escapeHtml(category.name)}</option>`,
    )
    .join("");

  (document.querySelector<HTMLInputElement>("#save-title")!).value = draft.title;
  (document.querySelector<HTMLTextAreaElement>("#save-body")!).value = draft.body;
  (document.querySelector<HTMLInputElement>("#save-tags")!).value = draft.tags.join(", ");
  (document.querySelector<HTMLInputElement>("#save-favorite")!).checked = draft.favorite;
}

async function submitSaveForm() {
  const payload: ClipboardDraft = {
    title: (document.querySelector<HTMLInputElement>("#save-title")!).value.trim(),
    body: (document.querySelector<HTMLTextAreaElement>("#save-body")!).value,
    categoryId: (document.querySelector<HTMLSelectElement>("#save-category")!).value,
    tags: parseTags((document.querySelector<HTMLInputElement>("#save-tags")!).value),
    favorite: (document.querySelector<HTMLInputElement>("#save-favorite")!).checked,
  };

  try {
    if (state.saveMode === "edit" && state.editingPromptId) {
      await invoke("update_user_prompt", {
        input: {
          id: state.editingPromptId,
          ...payload,
        } satisfies UpdatePromptInput,
      });
      toast("已更新分类内容");
    } else {
      const outcome = await invoke<SavePromptOutcome>("save_prompt_with_body", { payload });
      toast(outcome.status === "deduped" ? "命中重复内容，已更新原记录" : "已保存到分类");
    }

    savePanelEl.close();
    if (payload.categoryId) {
      state.activeTab = `category:${payload.categoryId}`;
    }
    await refreshSnapshot(false);
  } catch (error) {
    toast(errorMessage(error));
  }
}

async function submitSettings() {
  try {
    await invoke("update_settings", {
      update: {
        pickerHotkey: (document.querySelector<HTMLInputElement>("#picker-hotkey")!).value.trim(),
        saveHotkey: (document.querySelector<HTMLInputElement>("#save-hotkey")!).value.trim(),
        defaultCategoryId: (document.querySelector<HTMLSelectElement>("#default-category")!).value,
      },
    });
    settingsPanelEl.close();
    toast("设置已更新");
    await refreshSnapshot(false);
  } catch (error) {
    toast(errorMessage(error));
  }
}

function userSavedPrompts() {
  return (state.snapshot?.prompts ?? []).filter((prompt) => prompt.source === "user_saved");
}

function filteredRecentHistory() {
  const query = state.search.toLowerCase();
  return (state.snapshot?.recentHistory ?? []).filter((item) => {
    if (!query) return true;
    return item.title.toLowerCase().includes(query) || item.body.toLowerCase().includes(query);
  });
}

function filteredCategoryPrompts() {
  const categoryId = activeCategoryId();
  const query = state.search.toLowerCase();
  return categoryPrompts(categoryId)
    .filter((prompt) => {
      if (!query) return true;
      return (
        prompt.title.toLowerCase().includes(query) ||
        prompt.body.toLowerCase().includes(query) ||
        prompt.tags.some((tag) => tag.toLowerCase().includes(query))
      );
    })
    .sort(compareCategoryPrompts);
}

function categoryPrompts(categoryId: string | null) {
  if (!categoryId) return [];
  return (state.snapshot?.prompts ?? []).filter((prompt) => prompt.categoryId === categoryId);
}

function compareCategoryPrompts(left: Prompt, right: Prompt) {
  return Number(right.favorite) - Number(left.favorite) ||
    right.updatedAt.localeCompare(left.updatedAt) ||
    left.title.localeCompare(right.title, "zh-Hans-CN");
}

function activeCategoryId() {
  return state.activeTab.startsWith("category:") ? state.activeTab.slice("category:".length) : null;
}

function activeCategory() {
  const categoryId = activeCategoryId();
  return state.snapshot?.categories.find((category) => category.id === categoryId);
}

function renderHistoryCard(item: ClipboardHistoryItem) {
  return `
    <article class="item-card item-card--history" data-history-id="${item.id}">
      <div class="item-main">
        <div class="item-topline">
          <strong>${escapeHtml(item.title)}</strong>
          <span>${formatDate(item.lastSeenAt)}</span>
        </div>
        <p class="item-preview">${escapeHtml(previewText(item.body))}</p>
        <div class="item-meta">
          <span>去重后保留</span>
          <span>${item.seenCount} 次命中</span>
        </div>
      </div>
      <div class="item-actions">
        <button data-row-action data-save-history-id="${item.id}" class="secondary">存入分类</button>
      </div>
    </article>
  `;
}

function renderPromptCard(prompt: Prompt) {
  const actions =
    prompt.source === "built_in"
      ? `
        <button data-row-action data-save-copy-prompt-id="${prompt.id}" class="secondary">另存</button>
        <button data-row-action data-hide-prompt-id="${prompt.id}" class="secondary">隐藏</button>
      `
      : `
        <button data-row-action data-edit-prompt-id="${prompt.id}" class="secondary">编辑</button>
        <button data-row-action data-delete-prompt-id="${prompt.id}" class="secondary">删除</button>
      `;
  return `
    <article class="item-card" data-prompt-id="${prompt.id}">
      <div class="item-main">
        <div class="item-topline">
          <strong>${escapeHtml(prompt.title)}</strong>
          <span>${prompt.lastCopiedAt ? `最近替换 ${formatDate(prompt.lastCopiedAt)}` : `更新于 ${formatDate(prompt.updatedAt)}`}</span>
        </div>
        <p class="item-preview">${escapeHtml(previewText(prompt.body))}</p>
        <div class="item-meta">
          <span>${prompt.tags.length ? prompt.tags.map(escapeHtml).join(" / ") : "未设置标签"}</span>
          <span>${prompt.usageCount} 次回贴</span>
        </div>
      </div>
      <div class="item-actions">
        ${actions}
      </div>
    </article>
  `;
}

function renderCategoryRow(category: Category, promptCount: number) {
  const deletionHint =
    category.source === "system" || !category.isDeletable
      ? "系统分类不可删除"
      : promptCount > 0
        ? `含 ${promptCount} 条内容，删除前需先迁移或清空`
        : "空分类，可直接删除";
  const actions =
    category.source === "system" || !category.isDeletable
      ? `<span class="category-state">不可删除</span>`
      : `<button type="button" class="secondary" data-delete-category-id="${category.id}" data-category-name="${escapeHtml(category.name)}">删除</button>`;
  return `
    <div class="category-row">
      <div class="category-copy">
        <strong>${escapeHtml(category.name)}</strong>
        <span>${category.source === "system" ? "系统分类" : "自定义分类"}</span>
        <p class="category-note">${escapeHtml(deletionHint)}</p>
      </div>
      <div class="category-actions">
        <span>${String(promptCount).padStart(2, "0")} 条</span>
        ${actions}
      </div>
    </div>
  `;
}

function renderEmptyState(title: string, description: string) {
  return `
    <div class="empty-state">
      <p class="eyebrow">Empty</p>
      <h3>${escapeHtml(title)}</h3>
      <p>${escapeHtml(description)}</p>
    </div>
  `;
}

function parseTags(raw: string) {
  return raw
    .split(",")
    .map((tag) => tag.trim())
    .filter(Boolean);
}

function previewText(value: string) {
  const normalized = value.replace(/\s+/g, " ").trim();
  return normalized.length > 140 ? `${normalized.slice(0, 140)}…` : normalized;
}

function formatDate(value: string) {
  return new Intl.DateTimeFormat("zh-CN", {
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  }).format(new Date(value));
}

function toast(message: string) {
  statusEl.textContent = message;
  window.clearTimeout((toast as typeof toast & { timer?: number }).timer);
  (toast as typeof toast & { timer?: number }).timer = window.setTimeout(() => {
    statusEl.textContent = DEFAULT_STATUS;
  }, 2600);
}

function errorMessage(error: unknown) {
  if (typeof error === "string" && error.trim()) return error;
  if (error instanceof Error && error.message.trim()) return error.message;
  if (typeof error === "object" && error && "message" in error) {
    const message = String((error as { message?: unknown }).message ?? "").trim();
    if (message) return message;
  }
  return "操作失败，请重试";
}

function escapeHtml(value: string) {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

void run();
