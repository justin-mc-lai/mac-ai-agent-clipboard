use std::cmp::Ordering;
use std::path::Path;

use anyhow::{anyhow, Context, Result};
use arboard::Clipboard;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde_json::json;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager};
use time::{format_description::well_known::Rfc3339, OffsetDateTime};
use uuid::Uuid;

use crate::imported_skill_prompts::{imported_skill_categories, imported_skill_prompts};
use crate::models::{
    AppCapabilities, AppSettings, Category, ClipboardDraftPayload, ClipboardHistoryItem,
    CopyPromptOutcome, CopyRenderedStepOutcome, CreateWorkflowFromPromptsInput, LibrarySnapshot,
    PickerView, Prompt, PromptFilters, PromptSource, RenderHistoryItem, RenderPreview,
    SaveBundleVariantInput, SaveProfileInput, SavePromptDraft, SavePromptOutcome, SettingsUpdate,
    TemplateBundle, TemplateBundleDetail, TemplateProfile, TemplateStep, TemplateVariable,
    UpdateProfileInput, UpdatePromptInput, UpdateUserBundleInput, WorkflowWorkspaceSnapshot,
};
use crate::workflow;

const BUILT_IN_SEED_VERSION: &str = "v0.2.1";
// workflow schema: template_bundles, template_steps, template_variables, template_profiles, rendered_history, parent_step_id, branch_key, next_steps_json

const SYSTEM_CATEGORIES: &[(&str, &str, &str)] = &[
    ("cat-system-general", "general", "通用"),
    ("cat-system-writing", "writing", "写作润色"),
    ("cat-system-summary", "summary", "总结提炼"),
    ("cat-system-translation", "translation", "翻译"),
    ("cat-system-code", "code", "代码"),
    ("cat-system-product", "product", "产品"),
];

const BUILT_IN_PROMPTS: &[(&str, &str, &str, &str, &[&str])] = &[
    (
        "builtin-translate-faithful",
        "精准翻译成中文",
        "请把下面的内容翻译成自然、准确、保留语气的中文。如果有术语，请给出更贴近上下文的中文表达。",
        "cat-system-translation",
        &["翻译", "中文"],
    ),
    (
        "builtin-summary-dense",
        "长文本总结",
        "请阅读下面的内容，输出一份信息密度高的摘要。要求包含：核心结论、关键细节、潜在风险、待确认问题。",
        "cat-system-summary",
        &["总结", "提炼"],
    ),
    (
        "builtin-polish-clear",
        "提升表达清晰度",
        "请在不改变原意的前提下，重写下面的内容，让表达更清晰、更简洁、更有逻辑。保留原有事实与结论。",
        "cat-system-writing",
        &["润色", "写作"],
    ),
    (
        "builtin-code-review",
        "代码审查清单",
        "请对下面的代码做一次严格审查，重点关注：正确性、边界条件、可维护性、性能、测试缺口和潜在安全问题。先给 Findings，再给建议。",
        "cat-system-code",
        &["代码", "审查"],
    ),
    (
        "builtin-pr-description",
        "PR 描述模板",
        "请基于下面的改动内容生成一份 PR 描述，包含：背景、改动摘要、验证方式、风险与回滚点。",
        "cat-system-product",
        &["PR", "协作"],
    ),
    (
        "builtin-action-items",
        "行动项提取",
        "请从下面的内容中提取明确行动项，输出为带负责对象、截止时间、依赖项的列表；如果缺失信息，请明确标记待补充。",
        "cat-system-product",
        &["行动项", "任务"],
    ),
];

pub struct AppService {
    connection: Connection,
    last_clipboard_hash: Option<String>,
}

impl AppService {
    pub fn new(app: &AppHandle) -> Result<Self> {
        let path = app
            .path()
            .app_data_dir()
            .context("resolve app data directory")?
            .join("mac-ai-agent-clipboard.sqlite3");
        Self::new_at(path)
    }

    pub fn new_at(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("create {}", parent.display()))?;
        }
        let connection = Connection::open(path)
            .with_context(|| format!("open sqlite database at {}", path.display()))?;
        let mut service = Self {
            connection,
            last_clipboard_hash: current_clipboard_hash(),
        };
        service.initialize()?;
        Ok(service)
    }

    #[cfg(test)]
    pub fn new_at_for_tests(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("create {}", parent.display()))?;
        }
        let connection = Connection::open(path)
            .with_context(|| format!("open sqlite database at {}", path.display()))?;
        let mut service = Self {
            connection,
            last_clipboard_hash: None,
        };
        service.initialize()?;
        Ok(service)
    }

    #[cfg(test)]
    pub fn new_in_memory() -> Result<Self> {
        let connection = Connection::open_in_memory().context("open in-memory sqlite")?;
        let mut service = Self {
            connection,
            last_clipboard_hash: None,
        };
        service.initialize()?;
        Ok(service)
    }

    fn initialize(&mut self) -> Result<()> {
        self.connection.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS categories (
              id TEXT PRIMARY KEY,
              slug TEXT NOT NULL UNIQUE,
              name TEXT NOT NULL,
              sort_order INTEGER NOT NULL DEFAULT 0,
              source TEXT NOT NULL DEFAULT 'user',
              is_deletable INTEGER NOT NULL DEFAULT 1,
              created_at TEXT NOT NULL,
              updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS prompts (
              id TEXT PRIMARY KEY,
              title TEXT NOT NULL,
              body TEXT NOT NULL,
              body_normalized TEXT NOT NULL,
              content_hash TEXT NOT NULL,
              category_id TEXT NOT NULL,
              tags_json TEXT NOT NULL DEFAULT '[]',
              favorite INTEGER NOT NULL DEFAULT 0,
              source TEXT NOT NULL DEFAULT 'user_saved',
              source_prompt_id TEXT,
              is_hidden INTEGER NOT NULL DEFAULT 0,
              usage_count INTEGER NOT NULL DEFAULT 0,
              duplicate_hits INTEGER NOT NULL DEFAULT 0,
              created_at TEXT NOT NULL,
              updated_at TEXT NOT NULL,
              last_copied_at TEXT,
              FOREIGN KEY(category_id) REFERENCES categories(id),
              FOREIGN KEY(source_prompt_id) REFERENCES prompts(id)
            );

            CREATE TABLE IF NOT EXISTS app_settings (
              key TEXT PRIMARY KEY,
              value_json TEXT NOT NULL,
              updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS clipboard_history (
              id TEXT PRIMARY KEY,
              title TEXT NOT NULL,
              body TEXT NOT NULL,
              body_normalized TEXT NOT NULL,
              content_hash TEXT NOT NULL UNIQUE,
              seen_count INTEGER NOT NULL DEFAULT 1,
              created_at TEXT NOT NULL,
              updated_at TEXT NOT NULL,
              last_seen_at TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_prompts_content_hash ON prompts(content_hash);
            CREATE INDEX IF NOT EXISTS idx_prompts_updated_at ON prompts(updated_at DESC);
            CREATE INDEX IF NOT EXISTS idx_prompts_last_copied_at ON prompts(last_copied_at DESC);
            CREATE INDEX IF NOT EXISTS idx_prompts_category ON prompts(category_id);
            CREATE INDEX IF NOT EXISTS idx_categories_sort_order ON categories(sort_order ASC);
            CREATE INDEX IF NOT EXISTS idx_clipboard_history_last_seen_at ON clipboard_history(last_seen_at DESC);
            ",
        )?;
        workflow::initialize(&self.connection)?;
        self.seed_defaults()?;
        Ok(())
    }

    fn seed_defaults(&mut self) -> Result<()> {
        let now = now_string();
        for (index, (id, slug, name)) in SYSTEM_CATEGORIES.iter().enumerate() {
            self.connection.execute(
                "
                INSERT INTO categories (id, slug, name, sort_order, source, is_deletable, created_at, updated_at)
                VALUES (?1, ?2, ?3, ?4, 'system', 0, ?5, ?5)
                ON CONFLICT(id) DO UPDATE SET
                  slug = excluded.slug,
                  name = excluded.name,
                  sort_order = excluded.sort_order,
                  source = 'system',
                  is_deletable = 0
                ",
                params![id, slug, name, index as i64, now],
            )?;
        }
        for (index, category) in imported_skill_categories().iter().enumerate() {
            self.connection.execute(
                "
                INSERT INTO categories (id, slug, name, sort_order, source, is_deletable, created_at, updated_at)
                VALUES (?1, ?2, ?3, ?4, 'system', 0, ?5, ?5)
                ON CONFLICT(id) DO UPDATE SET
                  slug = excluded.slug,
                  name = excluded.name,
                  sort_order = excluded.sort_order,
                  source = 'system',
                  is_deletable = 0
                ",
                params![
                    category.id,
                    category.slug,
                    category.name,
                    (SYSTEM_CATEGORIES.len() + index) as i64,
                    now
                ],
            )?;
        }

        let defaults = AppSettings::default();
        self.insert_setting_default("picker_hotkey", json!(defaults.picker_hotkey))?;
        self.insert_setting_default("save_hotkey", json!(defaults.save_hotkey))?;
        self.insert_setting_default("default_category_id", json!(defaults.default_category_id))?;

        let seed_version = self.get_setting("built_in_seed_version")?;
        let should_seed_builtin_prompts = seed_version.as_deref() != Some(BUILT_IN_SEED_VERSION)
            || !self.has_builtin_prompts()?;
        if should_seed_builtin_prompts {
            let mut active_builtin_ids = BUILT_IN_PROMPTS
                .iter()
                .map(|(id, _, _, _, _)| (*id).to_string())
                .collect::<Vec<_>>();
            for (id, title, body, category_id, tags) in BUILT_IN_PROMPTS {
                self.seed_builtin_prompt(id, title, body, category_id, tags, &now)?;
            }
            for prompt in imported_skill_prompts() {
                let tags = prompt.tags.iter().map(String::as_str).collect::<Vec<_>>();
                active_builtin_ids.push(prompt.id.clone());
                self.seed_builtin_prompt(
                    &prompt.id,
                    &prompt.title,
                    &prompt.body,
                    &prompt.category_id,
                    &tags,
                    &now,
                )?;
            }
            self.prune_stale_builtin_prompts(&active_builtin_ids)?;
        }
        self.write_setting("built_in_seed_version", BUILT_IN_SEED_VERSION)?;
        workflow::seed_defaults(&self.connection)?;
        Ok(())
    }

    fn has_builtin_prompts(&self) -> Result<bool> {
        let count = self.connection.query_row(
            "SELECT COUNT(1) FROM prompts WHERE source = 'built_in'",
            [],
            |row| row.get::<_, i64>(0),
        )?;
        Ok(count > 0)
    }

    fn prune_stale_builtin_prompts(&self, active_ids: &[String]) -> Result<()> {
        let mut statement = self
            .connection
            .prepare("SELECT id FROM prompts WHERE source = 'built_in'")?;
        let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
        let existing_ids = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        for prompt_id in existing_ids {
            if active_ids.iter().any(|active| active == &prompt_id) {
                continue;
            }
            let referenced = self.connection.query_row(
                "SELECT COUNT(1) FROM prompts WHERE source_prompt_id = ?1",
                params![prompt_id.as_str()],
                |row| row.get::<_, i64>(0),
            )?;
            if referenced > 0 {
                self.connection.execute(
                    "UPDATE prompts SET is_hidden = 1, updated_at = ?1 WHERE id = ?2",
                    params![now_string(), prompt_id.as_str()],
                )?;
                continue;
            }
            self.connection
                .execute("DELETE FROM prompts WHERE id = ?1", params![prompt_id])?;
        }
        Ok(())
    }

    fn seed_builtin_prompt(
        &self,
        id: &str,
        title: &str,
        body: &str,
        category_id: &str,
        tags: &[&str],
        now: &str,
    ) -> Result<()> {
        let normalized = normalize_body(body);
        let hash = content_hash(&normalized);
        self.connection.execute(
            "
            INSERT INTO prompts (
              id, title, body, body_normalized, content_hash, category_id, tags_json, favorite,
              source, source_prompt_id, is_hidden, usage_count, duplicate_hits, created_at, updated_at, last_copied_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, 'built_in', NULL, 0, 0, 0, ?8, ?8, NULL)
            ON CONFLICT(id) DO UPDATE SET
              title = excluded.title,
              body = excluded.body,
              body_normalized = excluded.body_normalized,
              content_hash = excluded.content_hash,
              category_id = excluded.category_id,
              tags_json = excluded.tags_json,
              source = 'built_in',
              updated_at = excluded.updated_at
            ",
            params![
                id,
                title,
                body,
                normalized,
                hash,
                category_id,
                serde_json::to_string(&tags.iter().map(|item| item.to_string()).collect::<Vec<_>>())?,
                now
            ],
        )?;
        Ok(())
    }

    fn insert_setting_default(&self, key: &str, value: serde_json::Value) -> Result<()> {
        self.connection.execute(
            "
            INSERT OR IGNORE INTO app_settings (key, value_json, updated_at)
            VALUES (?1, ?2, ?3)
            ",
            params![key, value.to_string(), now_string()],
        )?;
        Ok(())
    }

    fn get_setting(&self, key: &str) -> Result<Option<String>> {
        let raw = self
            .connection
            .query_row(
                "SELECT value_json FROM app_settings WHERE key = ?1",
                params![key],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        raw.map(|value| serde_json::from_str::<String>(&value).context("invalid app setting"))
            .transpose()
    }

    fn write_setting(&self, key: &str, value: &str) -> Result<()> {
        self.connection.execute(
            "
            INSERT INTO app_settings (key, value_json, updated_at)
            VALUES (?1, ?2, ?3)
            ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at
            ",
            params![key, json!(value).to_string(), now_string()],
        )?;
        Ok(())
    }

    pub fn settings(&self) -> Result<AppSettings> {
        let mut settings = AppSettings::default();
        if let Some(value) = self.get_setting("picker_hotkey")? {
            settings.picker_hotkey = value;
        }
        if let Some(value) = self.get_setting("save_hotkey")? {
            settings.save_hotkey = value;
        }
        if let Some(value) = self.get_setting("default_category_id")? {
            settings.default_category_id = value;
        }
        if let Some(value) = self.get_setting("built_in_seed_version")? {
            settings.built_in_seed_version = value;
        }
        if let Some(value) = self.get_setting("workflow_seed_version")? {
            settings.workflow_seed_version = value;
        }
        Ok(settings)
    }

    pub fn update_settings(&mut self, update: SettingsUpdate) -> Result<AppSettings> {
        if update.default_category_id.trim().is_empty() {
            return Err(anyhow!("默认分类不能为空"));
        }
        self.ensure_category_exists(&update.default_category_id)?;
        self.write_setting("picker_hotkey", update.picker_hotkey.trim())?;
        self.write_setting("save_hotkey", update.save_hotkey.trim())?;
        self.write_setting("default_category_id", update.default_category_id.trim())?;
        self.settings()
    }

    pub fn list_categories(&self) -> Result<Vec<Category>> {
        let mut statement = self.connection.prepare(
            "
            SELECT id, slug, name, sort_order, source, is_deletable, created_at, updated_at
            FROM categories
            ORDER BY sort_order ASC, name ASC
            ",
        )?;
        let rows = statement.query_map([], category_from_row)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into)
    }

    pub fn create_category(&mut self, name: &str) -> Result<Category> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(anyhow!("分类名称不能为空"));
        }
        let next_sort_order = self.connection.query_row(
            "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM categories",
            [],
            |row| row.get::<_, i64>(0),
        )?;
        let category = Category {
            id: format!("cat-user-{}", Uuid::new_v4()),
            slug: self.build_user_category_slug(trimmed)?,
            name: trimmed.to_string(),
            sort_order: next_sort_order,
            source: "user".into(),
            is_deletable: true,
            created_at: now_string(),
            updated_at: now_string(),
        };
        self.connection.execute(
            "
            INSERT INTO categories (id, slug, name, sort_order, source, is_deletable, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, 'user', 1, ?5, ?6)
            ",
            params![
                category.id,
                category.slug,
                category.name,
                category.sort_order,
                category.created_at,
                category.updated_at
            ],
        )?;
        Ok(category)
    }

    pub fn delete_category(&mut self, category_id: &str) -> Result<()> {
        let category = self
            .get_category(category_id)?
            .ok_or_else(|| anyhow!("分类不存在"))?;
        if category.source != "user" || !category.is_deletable {
            return Err(anyhow!("系统内置分类不能删除"));
        }

        let prompt_count = self.count_prompts_in_category(category_id)?;
        if prompt_count > 0 {
            return Err(anyhow!(
                "分类下仍有 {prompt_count} 条内容，请先迁移或删除其中内容"
            ));
        }

        self.connection
            .execute("DELETE FROM categories WHERE id = ?1", params![category_id])?;

        let settings = self.settings()?;
        if settings.default_category_id == category_id {
            self.write_setting("default_category_id", "cat-system-general")?;
        }

        Ok(())
    }

    pub fn reorder_categories(&mut self, ordered_ids: Vec<String>) -> Result<Vec<Category>> {
        if ordered_ids.is_empty() {
            return self.list_categories();
        }
        let tx = self.connection.transaction()?;
        for (idx, id) in ordered_ids.iter().enumerate() {
            tx.execute(
                "UPDATE categories SET sort_order = ?1, updated_at = ?2 WHERE id = ?3 AND source = 'system'",
                params![idx as i64, now_string(), id],
            )?;
        }
        tx.commit()?;
        self.list_categories()
    }

    pub fn list_prompts(&self, filters: &PromptFilters) -> Result<Vec<Prompt>> {
        let prompts = self.load_prompts(false)?;
        Ok(filter_prompts(prompts, filters))
    }

    pub fn library_snapshot(&self, filters: PromptFilters) -> Result<LibrarySnapshot> {
        Ok(LibrarySnapshot {
            recent_history: self.list_recent_history()?,
            prompts: self.list_prompts(&filters)?,
            categories: self.list_categories()?,
            settings: self.settings()?,
            capabilities: AppCapabilities::default(),
        })
    }

    pub fn prepare_clipboard_draft(&self) -> Result<ClipboardDraftPayload> {
        let body = read_clipboard_text()?;
        let normalized = normalize_body(&body);
        if normalized.is_empty() {
            return Err(anyhow!("剪贴板中没有文本内容"));
        }
        Ok(ClipboardDraftPayload {
            title: suggest_title(&normalized),
            body,
            category_id: self.settings()?.default_category_id,
            tags: Vec::new(),
            favorite: false,
        })
    }

    pub fn save_clipboard_prompt(&mut self, draft: SavePromptDraft) -> Result<SavePromptOutcome> {
        let body = read_clipboard_text()?;
        let payload = ClipboardDraftPayload {
            title: draft
                .title
                .unwrap_or_else(|| suggest_title(&normalize_body(&body))),
            body,
            category_id: draft
                .category_id
                .unwrap_or_else(|| self.settings().unwrap_or_default().default_category_id),
            tags: draft.tags,
            favorite: draft.favorite,
        };
        self.save_prompt_with_body(payload)
    }

    pub fn save_prompt_with_body(
        &mut self,
        payload: ClipboardDraftPayload,
    ) -> Result<SavePromptOutcome> {
        let title = payload.title.trim();
        let body = payload.body.trim();
        let normalized = normalize_body(body);
        if title.is_empty() {
            return Err(anyhow!("标题不能为空"));
        }
        if normalized.is_empty() {
            return Err(anyhow!("正文不能为空"));
        }
        self.ensure_category_exists(&payload.category_id)?;
        let hash = content_hash(&normalized);
        if let Some(existing) = self.find_prompt_by_hash(&hash)? {
            let prompt = self.mark_duplicate_saved(&existing.id)?;
            return Ok(SavePromptOutcome {
                status: "deduped".into(),
                prompt,
            });
        }
        let prompt = self.insert_prompt(
            title,
            body,
            &normalized,
            &hash,
            &payload.category_id,
            &payload.tags,
            payload.favorite,
            PromptSource::UserSaved,
            None,
        )?;
        Ok(SavePromptOutcome {
            status: "created".into(),
            prompt,
        })
    }

    pub fn copy_prompt_to_clipboard(&mut self, prompt_id: &str) -> Result<CopyPromptOutcome> {
        let prompt = self
            .get_prompt(prompt_id)?
            .ok_or_else(|| anyhow!("提示词不存在"))?;
        self.write_tracked_clipboard_text(&prompt.body)?;
        let updated = self.mark_prompt_copied(prompt_id)?;
        Ok(CopyPromptOutcome {
            prompt: updated.clone(),
            clipboard_text: updated.body,
        })
    }

    pub fn copy_history_item_to_clipboard(
        &mut self,
        history_id: &str,
    ) -> Result<ClipboardHistoryItem> {
        let history = self
            .get_history_item(history_id)?
            .ok_or_else(|| anyhow!("历史内容不存在"))?;
        self.write_tracked_clipboard_text(&history.body)
    }

    pub fn capture_clipboard_snapshot(&mut self) -> Result<Option<ClipboardHistoryItem>> {
        let body = match read_clipboard_text() {
            Ok(value) => value,
            Err(_) => return Ok(None),
        };
        self.capture_external_clipboard_text(&body)
    }

    pub fn save_builtin_as_user_prompt(&mut self, prompt_id: &str) -> Result<Prompt> {
        let prompt = self
            .get_prompt(prompt_id)?
            .ok_or_else(|| anyhow!("提示词不存在"))?;
        if prompt.source != PromptSource::BuiltIn {
            return Err(anyhow!("只有内置提示词支持另存"));
        }
        self.insert_prompt(
            &format!("{}（我的）", prompt.title),
            &prompt.body,
            &prompt.body_normalized,
            &prompt.content_hash,
            &prompt.category_id,
            &prompt.tags,
            prompt.favorite,
            PromptSource::UserSaved,
            Some(prompt.id.as_str()),
        )
    }

    pub fn hide_builtin_prompt(&mut self, prompt_id: &str) -> Result<Prompt> {
        let prompt = self
            .get_prompt(prompt_id)?
            .ok_or_else(|| anyhow!("提示词不存在"))?;
        if prompt.source != PromptSource::BuiltIn {
            return Err(anyhow!("只有内置提示词可隐藏"));
        }
        self.connection.execute(
            "UPDATE prompts SET is_hidden = 1, updated_at = ?1 WHERE id = ?2",
            params![now_string(), prompt_id],
        )?;
        self.get_prompt(prompt_id)?
            .ok_or_else(|| anyhow!("隐藏后未能重新读取提示词"))
    }

    pub fn update_user_prompt(&mut self, input: UpdatePromptInput) -> Result<Prompt> {
        let prompt = self
            .get_prompt(&input.id)?
            .ok_or_else(|| anyhow!("提示词不存在"))?;
        if prompt.source == PromptSource::BuiltIn {
            return Err(anyhow!("内置提示词默认只读"));
        }
        let title = input.title.trim();
        let body = input.body.trim();
        let normalized = normalize_body(body);
        if title.is_empty() || normalized.is_empty() {
            return Err(anyhow!("标题和正文不能为空"));
        }
        self.ensure_category_exists(&input.category_id)?;
        let hash = content_hash(&normalized);
        if let Some(existing) = self.find_prompt_by_hash(&hash)? {
            if existing.id != input.id {
                return Err(anyhow!("已有正文相同的提示词"));
            }
        }
        self.connection.execute(
            "
            UPDATE prompts
            SET title = ?1, body = ?2, body_normalized = ?3, content_hash = ?4, category_id = ?5,
                tags_json = ?6, favorite = ?7, updated_at = ?8
            WHERE id = ?9
            ",
            params![
                title,
                body,
                normalized,
                hash,
                input.category_id,
                serde_json::to_string(&dedupe_tags(&input.tags))?,
                input.favorite as i64,
                now_string(),
                input.id
            ],
        )?;
        self.get_prompt(&input.id)?
            .ok_or_else(|| anyhow!("更新后未能重新读取提示词"))
    }

    pub fn delete_user_prompt(&mut self, prompt_id: &str) -> Result<()> {
        let prompt = self
            .get_prompt(prompt_id)?
            .ok_or_else(|| anyhow!("提示词不存在"))?;
        if prompt.source == PromptSource::BuiltIn {
            return Err(anyhow!("内置提示词不能删除"));
        }
        self.connection
            .execute("DELETE FROM prompts WHERE id = ?1", params![prompt_id])?;
        Ok(())
    }

    pub fn tray_sections(&self) -> Result<(Vec<Prompt>, Vec<Prompt>)> {
        let prompts = self.load_prompts(false)?;
        let recent = filter_prompts(
            prompts.clone(),
            &PromptFilters {
                query: None,
                category_id: None,
                view: PickerView::Recent,
            },
        )
        .into_iter()
        .take(3)
        .collect::<Vec<_>>();
        let favorites = filter_prompts(
            prompts,
            &PromptFilters {
                query: None,
                category_id: None,
                view: PickerView::Favorites,
            },
        )
        .into_iter()
        .take(3)
        .collect::<Vec<_>>();
        Ok((recent, favorites))
    }

    pub fn workflow_snapshot(&self) -> Result<WorkflowWorkspaceSnapshot> {
        workflow::load_snapshot(&self.connection, self.settings()?)
    }

    pub fn list_workflow_bundles(&self) -> Result<Vec<TemplateBundle>> {
        workflow::list_bundles(&self.connection, false)
    }

    pub fn get_bundle_detail(&self, bundle_id: &str) -> Result<TemplateBundleDetail> {
        workflow::get_bundle_detail(&self.connection, bundle_id)
    }

    pub fn create_workflow_from_prompts(
        &self,
        input: CreateWorkflowFromPromptsInput,
    ) -> Result<TemplateBundleDetail> {
        workflow::create_workflow_from_prompts(&self.connection, input)
    }

    pub fn list_steps_by_bundle(&self, bundle_id: &str) -> Result<Vec<TemplateStep>> {
        workflow::list_steps_by_bundle(&self.connection, bundle_id)
    }

    pub fn list_variables_by_step(&self, step_id: &str) -> Result<Vec<TemplateVariable>> {
        workflow::list_variables_by_step(&self.connection, step_id)
    }

    pub fn list_profiles(&self) -> Result<Vec<TemplateProfile>> {
        workflow::list_profiles(&self.connection)
    }

    pub fn recent_rendered_history(&self) -> Result<Vec<RenderHistoryItem>> {
        workflow::get_recent_rendered_history(&self.connection)
    }

    pub fn render_step_prompt(
        &self,
        step_id: &str,
        variables_json: serde_json::Value,
        profile_id: Option<String>,
    ) -> Result<RenderPreview> {
        workflow::render_step_prompt(
            &self.connection,
            step_id,
            variables_json,
            profile_id.as_deref(),
        )
    }

    pub fn copy_rendered_step_prompt(
        &self,
        step_id: &str,
        variables_json: serde_json::Value,
        profile_id: Option<String>,
    ) -> Result<CopyRenderedStepOutcome> {
        workflow::copy_rendered_step_prompt(
            &self.connection,
            step_id,
            variables_json,
            profile_id.as_deref(),
        )
    }

    pub fn save_bundle_variant(&self, input: SaveBundleVariantInput) -> Result<TemplateBundle> {
        workflow::save_bundle_variant(&self.connection, input)
    }

    pub fn update_user_bundle(&self, input: UpdateUserBundleInput) -> Result<TemplateBundle> {
        workflow::update_user_bundle(&self.connection, input)
    }

    pub fn create_profile(&self, input: SaveProfileInput) -> Result<TemplateProfile> {
        workflow::create_profile(&self.connection, input)
    }

    pub fn update_profile(&self, input: UpdateProfileInput) -> Result<TemplateProfile> {
        workflow::update_profile(&self.connection, input)
    }

    pub fn toggle_bundle_favorite(
        &self,
        bundle_id: &str,
        favorite: bool,
    ) -> Result<TemplateBundle> {
        workflow::toggle_bundle_favorite(&self.connection, bundle_id, favorite)
    }

    pub fn toggle_bundle_hidden(&self, bundle_id: &str, hidden: bool) -> Result<TemplateBundle> {
        workflow::toggle_bundle_hidden(&self.connection, bundle_id, hidden)
    }

    fn ensure_category_exists(&self, category_id: &str) -> Result<()> {
        self.connection
            .query_row(
                "SELECT id FROM categories WHERE id = ?1 LIMIT 1",
                params![category_id],
                |row| row.get::<_, String>(0),
            )
            .optional()?
            .ok_or_else(|| anyhow!("分类不存在"))?;
        Ok(())
    }

    fn get_category(&self, category_id: &str) -> Result<Option<Category>> {
        self.connection
            .query_row(
                "
                SELECT id, slug, name, sort_order, source, is_deletable, created_at, updated_at
                FROM categories
                WHERE id = ?1
                LIMIT 1
                ",
                params![category_id],
                category_from_row,
            )
            .optional()
            .map_err(Into::into)
    }

    fn count_prompts_in_category(&self, category_id: &str) -> Result<i64> {
        self.connection
            .query_row(
                "SELECT COUNT(1) FROM prompts WHERE category_id = ?1",
                params![category_id],
                |row| row.get::<_, i64>(0),
            )
            .map_err(Into::into)
    }

    fn build_user_category_slug(&self, name: &str) -> Result<String> {
        let base = slugify(name);
        let root = if base.is_empty() {
            "category".to_string()
        } else {
            base
        };
        let mut slug = root.clone();
        let mut suffix = 2;
        while self
            .connection
            .query_row(
                "SELECT slug FROM categories WHERE slug = ?1 LIMIT 1",
                params![slug.as_str()],
                |row| row.get::<_, String>(0),
            )
            .optional()?
            .is_some()
        {
            slug = format!("{root}-{suffix}");
            suffix += 1;
        }
        Ok(slug)
    }

    fn insert_prompt(
        &mut self,
        title: &str,
        body: &str,
        normalized: &str,
        hash: &str,
        category_id: &str,
        tags: &[String],
        favorite: bool,
        source: PromptSource,
        source_prompt_id: Option<&str>,
    ) -> Result<Prompt> {
        let id = format!("prompt-{}", Uuid::new_v4());
        let now = now_string();
        self.connection.execute(
            "
            INSERT INTO prompts (
              id, title, body, body_normalized, content_hash, category_id, tags_json, favorite,
              source, source_prompt_id, is_hidden, usage_count, duplicate_hits, created_at, updated_at, last_copied_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 0, 0, 0, ?11, ?11, NULL)
            ",
            params![
                id,
                title,
                body,
                normalized,
                hash,
                category_id,
                serde_json::to_string(&dedupe_tags(tags))?,
                favorite as i64,
                source.as_db_value(),
                source_prompt_id,
                now
            ],
        )?;
        self.get_prompt(&id)?
            .ok_or_else(|| anyhow!("创建后未能重新读取提示词"))
    }

    fn find_prompt_by_hash(&self, hash: &str) -> Result<Option<Prompt>> {
        self.connection
            .query_row(
                "
                SELECT
                  p.id, p.title, p.body, p.body_normalized, p.content_hash, p.category_id, c.name,
                  p.tags_json, p.favorite, p.source, p.source_prompt_id, p.is_hidden, p.usage_count,
                  p.duplicate_hits, p.created_at, p.updated_at, p.last_copied_at
                FROM prompts p
                JOIN categories c ON c.id = p.category_id
                WHERE p.content_hash = ?1
                ORDER BY
                  CASE
                    WHEN p.source = 'user_saved' AND p.source_prompt_id IS NOT NULL THEN 0
                    WHEN p.source = 'user_saved' THEN 1
                    ELSE 2
                  END,
                  p.created_at ASC
                LIMIT 1
                ",
                params![hash],
                prompt_from_row,
            )
            .optional()
            .map_err(Into::into)
    }

    fn get_prompt(&self, prompt_id: &str) -> Result<Option<Prompt>> {
        self.connection
            .query_row(
                "
                SELECT
                  p.id, p.title, p.body, p.body_normalized, p.content_hash, p.category_id, c.name,
                  p.tags_json, p.favorite, p.source, p.source_prompt_id, p.is_hidden, p.usage_count,
                  p.duplicate_hits, p.created_at, p.updated_at, p.last_copied_at
                FROM prompts p
                JOIN categories c ON c.id = p.category_id
                WHERE p.id = ?1
                ",
                params![prompt_id],
                prompt_from_row,
            )
            .optional()
            .map_err(Into::into)
    }

    fn load_prompts(&self, include_hidden: bool) -> Result<Vec<Prompt>> {
        let sql = if include_hidden {
            "
            SELECT
              p.id, p.title, p.body, p.body_normalized, p.content_hash, p.category_id, c.name,
              p.tags_json, p.favorite, p.source, p.source_prompt_id, p.is_hidden, p.usage_count,
              p.duplicate_hits, p.created_at, p.updated_at, p.last_copied_at
            FROM prompts p
            JOIN categories c ON c.id = p.category_id
            "
        } else {
            "
            SELECT
              p.id, p.title, p.body, p.body_normalized, p.content_hash, p.category_id, c.name,
              p.tags_json, p.favorite, p.source, p.source_prompt_id, p.is_hidden, p.usage_count,
              p.duplicate_hits, p.created_at, p.updated_at, p.last_copied_at
            FROM prompts p
            JOIN categories c ON c.id = p.category_id
            WHERE p.is_hidden = 0
            "
        };
        let mut statement = self.connection.prepare(sql)?;
        let rows = statement.query_map([], prompt_from_row)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into)
    }

    fn mark_duplicate_saved(&mut self, prompt_id: &str) -> Result<Prompt> {
        self.connection.execute(
            "UPDATE prompts SET duplicate_hits = duplicate_hits + 1, updated_at = ?1 WHERE id = ?2",
            params![now_string(), prompt_id],
        )?;
        self.get_prompt(prompt_id)?
            .ok_or_else(|| anyhow!("去重更新后未能重新读取"))
    }

    fn mark_prompt_copied(&mut self, prompt_id: &str) -> Result<Prompt> {
        self.connection.execute(
            "
            UPDATE prompts
            SET usage_count = usage_count + 1, last_copied_at = ?1
            WHERE id = ?2
            ",
            params![now_string(), prompt_id],
        )?;
        self.get_prompt(prompt_id)?
            .ok_or_else(|| anyhow!("复制更新后未能重新读取"))
    }

    pub fn list_recent_history(&self) -> Result<Vec<ClipboardHistoryItem>> {
        let mut statement = self.connection.prepare(
            "
            SELECT id, title, body, body_normalized, content_hash, seen_count, created_at, updated_at, last_seen_at
            FROM clipboard_history
            ORDER BY last_seen_at DESC, updated_at DESC, seen_count DESC, id DESC
            ",
        )?;
        let rows = statement.query_map([], history_from_row)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into)
    }

    fn capture_external_clipboard_text(
        &mut self,
        body: &str,
    ) -> Result<Option<ClipboardHistoryItem>> {
        let normalized = normalize_body(body);
        if normalized.is_empty() {
            return Ok(None);
        }
        let hash = content_hash(&normalized);
        if self.last_clipboard_hash.as_deref() == Some(hash.as_str()) {
            return Ok(None);
        }
        let history = self.upsert_history_item(body, &normalized, &hash)?;
        self.last_clipboard_hash = Some(hash);
        Ok(Some(history))
    }

    fn write_tracked_clipboard_text(&mut self, body: &str) -> Result<ClipboardHistoryItem> {
        write_clipboard_text(body)?;
        let normalized = normalize_body(body);
        if normalized.is_empty() {
            return Err(anyhow!("剪贴板内容不能为空"));
        }
        let hash = content_hash(&normalized);
        let history = self.upsert_history_item(body, &normalized, &hash)?;
        self.last_clipboard_hash = Some(hash);
        Ok(history)
    }

    fn upsert_history_item(
        &mut self,
        body: &str,
        normalized: &str,
        hash: &str,
    ) -> Result<ClipboardHistoryItem> {
        if let Some(existing) = self.find_history_item_by_hash(hash)? {
            self.connection.execute(
                "
                UPDATE clipboard_history
                SET title = ?1, body = ?2, body_normalized = ?3, seen_count = seen_count + 1,
                    updated_at = ?4, last_seen_at = ?4
                WHERE id = ?5
                ",
                params![
                    suggest_title(normalized),
                    body.trim(),
                    normalized,
                    now_string(),
                    existing.id
                ],
            )?;
            return self
                .get_history_item(&existing.id)?
                .ok_or_else(|| anyhow!("更新历史记录后未能重新读取"));
        }

        let id = format!("clip-{}", Uuid::new_v4());
        let now = now_string();
        self.connection.execute(
            "
            INSERT INTO clipboard_history (
              id, title, body, body_normalized, content_hash, seen_count, created_at, updated_at, last_seen_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6, ?6, ?6)
            ",
            params![id, suggest_title(normalized), body.trim(), normalized, hash, now],
        )?;
        self.get_history_item(&id)?
            .ok_or_else(|| anyhow!("创建历史记录后未能重新读取"))
    }

    fn find_history_item_by_hash(&self, hash: &str) -> Result<Option<ClipboardHistoryItem>> {
        self.connection
            .query_row(
                "
                SELECT id, title, body, body_normalized, content_hash, seen_count, created_at, updated_at, last_seen_at
                FROM clipboard_history
                WHERE content_hash = ?1
                LIMIT 1
                ",
                params![hash],
                history_from_row,
            )
            .optional()
            .map_err(Into::into)
    }

    fn get_history_item(&self, history_id: &str) -> Result<Option<ClipboardHistoryItem>> {
        self.connection
            .query_row(
                "
                SELECT id, title, body, body_normalized, content_hash, seen_count, created_at, updated_at, last_seen_at
                FROM clipboard_history
                WHERE id = ?1
                LIMIT 1
                ",
                params![history_id],
                history_from_row,
            )
            .optional()
            .map_err(Into::into)
    }
}

fn category_from_row(row: &Row<'_>) -> rusqlite::Result<Category> {
    Ok(Category {
        id: row.get(0)?,
        slug: row.get(1)?,
        name: row.get(2)?,
        sort_order: row.get(3)?,
        source: row.get(4)?,
        is_deletable: row.get::<_, i64>(5)? == 1,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}

fn prompt_from_row(row: &Row<'_>) -> rusqlite::Result<Prompt> {
    let tags_json: String = row.get(7)?;
    Ok(Prompt {
        id: row.get(0)?,
        title: row.get(1)?,
        body: row.get(2)?,
        body_normalized: row.get(3)?,
        content_hash: row.get(4)?,
        category_id: row.get(5)?,
        category_name: row.get(6)?,
        tags: serde_json::from_str(&tags_json).unwrap_or_default(),
        favorite: row.get::<_, i64>(8)? == 1,
        source: PromptSource::from_db_value(&row.get::<_, String>(9)?),
        source_prompt_id: row.get(10)?,
        is_hidden: row.get::<_, i64>(11)? == 1,
        usage_count: row.get(12)?,
        duplicate_hits: row.get(13)?,
        created_at: row.get(14)?,
        updated_at: row.get(15)?,
        last_copied_at: row.get(16)?,
    })
}

fn history_from_row(row: &Row<'_>) -> rusqlite::Result<ClipboardHistoryItem> {
    Ok(ClipboardHistoryItem {
        id: row.get(0)?,
        title: row.get(1)?,
        body: row.get(2)?,
        body_normalized: row.get(3)?,
        content_hash: row.get(4)?,
        seen_count: row.get(5)?,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
        last_seen_at: row.get(8)?,
    })
}

fn filter_prompts(mut prompts: Vec<Prompt>, filters: &PromptFilters) -> Vec<Prompt> {
    let query = filters
        .query
        .clone()
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    prompts.retain(|prompt| match filters.view {
        PickerView::Recent => true,
        PickerView::Favorites => prompt.favorite,
        PickerView::Common => prompt.source == PromptSource::BuiltIn,
        PickerView::All => true,
    });
    if let Some(category_id) = filters
        .category_id
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        prompts.retain(|prompt| prompt.category_id == category_id);
    }
    if !query.is_empty() {
        prompts.retain(|prompt| {
            prompt.title.to_lowercase().contains(&query)
                || prompt.body.to_lowercase().contains(&query)
                || prompt.category_name.to_lowercase().contains(&query)
                || prompt
                    .tags
                    .iter()
                    .any(|tag| tag.to_lowercase().contains(&query))
        });
    }
    prompts.sort_by(compare_recent);
    prompts
}

fn compare_recent(left: &Prompt, right: &Prompt) -> Ordering {
    match (&left.last_copied_at, &right.last_copied_at) {
        (Some(left_time), Some(right_time)) => right_time
            .cmp(left_time)
            .then_with(|| right.favorite.cmp(&left.favorite))
            .then_with(|| left.title.to_lowercase().cmp(&right.title.to_lowercase())),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => right
            .updated_at
            .cmp(&left.updated_at)
            .then_with(|| right.favorite.cmp(&left.favorite))
            .then_with(|| left.title.to_lowercase().cmp(&right.title.to_lowercase())),
    }
}

fn read_clipboard_text() -> Result<String> {
    let mut clipboard = Clipboard::new().context("读取剪贴板失败")?;
    clipboard.get_text().context("剪贴板中没有文本内容")
}

fn write_clipboard_text(value: &str) -> Result<()> {
    let mut clipboard = Clipboard::new().context("访问剪贴板失败")?;
    clipboard
        .set_text(value.to_string())
        .context("写入剪贴板失败")
}

fn current_clipboard_hash() -> Option<String> {
    let body = read_clipboard_text().ok()?;
    let normalized = normalize_body(&body);
    if normalized.is_empty() {
        return None;
    }
    Some(content_hash(&normalized))
}

pub fn normalize_body(raw: &str) -> String {
    let unified = raw.replace("\r\n", "\n").replace('\r', "\n");
    let lines = unified
        .lines()
        .map(|line| line.trim_end().to_string())
        .collect::<Vec<_>>();
    let trimmed = lines.join("\n");
    trimmed.trim().to_string()
}

pub fn content_hash(normalized_body: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(normalized_body.as_bytes());
    format!("{:x}", hasher.finalize())
}

pub fn suggest_title(body: &str) -> String {
    let first_line = body
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("未命名提示词")
        .trim();
    if first_line.chars().count() > 32 {
        format!("{}…", first_line.chars().take(32).collect::<String>())
    } else {
        first_line.to_string()
    }
}

fn dedupe_tags(tags: &[String]) -> Vec<String> {
    let mut unique = Vec::new();
    for tag in tags {
        let normalized = tag.trim();
        if normalized.is_empty() {
            continue;
        }
        let normalized = normalized.to_string();
        if !unique.contains(&normalized) {
            unique.push(normalized);
        }
    }
    unique
}

fn slugify(name: &str) -> String {
    name.trim()
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn now_string() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_else(|_| "1970-01-01T00:00:00Z".into())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use rusqlite::params;
    use uuid::Uuid;

    use super::{AppService, BUILT_IN_SEED_VERSION};
    use crate::imported_skill_prompts::imported_skill_prompts;
    use crate::models::{PickerView, PromptFilters, PromptSource, SettingsUpdate};

    #[test]
    fn duplicate_clipboard_content_should_not_insert_new_row() {
        let mut service = AppService::new_in_memory().expect("service");
        let first = service
            .save_prompt_with_body(crate::models::ClipboardDraftPayload {
                title: "Prompt A".into(),
                body: "same body".into(),
                category_id: "cat-system-general".into(),
                tags: vec![],
                favorite: false,
            })
            .expect("first");
        let second = service
            .save_prompt_with_body(crate::models::ClipboardDraftPayload {
                title: "Prompt B".into(),
                body: "same body".into(),
                category_id: "cat-system-code".into(),
                tags: vec!["dup".into()],
                favorite: true,
            })
            .expect("second");
        assert_eq!(second.status, "deduped");
        assert_eq!(first.prompt.id, second.prompt.id);
    }

    #[test]
    fn built_in_prompt_should_be_read_only_hideable_and_saveable_as_user_copy() {
        let mut service = AppService::new_in_memory().expect("service");
        let built_in = service
            .list_prompts(&PromptFilters {
                view: PickerView::Common,
                ..PromptFilters::default()
            })
            .expect("prompts")
            .into_iter()
            .find(|prompt| prompt.source == PromptSource::BuiltIn)
            .expect("built in");
        assert!(service
            .update_user_prompt(crate::models::UpdatePromptInput {
                id: built_in.id.clone(),
                title: built_in.title.clone(),
                body: built_in.body.clone(),
                category_id: built_in.category_id.clone(),
                tags: built_in.tags.clone(),
                favorite: built_in.favorite,
            })
            .is_err());
        assert!(service.save_builtin_as_user_prompt(&built_in.id).is_ok());
        assert!(service.hide_builtin_prompt(&built_in.id).is_ok());
    }

    #[test]
    fn recent_sort_should_prioritize_last_copied_at_then_updated_at() {
        let mut service = AppService::new_in_memory().expect("service");
        let alpha = service
            .save_prompt_with_body(crate::models::ClipboardDraftPayload {
                title: "Alpha".into(),
                body: "alpha".into(),
                category_id: "cat-system-general".into(),
                tags: vec![],
                favorite: false,
            })
            .expect("alpha");
        let beta = service
            .save_prompt_with_body(crate::models::ClipboardDraftPayload {
                title: "Beta".into(),
                body: "beta".into(),
                category_id: "cat-system-general".into(),
                tags: vec![],
                favorite: false,
            })
            .expect("beta");
        let _ = service.copy_prompt_to_clipboard(&alpha.prompt.id);
        let prompts = service
            .list_prompts(&PromptFilters::default())
            .expect("prompts");
        assert_eq!(
            prompts.first().map(|prompt| prompt.id.clone()),
            Some(alpha.prompt.id)
        );
        assert!(prompts.iter().any(|prompt| prompt.id == beta.prompt.id));
    }

    #[test]
    fn system_categories_should_be_reorderable_but_not_deletable() {
        let mut service = AppService::new_in_memory().expect("service");
        let categories = service.list_categories().expect("categories");
        let reversed = categories
            .iter()
            .filter(|category| category.source == "system")
            .rev()
            .map(|category| category.id.clone())
            .collect::<Vec<_>>();
        let reordered = service
            .reorder_categories(reversed.clone())
            .expect("reordered");
        assert_eq!(
            reordered.first().map(|item| item.id.clone()),
            reversed.first().cloned()
        );
        assert!(service.delete_category("cat-system-general").is_err());
    }

    #[test]
    fn empty_user_category_should_delete_and_reset_default() {
        let mut service = AppService::new_in_memory().expect("service");
        let category = service.create_category("待删除").expect("category");
        service
            .update_settings(SettingsUpdate {
                picker_hotkey: "Alt+Space".into(),
                save_hotkey: "Ctrl+Alt+S".into(),
                default_category_id: category.id.clone(),
            })
            .expect("settings");

        service
            .delete_category(&category.id)
            .expect("delete empty category");

        let categories = service.list_categories().expect("categories");
        assert!(!categories.iter().any(|item| item.id == category.id));
        assert_eq!(
            service.settings().expect("settings").default_category_id,
            "cat-system-general"
        );
    }

    #[test]
    fn non_empty_user_category_should_not_delete() {
        let mut service = AppService::new_in_memory().expect("service");
        let category = service.create_category("有内容").expect("category");
        service
            .save_prompt_with_body(crate::models::ClipboardDraftPayload {
                title: "Prompt".into(),
                body: "body".into(),
                category_id: category.id.clone(),
                tags: vec![],
                favorite: false,
            })
            .expect("save prompt");

        let err = service
            .delete_category(&category.id)
            .expect_err("delete should fail");
        assert!(err.to_string().contains("请先迁移或删除其中内容"));
    }

    #[test]
    fn user_categories_should_generate_unique_slugs_for_non_ascii_names() {
        let mut service = AppService::new_in_memory().expect("service");
        let first = service.create_category("产品").expect("first category");
        let second = service.create_category("产品").expect("second category");
        assert_eq!(first.slug, "category");
        assert_eq!(second.slug, "category-2");
    }

    #[test]
    fn settings_round_trip_should_not_reset_defaults() {
        let mut service = AppService::new_in_memory().expect("service");
        let updated = service
            .update_settings(SettingsUpdate {
                picker_hotkey: "Alt+Space".into(),
                save_hotkey: "Ctrl+Alt+S".into(),
                default_category_id: "cat-system-code".into(),
            })
            .expect("settings");
        assert_eq!(updated.default_category_id, "cat-system-code");
        let round_trip = service.settings().expect("settings round trip");
        assert_eq!(round_trip.default_category_id, "cat-system-code");
    }

    #[test]
    fn capabilities_stay_within_v0_boundary() {
        let capabilities = crate::models::AppCapabilities::default();
        assert!(!capabilities.auto_paste_supported);
        assert!(!capabilities.cloud_sync_enabled);
        assert!(!capabilities.llm_execution_enabled);
        assert!(!capabilities.mcp_exposure_enabled);
    }

    #[test]
    fn clipboard_history_should_dedupe_and_promote_latest_seen() {
        let mut service = AppService::new_in_memory().expect("service");
        let alpha = service
            .capture_external_clipboard_text("first copy")
            .expect("alpha")
            .expect("history alpha");
        let duplicate = service
            .capture_external_clipboard_text("first copy")
            .expect("duplicate");
        assert!(duplicate.is_none());

        let beta = service
            .capture_external_clipboard_text("second copy")
            .expect("beta")
            .expect("history beta");
        let promoted = service
            .capture_external_clipboard_text("first copy")
            .expect("promoted")
            .expect("history promoted");

        let history = service.list_recent_history().expect("history list");
        let alpha_id = alpha.id.clone();
        assert_eq!(history.len(), 2);
        assert_eq!(promoted.id, alpha_id.clone());
        assert!(history.iter().any(|item| item.id == beta.id));
        assert_eq!(
            history
                .iter()
                .find(|item| item.id == alpha_id)
                .map(|item| item.seen_count),
            Some(2)
        );
    }

    #[test]
    fn imported_skill_prompt_categories_should_be_seeded() {
        let service = AppService::new_in_memory().expect("service");
        let categories = service.list_categories().expect("categories");
        assert!(categories
            .iter()
            .any(|category| category.id == "cat-system-beacon"));
        assert!(categories
            .iter()
            .any(|category| category.id == "cat-system-omc"));
        assert!(categories
            .iter()
            .any(|category| category.id == "cat-system-omx"));
        assert!(categories
            .iter()
            .any(|category| category.id == "cat-system-rolo-dev"));

        let prompts = service
            .list_prompts(&PromptFilters::default())
            .expect("seeded prompts");
        let imported = imported_skill_prompts();
        assert!(!imported.is_empty());
        assert!(imported
            .iter()
            .all(|prompt| prompt.tags.iter().any(|tag| tag == "command-template")));
        for imported_prompt in imported {
            let seeded = prompts
                .iter()
                .find(|prompt| prompt.id == imported_prompt.id)
                .expect("seeded imported prompt");
            assert_eq!(seeded.title, imported_prompt.title);
            assert_eq!(seeded.category_id, imported_prompt.category_id);
            assert_eq!(seeded.body, imported_prompt.body);
            assert!(!seeded.body.contains("Trigger:"));
        }

        let beacon_to_omx = prompts
            .iter()
            .find(|prompt| prompt.title == "Beacon / Beacon -> OMX 闭环")
            .expect("beacon to omx prompt");
        assert!(beacon_to_omx.body.contains("$team 3:executor"));
        assert!(beacon_to_omx.body.contains("docs/beacon"));

        let omx_beacon_closed_loop = prompts
            .iter()
            .find(|prompt| prompt.title == "OMX / 基于 Beacon 物料执行")
            .expect("omx beacon closed loop prompt");
        assert!(omx_beacon_closed_loop.body.contains("$team 3:executor"));
        assert!(omx_beacon_closed_loop.body.contains("$ralph"));
        assert!(omx_beacon_closed_loop.body.contains("docs/beacon"));
    }

    #[test]
    fn built_in_seed_should_refresh_when_seed_version_changes() {
        let imported_prompt = imported_skill_prompts()
            .iter()
            .find(|prompt| prompt.title == "Beacon / Beacon -> OMX 闭环")
            .expect("imported prompt");
        let path = std::env::temp_dir().join(format!(
            "mac-ai-agent-clipboard-seed-refresh-{}.sqlite3",
            Uuid::new_v4()
        ));

        {
            let service = AppService::new_at_for_tests(&path).expect("service");
            service
                .connection
                .execute(
                    "UPDATE prompts SET title = ?1, body = ?2, updated_at = ?3 WHERE id = ?4",
                    params![
                        "Outdated seed title",
                        "outdated body",
                        "2026-01-01T00:00:00Z",
                        imported_prompt.id
                    ],
                )
                .expect("mutate built-in prompt");
            service
                .write_setting("built_in_seed_version", "v0.1.0")
                .expect("downgrade seed version");
        }

        {
            let service = AppService::new_at_for_tests(&path).expect("reopened service");
            let prompt = service
                .get_prompt(&imported_prompt.id)
                .expect("prompt lookup")
                .expect("seeded prompt");
            assert_eq!(prompt.title, imported_prompt.title);
            assert!(prompt.body.contains("$team 3:executor"));
            assert!(prompt.body.contains("docs/beacon"));
            assert_eq!(
                service.settings().expect("settings").built_in_seed_version,
                BUILT_IN_SEED_VERSION
            );
        }

        let _ = fs::remove_file(path);
    }

    #[test]
    fn stale_built_in_prompt_referenced_by_user_copy_should_be_preserved() {
        let path =
            std::env::temp_dir().join(format!("preserve-stale-{}.sqlite3", uuid::Uuid::new_v4()));
        {
            let mut service = AppService::new_at_for_tests(&path).expect("service");
            service
                .connection
                .execute(
                    "INSERT INTO prompts (id, title, body, body_normalized, content_hash, category_id, tags_json, favorite, source, source_prompt_id, is_hidden, usage_count, duplicate_hits, created_at, updated_at, last_copied_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, '[]', 0, 'built_in', NULL, 0, 0, 0, ?7, ?7, NULL)",
                    params![
                        "builtin-obsolete-referenced",
                        "Obsolete Built-in",
                        "obsolete body",
                        "obsolete body",
                        "hash-obsolete",
                        "cat-system-general",
                        "2026-03-16T00:00:00Z"
                    ],
                )
                .expect("insert obsolete built-in");
            service
                .insert_prompt(
                    "Obsolete Built-in（我的）",
                    "obsolete body",
                    "obsolete body",
                    "hash-obsolete-user",
                    "cat-system-general",
                    &[],
                    false,
                    PromptSource::UserSaved,
                    Some("builtin-obsolete-referenced"),
                )
                .expect("create user copy");
            service
                .write_setting("built_in_seed_version", "v0.1.0")
                .expect("downgrade seed version");
        }
        {
            let service = AppService::new_at_for_tests(&path).expect("reopened service");
            let preserved = service
                .get_prompt("builtin-obsolete-referenced")
                .expect("lookup")
                .expect("preserved prompt");
            assert_eq!(preserved.source, PromptSource::BuiltIn);
            assert!(preserved.is_hidden);
        }

        let _ = fs::remove_file(path);
    }

    #[test]
    fn stale_built_in_prompts_should_be_pruned_on_seed_refresh() {
        let path = std::env::temp_dir().join(format!(
            "mac-ai-agent-clipboard-prune-stale-{}.sqlite3",
            Uuid::new_v4()
        ));

        {
            let service = AppService::new_at_for_tests(&path).expect("service");
            service
                .connection
                .execute(
                    "
                    INSERT INTO prompts (
                      id, title, body, body_normalized, content_hash, category_id, tags_json, favorite,
                      source, source_prompt_id, is_hidden, usage_count, duplicate_hits, created_at, updated_at, last_copied_at
                    )
                    VALUES (?1, ?2, ?3, ?4, ?5, ?6, '[]', 0, 'built_in', NULL, 0, 0, 0, ?7, ?7, NULL)
                    ",
                    params![
                        "obsolete-built-in",
                        "obsolete",
                        "obsolete",
                        "obsolete",
                        "obsolete",
                        "cat-system-general",
                        "2026-01-01T00:00:00Z"
                    ],
                )
                .expect("insert obsolete prompt");
            service
                .write_setting("built_in_seed_version", "v0.1.1")
                .expect("downgrade seed version");
        }

        {
            let service = AppService::new_at_for_tests(&path).expect("reopened service");
            assert!(service
                .get_prompt("obsolete-built-in")
                .expect("lookup obsolete")
                .is_none());
            assert_eq!(
                service.settings().expect("settings").built_in_seed_version,
                BUILT_IN_SEED_VERSION
            );
        }

        let _ = fs::remove_file(path);
    }
}
