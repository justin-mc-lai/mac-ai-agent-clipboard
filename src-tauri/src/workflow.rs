use std::collections::{BTreeMap, HashMap};

use anyhow::{anyhow, Context, Result};
use arboard::Clipboard;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde_json::{json, Value};
use time::{format_description::well_known::Rfc3339, OffsetDateTime};
use uuid::Uuid;

use crate::models::{
    AppCapabilities, AppSettings, BundleKind, CopyRenderedStepOutcome,
    CreateWorkflowFromPromptsInput, EditableStepInput, RenderHistoryItem, RenderPreview,
    SaveBundleVariantInput, SaveProfileInput, TemplateBundle, TemplateBundleDetail,
    TemplateProfile, TemplateSource, TemplateStep, TemplateVariable, TemplateVariableOption,
    UpdateProfileInput, UpdateUserBundleInput, VariableKind, WorkflowWorkspaceSnapshot,
};

const WORKFLOW_SEED_VERSION: &str = "v0.2.1";
const DEFAULT_PROFILE_ID: &str = "profile-default-starter";
const DEFAULT_BUNDLE_SAVE_STATE: &str = "saved";
const DEFAULT_STEP_SOURCE_MODE: &str = "inline";

#[derive(Debug, Clone)]
struct BundleSeed {
    id: String,
    title: String,
    description: String,
    category_id: String,
    toolchain: String,
    tags: Vec<String>,
    bundle_kind: BundleKind,
    sort_order: i64,
    steps: Vec<StepSeed>,
}

#[derive(Debug, Clone)]
struct StepSeed {
    id: String,
    step_key: String,
    title: String,
    description: String,
    prompt_body: String,
    prompt_render_mode: String,
    trigger_type: String,
    copy_mode: String,
    recommended_order: i64,
    parent_step_id: Option<String>,
    branch_key: Option<String>,
    branch_label: Option<String>,
    next_steps: Vec<String>,
    variables: Vec<VariableSeed>,
}

#[derive(Debug, Clone)]
struct VariableSeed {
    id: String,
    variable_key: String,
    label: String,
    kind: VariableKind,
    required: bool,
    default_value: String,
    options: Vec<TemplateVariableOption>,
    help_text: String,
    example: String,
    validation_rule: String,
    sort_order: i64,
}

pub fn initialize(connection: &Connection) -> Result<()> {
    connection.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS app_settings (
          key TEXT PRIMARY KEY,
          value_json TEXT NOT NULL,
          updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS template_bundles (
          id TEXT PRIMARY KEY,
          title TEXT NOT NULL,
          description TEXT NOT NULL DEFAULT '',
          category_id TEXT NOT NULL DEFAULT 'custom',
          toolchain TEXT NOT NULL,
          tags_json TEXT NOT NULL DEFAULT '[]',
          source TEXT NOT NULL CHECK (source IN ('built_in', 'user')),
          bundle_kind TEXT NOT NULL CHECK (bundle_kind IN ('official', 'personal_example', 'user')),
          source_bundle_id TEXT,
          favorite INTEGER NOT NULL DEFAULT 0,
          is_hidden INTEGER NOT NULL DEFAULT 0,
          save_state TEXT NOT NULL DEFAULT 'saved' CHECK (save_state IN ('draft', 'saved')),
          sort_order INTEGER NOT NULL DEFAULT 0,
          created_at TEXT NOT NULL,
          updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS template_steps (
          id TEXT PRIMARY KEY,
          bundle_id TEXT NOT NULL,
          step_key TEXT NOT NULL,
          title TEXT NOT NULL,
          description TEXT NOT NULL DEFAULT '',
          prompt_body TEXT NOT NULL,
          prompt_render_mode TEXT NOT NULL DEFAULT 'markdown',
          trigger_type TEXT NOT NULL DEFAULT 'chat',
          copy_mode TEXT NOT NULL DEFAULT 'single',
          recommended_order INTEGER NOT NULL DEFAULT 0,
          parent_step_id TEXT,
          branch_key TEXT,
          branch_label TEXT,
          next_steps_json TEXT NOT NULL DEFAULT '[]',
          source_prompt_id TEXT,
          prompt_source_mode TEXT NOT NULL DEFAULT 'inline' CHECK (prompt_source_mode IN ('inline', 'reference', 'snapshot')),
          created_at TEXT NOT NULL,
          updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS template_variables (
          id TEXT PRIMARY KEY,
          step_id TEXT NOT NULL,
          variable_key TEXT NOT NULL,
          label TEXT NOT NULL,
          kind TEXT NOT NULL CHECK (kind IN ('text', 'textarea', 'path', 'enum', 'boolean')),
          required INTEGER NOT NULL DEFAULT 0,
          default_value TEXT NOT NULL DEFAULT '',
          options_json TEXT NOT NULL DEFAULT '[]',
          help_text TEXT NOT NULL DEFAULT '',
          example TEXT NOT NULL DEFAULT '',
          validation_rule TEXT NOT NULL DEFAULT '',
          sort_order INTEGER NOT NULL DEFAULT 0,
          created_at TEXT NOT NULL,
          updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS template_profiles (
          id TEXT PRIMARY KEY,
          title TEXT NOT NULL,
          scope TEXT NOT NULL CHECK (scope IN ('global', 'project')),
          repo_path TEXT NOT NULL DEFAULT '',
          defaults_json TEXT NOT NULL DEFAULT '{}',
          created_at TEXT NOT NULL,
          updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS rendered_history (
          id TEXT PRIMARY KEY,
          bundle_id TEXT,
          step_id TEXT,
          profile_id TEXT,
          variables_json TEXT NOT NULL DEFAULT '{}',
          rendered_body TEXT NOT NULL,
          copied_at TEXT NOT NULL
        );
        ",
    )?;
    ensure_workflow_schema(connection)?;
    connection.execute_batch(
        "
        CREATE INDEX IF NOT EXISTS idx_template_bundles_kind_order
          ON template_bundles(bundle_kind, sort_order, updated_at DESC);
        CREATE INDEX IF NOT EXISTS idx_template_steps_bundle_order
          ON template_steps(bundle_id, recommended_order, title);
        CREATE INDEX IF NOT EXISTS idx_template_steps_source_prompt
          ON template_steps(source_prompt_id);
        CREATE INDEX IF NOT EXISTS idx_template_variables_step_order
          ON template_variables(step_id, sort_order, variable_key);
        CREATE INDEX IF NOT EXISTS idx_rendered_history_copied_at
          ON rendered_history(copied_at DESC);
        ",
    )?;
    Ok(())
}

pub fn seed_defaults(connection: &Connection) -> Result<()> {
    seed_default_profile(connection)?;

    let should_seed = get_setting(connection, "workflow_seed_version")?.as_deref()
        != Some(WORKFLOW_SEED_VERSION)
        || !has_built_in_bundles(connection)?;
    if !should_seed {
        return Ok(());
    }

    let now = now_string();
    let seeds = built_in_bundle_seeds();
    let active_bundle_ids = seeds.iter().map(|seed| seed.id.clone()).collect::<Vec<_>>();

    for seed in seeds {
        upsert_bundle_seed(connection, &seed, &now)?;
    }
    prune_stale_built_in_bundles(connection, &active_bundle_ids)?;
    write_setting(connection, "workflow_seed_version", WORKFLOW_SEED_VERSION)?;
    Ok(())
}

pub fn load_snapshot(
    connection: &Connection,
    settings: AppSettings,
) -> Result<WorkflowWorkspaceSnapshot> {
    Ok(WorkflowWorkspaceSnapshot {
        bundles: list_bundles(connection, false)?,
        steps: list_steps(connection)?,
        variables: list_variables(connection)?,
        profiles: list_profiles(connection)?,
        recent_renders: get_recent_rendered_history(connection)?,
        settings,
        capabilities: AppCapabilities::default(),
    })
}

pub fn get_bundle_detail(connection: &Connection, bundle_id: &str) -> Result<TemplateBundleDetail> {
    let bundle = get_bundle(connection, bundle_id)?.ok_or_else(|| anyhow!("模板包不存在"))?;
    let steps = list_steps_by_bundle(connection, bundle_id)?;
    let variables = list_variables_for_bundle(connection, bundle_id)?;
    Ok(TemplateBundleDetail {
        bundle,
        steps,
        variables,
    })
}

pub fn render_step_prompt(
    connection: &Connection,
    step_id: &str,
    variables_value: Value,
    profile_id: Option<&str>,
) -> Result<RenderPreview> {
    let step = get_step(connection, step_id)?.ok_or_else(|| anyhow!("步骤不存在"))?;
    let variables = list_variables_by_step(connection, step_id)?;
    let profile_defaults = profile_id
        .filter(|value| !value.trim().is_empty())
        .map(|id| load_profile_defaults(connection, id))
        .transpose()?
        .unwrap_or_default();

    let submitted = normalize_render_inputs(&variables_value);
    let prompt_body = resolve_step_prompt_body(connection, &step)?;
    build_preview(&prompt_body, &variables, &profile_defaults, &submitted)
}

pub fn copy_rendered_step_prompt(
    connection: &Connection,
    step_id: &str,
    variables_value: Value,
    profile_id: Option<&str>,
) -> Result<CopyRenderedStepOutcome> {
    let preview = render_step_prompt(connection, step_id, variables_value, profile_id)?;
    if !preview.can_copy {
        return Err(anyhow!(
            "当前步骤还有未完成变量：{}",
            preview.missing_required.join("、")
        ));
    }

    write_clipboard_text(&preview.rendered_body)?;

    let step = get_step(connection, step_id)?.ok_or_else(|| anyhow!("步骤不存在"))?;
    let bundle = get_bundle(connection, &step.bundle_id)?.ok_or_else(|| anyhow!("模板包不存在"))?;
    let profile = profile_id
        .filter(|value| !value.trim().is_empty())
        .map(|id| get_profile(connection, id))
        .transpose()?
        .flatten();
    let history_item = insert_render_history(
        connection,
        &bundle,
        &step,
        profile.as_ref(),
        &preview.resolved_variables,
        &preview.rendered_body,
    )?;

    let clipboard_text = history_item.rendered_body.clone();

    Ok(CopyRenderedStepOutcome {
        preview,
        history_item,
        clipboard_text,
    })
}

pub fn save_bundle_variant(
    connection: &Connection,
    input: SaveBundleVariantInput,
) -> Result<TemplateBundle> {
    let source_bundle =
        get_bundle(connection, &input.bundle_id)?.ok_or_else(|| anyhow!("模板包不存在"))?;
    let steps = list_steps_by_bundle(connection, &source_bundle.id)?;
    let variables = list_variables_for_bundle(connection, &source_bundle.id)?;
    if steps.is_empty() {
        return Err(anyhow!("模板包没有可复制的步骤"));
    }

    let new_bundle_id = format!("bundle-user-{}", Uuid::new_v4());
    let now = now_string();
    let title = input
        .title
        .unwrap_or_else(|| format!("{}（我的变体）", source_bundle.title));
    let next_sort_order = next_bundle_sort_order(connection)?;
    connection.execute(
        "
        INSERT INTO template_bundles (
          id, title, description, category_id, toolchain, tags_json, source, bundle_kind,
          source_bundle_id, favorite, is_hidden, save_state, sort_order, created_at, updated_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'user', 'user', ?7, 0, 0, ?8, ?9, ?10, ?10)
        ",
        params![
            new_bundle_id,
            title.trim(),
            source_bundle.description,
            source_bundle.category_id,
            source_bundle.toolchain,
            serde_json::to_string(&source_bundle.tags)?,
            source_bundle.id,
            source_bundle.save_state,
            next_sort_order,
            now
        ],
    )?;

    let mut step_id_map = HashMap::new();
    for step in &steps {
        step_id_map.insert(step.id.clone(), format!("step-user-{}", Uuid::new_v4()));
    }

    for step in &steps {
        let new_step_id = step_id_map
            .get(&step.id)
            .ok_or_else(|| anyhow!("缺少新步骤映射"))?;
        let mapped_parent = step
            .parent_step_id
            .as_ref()
            .and_then(|id| step_id_map.get(id))
            .cloned();
        let mapped_next = step
            .next_steps
            .iter()
            .filter_map(|id| step_id_map.get(id).cloned())
            .collect::<Vec<_>>();
        connection.execute(
            "
            INSERT INTO template_steps (
              id, bundle_id, step_key, title, description, prompt_body, prompt_render_mode,
              trigger_type, copy_mode, recommended_order, parent_step_id, branch_key,
              branch_label, next_steps_json, source_prompt_id, prompt_source_mode, created_at, updated_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?17)
            ",
            params![
                new_step_id,
                new_bundle_id,
                step.step_key,
                step.title,
                step.description,
                step.prompt_body,
                step.prompt_render_mode,
                step.trigger_type,
                step.copy_mode,
                step.recommended_order,
                mapped_parent,
                step.branch_key,
                step.branch_label,
                serde_json::to_string(&mapped_next)?,
                step.source_prompt_id,
                normalize_step_source_mode(Some(step.prompt_source_mode.as_str()))?,
                now
            ],
        )?;
    }

    for variable in &variables {
        let target_step_id = step_id_map
            .get(&variable.step_id)
            .ok_or_else(|| anyhow!("变量引用的步骤不存在"))?;
        connection.execute(
            "
            INSERT INTO template_variables (
              id, step_id, variable_key, label, kind, required, default_value, options_json,
              help_text, example, validation_rule, sort_order, created_at, updated_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?13)
            ",
            params![
                format!("var-user-{}", Uuid::new_v4()),
                target_step_id,
                variable.variable_key,
                variable.label,
                variable.kind.as_db_value(),
                variable.required as i64,
                variable.default_value,
                serde_json::to_string(&variable.options)?,
                variable.help_text,
                variable.example,
                variable.validation_rule,
                variable.sort_order,
                now
            ],
        )?;
    }

    get_bundle(connection, &new_bundle_id)?.ok_or_else(|| anyhow!("创建变体后读取失败"))
}

pub fn create_workflow_from_prompts(
    connection: &Connection,
    input: CreateWorkflowFromPromptsInput,
) -> Result<TemplateBundleDetail> {
    if input.prompt_ids.is_empty() {
        return Err(anyhow!("至少选择一条分类提示词"));
    }

    let prompts = load_prompt_sources_in_order(connection, &input.prompt_ids)?;
    if prompts.is_empty() {
        return Err(anyhow!("未找到可用的分类提示词"));
    }

    let first_prompt = prompts
        .first()
        .ok_or_else(|| anyhow!("未找到可用的分类提示词"))?;
    let bundle_id = format!("bundle-user-{}", Uuid::new_v4());
    let now = now_string();
    let save_state = normalize_bundle_save_state(input.save_state.as_deref())?;
    let mut tags = dedupe_tags(&input.tags);
    if save_state == "draft" && !tags.iter().any(|tag| tag == "draft") {
        tags.push("draft".into());
    }
    let title = input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("{} 工作流", first_prompt.title));
    let description = input
        .description
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| "从分类提示词快速生成".into());
    let toolchain = input
        .toolchain
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("prompt-workflow");
    let next_sort_order = next_bundle_sort_order(connection)?;

    connection.execute(
        "
        INSERT INTO template_bundles (
          id, title, description, category_id, toolchain, tags_json, source, bundle_kind,
          source_bundle_id, favorite, is_hidden, save_state, sort_order, created_at, updated_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'user', 'user', NULL, ?7, 0, ?8, ?9, ?10, ?10)
        ",
        params![
            bundle_id,
            title,
            description,
            first_prompt.category_id,
            toolchain,
            serde_json::to_string(&tags)?,
            input.favorite as i64,
            save_state,
            next_sort_order,
            now
        ],
    )?;

    let step_ids = prompts
        .iter()
        .map(|_| format!("step-user-{}", Uuid::new_v4()))
        .collect::<Vec<_>>();

    for (index, prompt) in prompts.iter().enumerate() {
        let next_steps = step_ids
            .get(index + 1)
            .map(|next_id| vec![next_id.clone()])
            .unwrap_or_default();
        connection.execute(
            "
            INSERT INTO template_steps (
              id, bundle_id, step_key, title, description, prompt_body, prompt_render_mode,
              trigger_type, copy_mode, recommended_order, parent_step_id, branch_key,
              branch_label, next_steps_json, source_prompt_id, prompt_source_mode, created_at, updated_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'markdown', 'chat', 'single', ?7, NULL, NULL, NULL, ?8, ?9, 'reference', ?10, ?10)
            ",
            params![
                step_ids[index],
                bundle_id,
                format!("prompt-step-{}", index + 1),
                prompt.title,
                format!("引用分类提示词：{}", prompt.category_name),
                prompt.body,
                index as i64,
                serde_json::to_string(&next_steps)?,
                prompt.id,
                now
            ],
        )?;
    }

    get_bundle_detail(connection, &bundle_id)
}

pub fn update_user_bundle(
    connection: &Connection,
    input: UpdateUserBundleInput,
) -> Result<TemplateBundle> {
    let bundle =
        get_bundle(connection, &input.bundle_id)?.ok_or_else(|| anyhow!("模板包不存在"))?;
    if bundle.source != TemplateSource::User {
        return Err(anyhow!("只有用户变体支持编辑"));
    }

    let title = input.title.trim();
    let description = input.description.trim();
    let toolchain = input.toolchain.trim();
    let category_id = input.category_id.trim();
    if title.is_empty() || toolchain.is_empty() || category_id.is_empty() {
        return Err(anyhow!("标题、工具链和分类不能为空"));
    }

    connection.execute(
        "
        UPDATE template_bundles
        SET title = ?1, description = ?2, toolchain = ?3, category_id = ?4,
            tags_json = ?5, favorite = ?6, updated_at = ?7
        WHERE id = ?8
        ",
        params![
            title,
            description,
            toolchain,
            category_id,
            serde_json::to_string(&dedupe_tags(&input.tags))?,
            input.favorite as i64,
            now_string(),
            input.bundle_id
        ],
    )?;

    let bundle_step_ids = list_steps_by_bundle(connection, &bundle.id)?
        .into_iter()
        .map(|step| step.id)
        .collect::<Vec<_>>();
    for step_input in input.steps {
        if !bundle_step_ids
            .iter()
            .any(|step_id| step_id == &step_input.id)
        {
            return Err(anyhow!("步骤 {} 不属于当前模板包", step_input.id));
        }
        update_editable_step(connection, &step_input)?;
    }

    get_bundle(connection, &input.bundle_id)?.ok_or_else(|| anyhow!("更新后读取模板包失败"))
}

pub fn create_profile(connection: &Connection, input: SaveProfileInput) -> Result<TemplateProfile> {
    let title = input.title.trim();
    let scope = normalize_profile_scope(&input.scope)?;
    if title.is_empty() {
        return Err(anyhow!("Profile 标题不能为空"));
    }
    let id = format!("profile-{}", Uuid::new_v4());
    let now = now_string();
    connection.execute(
        "
        INSERT INTO template_profiles (id, title, scope, repo_path, defaults_json, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
        ",
        params![
            id,
            title,
            scope,
            input.repo_path.trim(),
            serde_json::to_string(&normalize_profile_defaults(&input.defaults))?,
            now
        ],
    )?;
    get_profile(connection, &id)?.ok_or_else(|| anyhow!("创建 profile 后读取失败"))
}

pub fn update_profile(
    connection: &Connection,
    input: UpdateProfileInput,
) -> Result<TemplateProfile> {
    let title = input.title.trim();
    let scope = normalize_profile_scope(&input.scope)?;
    if title.is_empty() {
        return Err(anyhow!("Profile 标题不能为空"));
    }
    connection.execute(
        "
        UPDATE template_profiles
        SET title = ?1, scope = ?2, repo_path = ?3, defaults_json = ?4, updated_at = ?5
        WHERE id = ?6
        ",
        params![
            title,
            scope,
            input.repo_path.trim(),
            serde_json::to_string(&normalize_profile_defaults(&input.defaults))?,
            now_string(),
            input.id
        ],
    )?;
    get_profile(connection, &input.id)?.ok_or_else(|| anyhow!("更新 profile 后读取失败"))
}

pub fn toggle_bundle_favorite(
    connection: &Connection,
    bundle_id: &str,
    favorite: bool,
) -> Result<TemplateBundle> {
    connection.execute(
        "UPDATE template_bundles SET favorite = ?1, updated_at = ?2 WHERE id = ?3",
        params![favorite as i64, now_string(), bundle_id],
    )?;
    get_bundle(connection, bundle_id)?.ok_or_else(|| anyhow!("更新收藏失败"))
}

pub fn toggle_bundle_hidden(
    connection: &Connection,
    bundle_id: &str,
    hidden: bool,
) -> Result<TemplateBundle> {
    connection.execute(
        "UPDATE template_bundles SET is_hidden = ?1, updated_at = ?2 WHERE id = ?3",
        params![hidden as i64, now_string(), bundle_id],
    )?;
    get_bundle(connection, bundle_id)?.ok_or_else(|| anyhow!("更新隐藏状态失败"))
}

fn upsert_bundle_seed(connection: &Connection, seed: &BundleSeed, now: &str) -> Result<()> {
    connection.execute(
        "
        INSERT INTO template_bundles (
          id, title, description, category_id, toolchain, tags_json, source, bundle_kind,
          source_bundle_id, favorite, is_hidden, save_state, sort_order, created_at, updated_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'built_in', ?7, NULL, 0, 0, 'saved', ?8, ?9, ?9)
        ON CONFLICT(id) DO UPDATE SET
          title = excluded.title,
          description = excluded.description,
          category_id = excluded.category_id,
          toolchain = excluded.toolchain,
          tags_json = excluded.tags_json,
          source = 'built_in',
          bundle_kind = excluded.bundle_kind,
          sort_order = excluded.sort_order,
          updated_at = excluded.updated_at
        ",
        params![
            seed.id,
            seed.title,
            seed.description,
            seed.category_id,
            seed.toolchain,
            serde_json::to_string(&seed.tags)?,
            seed.bundle_kind.as_db_value(),
            seed.sort_order,
            now
        ],
    )?;

    let active_step_ids = seed
        .steps
        .iter()
        .map(|step| step.id.clone())
        .collect::<Vec<_>>();
    for step in &seed.steps {
        connection.execute(
            "
            INSERT INTO template_steps (
              id, bundle_id, step_key, title, description, prompt_body, prompt_render_mode,
              trigger_type, copy_mode, recommended_order, parent_step_id, branch_key,
              branch_label, next_steps_json, source_prompt_id, prompt_source_mode, created_at, updated_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, NULL, 'inline', ?15, ?15)
            ON CONFLICT(id) DO UPDATE SET
              bundle_id = excluded.bundle_id,
              step_key = excluded.step_key,
              title = excluded.title,
              description = excluded.description,
              prompt_body = excluded.prompt_body,
              prompt_render_mode = excluded.prompt_render_mode,
              trigger_type = excluded.trigger_type,
              copy_mode = excluded.copy_mode,
              recommended_order = excluded.recommended_order,
              parent_step_id = excluded.parent_step_id,
              branch_key = excluded.branch_key,
              branch_label = excluded.branch_label,
              next_steps_json = excluded.next_steps_json,
              source_prompt_id = excluded.source_prompt_id,
              prompt_source_mode = excluded.prompt_source_mode,
              updated_at = excluded.updated_at
            ",
            params![
                step.id,
                seed.id,
                step.step_key,
                step.title,
                step.description,
                step.prompt_body,
                step.prompt_render_mode,
                step.trigger_type,
                step.copy_mode,
                step.recommended_order,
                step.parent_step_id,
                step.branch_key,
                step.branch_label,
                serde_json::to_string(&step.next_steps)?,
                now
            ],
        )?;

        let active_variable_ids = step
            .variables
            .iter()
            .map(|variable| variable.id.clone())
            .collect::<Vec<_>>();
        for variable in &step.variables {
            connection.execute(
                "
                INSERT INTO template_variables (
                  id, step_id, variable_key, label, kind, required, default_value, options_json,
                  help_text, example, validation_rule, sort_order, created_at, updated_at
                )
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?13)
                ON CONFLICT(id) DO UPDATE SET
                  step_id = excluded.step_id,
                  variable_key = excluded.variable_key,
                  label = excluded.label,
                  kind = excluded.kind,
                  required = excluded.required,
                  default_value = excluded.default_value,
                  options_json = excluded.options_json,
                  help_text = excluded.help_text,
                  example = excluded.example,
                  validation_rule = excluded.validation_rule,
                  sort_order = excluded.sort_order,
                  updated_at = excluded.updated_at
                ",
                params![
                    variable.id,
                    step.id,
                    variable.variable_key,
                    variable.label,
                    variable.kind.as_db_value(),
                    variable.required as i64,
                    variable.default_value,
                    serde_json::to_string(&variable.options)?,
                    variable.help_text,
                    variable.example,
                    variable.validation_rule,
                    variable.sort_order,
                    now
                ],
            )?;
        }
        prune_stale_step_variables(connection, &step.id, &active_variable_ids)?;
    }
    prune_stale_bundle_steps(connection, &seed.id, &active_step_ids)?;
    Ok(())
}

fn seed_default_profile(connection: &Connection) -> Result<()> {
    connection.execute(
        "
        INSERT OR IGNORE INTO template_profiles (id, title, scope, repo_path, defaults_json, created_at, updated_at)
        VALUES (?1, ?2, 'global', '', ?3, ?4, ?4)
        ",
        params![
            DEFAULT_PROFILE_ID,
            "Starter Defaults",
            json!({
                "repo_path": "",
                "branch_name": "main",
                "version": "v0.2.1",
                "service_name": "app",
                "docs_root": "docs/beacon/v0.2.1"
            })
            .to_string(),
            now_string()
        ],
    )?;
    Ok(())
}

fn has_built_in_bundles(connection: &Connection) -> Result<bool> {
    let count = connection.query_row(
        "SELECT COUNT(1) FROM template_bundles WHERE source = 'built_in'",
        [],
        |row| row.get::<_, i64>(0),
    )?;
    Ok(count > 0)
}

fn prune_stale_built_in_bundles(
    connection: &Connection,
    active_bundle_ids: &[String],
) -> Result<()> {
    let mut statement =
        connection.prepare("SELECT id FROM template_bundles WHERE source = 'built_in'")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    let existing = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    for bundle_id in existing {
        if active_bundle_ids.iter().any(|id| id == &bundle_id) {
            continue;
        }
        delete_bundle_tree(connection, &bundle_id)?;
    }
    Ok(())
}

fn prune_stale_bundle_steps(
    connection: &Connection,
    bundle_id: &str,
    active_step_ids: &[String],
) -> Result<()> {
    let mut statement = connection.prepare("SELECT id FROM template_steps WHERE bundle_id = ?1")?;
    let rows = statement.query_map(params![bundle_id], |row| row.get::<_, String>(0))?;
    let existing = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    for step_id in existing {
        if active_step_ids.iter().any(|id| id == &step_id) {
            continue;
        }
        connection.execute(
            "DELETE FROM template_variables WHERE step_id = ?1",
            params![step_id],
        )?;
        connection.execute("DELETE FROM template_steps WHERE id = ?1", params![step_id])?;
    }
    Ok(())
}

fn prune_stale_step_variables(
    connection: &Connection,
    step_id: &str,
    active_variable_ids: &[String],
) -> Result<()> {
    let mut statement =
        connection.prepare("SELECT id FROM template_variables WHERE step_id = ?1")?;
    let rows = statement.query_map(params![step_id], |row| row.get::<_, String>(0))?;
    let existing = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    for variable_id in existing {
        if active_variable_ids.iter().any(|id| id == &variable_id) {
            continue;
        }
        connection.execute(
            "DELETE FROM template_variables WHERE id = ?1",
            params![variable_id],
        )?;
    }
    Ok(())
}

fn delete_bundle_tree(connection: &Connection, bundle_id: &str) -> Result<()> {
    let step_ids = list_steps_by_bundle(connection, bundle_id)?
        .into_iter()
        .map(|step| step.id)
        .collect::<Vec<_>>();
    for step_id in step_ids {
        connection.execute(
            "DELETE FROM template_variables WHERE step_id = ?1",
            params![step_id],
        )?;
        connection.execute(
            "DELETE FROM rendered_history WHERE step_id = ?1",
            params![step_id],
        )?;
    }
    connection.execute(
        "DELETE FROM template_steps WHERE bundle_id = ?1",
        params![bundle_id],
    )?;
    connection.execute(
        "DELETE FROM rendered_history WHERE bundle_id = ?1",
        params![bundle_id],
    )?;
    connection.execute(
        "DELETE FROM template_bundles WHERE id = ?1",
        params![bundle_id],
    )?;
    Ok(())
}

pub fn list_bundles(connection: &Connection, include_hidden: bool) -> Result<Vec<TemplateBundle>> {
    let sql = if include_hidden {
        "
        SELECT
          b.id, b.title, b.description, b.category_id, b.toolchain, b.tags_json, b.source,
          b.bundle_kind, b.source_bundle_id, b.favorite, b.is_hidden, b.save_state, b.sort_order,
          COALESCE(COUNT(DISTINCT s.id), 0) AS step_count,
          COALESCE(COUNT(v.id), 0) AS variable_count,
          b.created_at, b.updated_at
        FROM template_bundles b
        LEFT JOIN template_steps s ON s.bundle_id = b.id
        LEFT JOIN template_variables v ON v.step_id = s.id
        GROUP BY b.id
        ORDER BY b.favorite DESC, b.sort_order ASC, b.updated_at DESC, b.title COLLATE NOCASE ASC
        "
    } else {
        "
        SELECT
          b.id, b.title, b.description, b.category_id, b.toolchain, b.tags_json, b.source,
          b.bundle_kind, b.source_bundle_id, b.favorite, b.is_hidden, b.save_state, b.sort_order,
          COALESCE(COUNT(DISTINCT s.id), 0) AS step_count,
          COALESCE(COUNT(v.id), 0) AS variable_count,
          b.created_at, b.updated_at
        FROM template_bundles b
        LEFT JOIN template_steps s ON s.bundle_id = b.id
        LEFT JOIN template_variables v ON v.step_id = s.id
        WHERE b.is_hidden = 0
        GROUP BY b.id
        ORDER BY b.favorite DESC, b.sort_order ASC, b.updated_at DESC, b.title COLLATE NOCASE ASC
        "
    };
    let mut statement = connection.prepare(sql)?;
    let rows = statement.query_map([], bundle_from_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(Into::into)
}

fn list_steps(connection: &Connection) -> Result<Vec<TemplateStep>> {
    let mut statement = connection.prepare(
        "
        SELECT
          s.id, s.bundle_id, s.step_key, s.title, s.description, s.prompt_body,
          s.prompt_render_mode, s.trigger_type, s.copy_mode, s.recommended_order,
          s.parent_step_id, s.branch_key, s.branch_label, s.next_steps_json,
          s.source_prompt_id, s.prompt_source_mode,
          s.created_at, s.updated_at
        FROM template_steps s
        JOIN template_bundles b ON b.id = s.bundle_id
        WHERE b.is_hidden = 0
        ORDER BY b.sort_order ASC, s.recommended_order ASC, s.title COLLATE NOCASE ASC
        ",
    )?;
    let rows = statement.query_map([], step_from_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(Into::into)
}

pub fn list_steps_by_bundle(connection: &Connection, bundle_id: &str) -> Result<Vec<TemplateStep>> {
    let mut statement = connection.prepare(
        "
        SELECT
          id, bundle_id, step_key, title, description, prompt_body, prompt_render_mode,
          trigger_type, copy_mode, recommended_order, parent_step_id, branch_key, branch_label,
          next_steps_json, source_prompt_id, prompt_source_mode, created_at, updated_at
        FROM template_steps
        WHERE bundle_id = ?1
        ORDER BY recommended_order ASC, title COLLATE NOCASE ASC
        ",
    )?;
    let rows = statement.query_map(params![bundle_id], step_from_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(Into::into)
}

fn list_variables(connection: &Connection) -> Result<Vec<TemplateVariable>> {
    let mut statement = connection.prepare(
        "
        SELECT
          v.id, v.step_id, v.variable_key, v.label, v.kind, v.required, v.default_value,
          v.options_json, v.help_text, v.example, v.validation_rule, v.sort_order,
          v.created_at, v.updated_at
        FROM template_variables v
        JOIN template_steps s ON s.id = v.step_id
        JOIN template_bundles b ON b.id = s.bundle_id
        WHERE b.is_hidden = 0
        ORDER BY s.recommended_order ASC, v.sort_order ASC, v.variable_key COLLATE NOCASE ASC
        ",
    )?;
    let rows = statement.query_map([], variable_from_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(Into::into)
}

fn list_variables_for_bundle(
    connection: &Connection,
    bundle_id: &str,
) -> Result<Vec<TemplateVariable>> {
    let mut statement = connection.prepare(
        "
        SELECT
          v.id, v.step_id, v.variable_key, v.label, v.kind, v.required, v.default_value,
          v.options_json, v.help_text, v.example, v.validation_rule, v.sort_order,
          v.created_at, v.updated_at
        FROM template_variables v
        JOIN template_steps s ON s.id = v.step_id
        WHERE s.bundle_id = ?1
        ORDER BY s.recommended_order ASC, v.sort_order ASC, v.variable_key COLLATE NOCASE ASC
        ",
    )?;
    let rows = statement.query_map(params![bundle_id], variable_from_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(Into::into)
}

pub fn list_variables_by_step(
    connection: &Connection,
    step_id: &str,
) -> Result<Vec<TemplateVariable>> {
    let mut statement = connection.prepare(
        "
        SELECT id, step_id, variable_key, label, kind, required, default_value, options_json,
               help_text, example, validation_rule, sort_order, created_at, updated_at
        FROM template_variables
        WHERE step_id = ?1
        ORDER BY sort_order ASC, variable_key COLLATE NOCASE ASC
        ",
    )?;
    let rows = statement.query_map(params![step_id], variable_from_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(Into::into)
}

pub fn list_profiles(connection: &Connection) -> Result<Vec<TemplateProfile>> {
    let mut statement = connection.prepare(
        "
        SELECT id, title, scope, repo_path, defaults_json, created_at, updated_at
        FROM template_profiles
        ORDER BY CASE scope WHEN 'global' THEN 0 ELSE 1 END, title COLLATE NOCASE ASC
        ",
    )?;
    let rows = statement.query_map([], profile_from_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(Into::into)
}

pub fn get_recent_rendered_history(connection: &Connection) -> Result<Vec<RenderHistoryItem>> {
    let mut statement = connection.prepare(
        "
        SELECT
          h.id, h.bundle_id, b.title, h.step_id, s.title, h.profile_id, p.title,
          h.variables_json, h.rendered_body, h.copied_at
        FROM rendered_history h
        LEFT JOIN template_bundles b ON b.id = h.bundle_id
        LEFT JOIN template_steps s ON s.id = h.step_id
        LEFT JOIN template_profiles p ON p.id = h.profile_id
        ORDER BY h.copied_at DESC
        LIMIT 20
        ",
    )?;
    let rows = statement.query_map([], render_history_from_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(Into::into)
}

fn get_bundle(connection: &Connection, bundle_id: &str) -> Result<Option<TemplateBundle>> {
    connection
        .query_row(
            "
            SELECT
              b.id, b.title, b.description, b.category_id, b.toolchain, b.tags_json, b.source,
              b.bundle_kind, b.source_bundle_id, b.favorite, b.is_hidden, b.save_state, b.sort_order,
              COALESCE(COUNT(DISTINCT s.id), 0) AS step_count,
              COALESCE(COUNT(v.id), 0) AS variable_count,
              b.created_at, b.updated_at
            FROM template_bundles b
            LEFT JOIN template_steps s ON s.bundle_id = b.id
            LEFT JOIN template_variables v ON v.step_id = s.id
            WHERE b.id = ?1
            GROUP BY b.id
            ",
            params![bundle_id],
            bundle_from_row,
        )
        .optional()
        .map_err(Into::into)
}

fn get_step(connection: &Connection, step_id: &str) -> Result<Option<TemplateStep>> {
    connection
        .query_row(
            "
            SELECT id, bundle_id, step_key, title, description, prompt_body, prompt_render_mode,
                   trigger_type, copy_mode, recommended_order, parent_step_id, branch_key,
                   branch_label, next_steps_json, source_prompt_id, prompt_source_mode, created_at, updated_at
            FROM template_steps
            WHERE id = ?1
            LIMIT 1
            ",
            params![step_id],
            step_from_row,
        )
        .optional()
        .map_err(Into::into)
}

fn get_profile(connection: &Connection, profile_id: &str) -> Result<Option<TemplateProfile>> {
    connection
        .query_row(
            "
            SELECT id, title, scope, repo_path, defaults_json, created_at, updated_at
            FROM template_profiles
            WHERE id = ?1
            LIMIT 1
            ",
            params![profile_id],
            profile_from_row,
        )
        .optional()
        .map_err(Into::into)
}

fn load_profile_defaults(
    connection: &Connection,
    profile_id: &str,
) -> Result<BTreeMap<String, String>> {
    Ok(get_profile(connection, profile_id)?
        .ok_or_else(|| anyhow!("Profile 不存在"))?
        .defaults)
}

#[derive(Debug, Clone)]
struct PromptSourceRow {
    id: String,
    title: String,
    body: String,
    category_id: String,
    category_name: String,
}

fn ensure_workflow_schema(connection: &Connection) -> Result<()> {
    ensure_column(
        connection,
        "template_bundles",
        "save_state",
        "TEXT NOT NULL DEFAULT 'saved'",
    )?;
    ensure_column(connection, "template_steps", "source_prompt_id", "TEXT")?;
    ensure_column(
        connection,
        "template_steps",
        "prompt_source_mode",
        "TEXT NOT NULL DEFAULT 'inline'",
    )?;
    Ok(())
}

fn ensure_column(
    connection: &Connection,
    table: &str,
    column: &str,
    definition: &str,
) -> Result<()> {
    if table_has_column(connection, table, column)? {
        return Ok(());
    }
    connection.execute(
        &format!("ALTER TABLE {table} ADD COLUMN {column} {definition}"),
        [],
    )?;
    Ok(())
}

fn table_has_column(connection: &Connection, table: &str, column: &str) -> Result<bool> {
    let pragma = format!("PRAGMA table_info({table})");
    let mut statement = connection.prepare(&pragma)?;
    let rows = statement.query_map([], |row| row.get::<_, String>(1))?;
    let columns = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(columns.iter().any(|existing| existing == column))
}

fn normalize_bundle_save_state(value: Option<&str>) -> Result<&'static str> {
    match value.unwrap_or(DEFAULT_BUNDLE_SAVE_STATE).trim() {
        "" | "saved" => Ok("saved"),
        "draft" => Ok("draft"),
        other => Err(anyhow!("不支持的工作流保存状态：{other}")),
    }
}

fn normalize_step_source_mode(value: Option<&str>) -> Result<&'static str> {
    match value.unwrap_or(DEFAULT_STEP_SOURCE_MODE).trim() {
        "" | "inline" => Ok("inline"),
        "reference" => Ok("reference"),
        "snapshot" => Ok("snapshot"),
        other => Err(anyhow!("不支持的步骤来源模式：{other}")),
    }
}

fn load_prompt_sources_in_order(
    connection: &Connection,
    prompt_ids: &[String],
) -> Result<Vec<PromptSourceRow>> {
    let mut prompts: Vec<PromptSourceRow> = Vec::new();
    for prompt_id in prompt_ids {
        if prompts.iter().any(|prompt| prompt.id == *prompt_id) {
            continue;
        }
        let prompt = connection
            .query_row(
                "
                SELECT p.id, p.title, p.body, p.category_id, c.name
                FROM prompts p
                JOIN categories c ON c.id = p.category_id
                WHERE p.id = ?1 AND p.is_hidden = 0
                LIMIT 1
                ",
                params![prompt_id],
                |row| {
                    Ok(PromptSourceRow {
                        id: row.get(0)?,
                        title: row.get(1)?,
                        body: row.get(2)?,
                        category_id: row.get(3)?,
                        category_name: row.get(4)?,
                    })
                },
            )
            .optional()?;
        let Some(prompt) = prompt else {
            return Err(anyhow!("提示词不存在或已隐藏：{prompt_id}"));
        };
        prompts.push(prompt);
    }
    Ok(prompts)
}

fn resolve_step_prompt_body(connection: &Connection, step: &TemplateStep) -> Result<String> {
    if step.prompt_source_mode == "reference" {
        if let Some(source_prompt_id) = step.source_prompt_id.as_deref() {
            let body = connection
                .query_row(
                    "SELECT body FROM prompts WHERE id = ?1 LIMIT 1",
                    params![source_prompt_id],
                    |row| row.get::<_, String>(0),
                )
                .optional()?;
            if let Some(body) = body {
                return Ok(body);
            }
        }
    }
    Ok(step.prompt_body.clone())
}

fn insert_render_history(
    connection: &Connection,
    bundle: &TemplateBundle,
    step: &TemplateStep,
    profile: Option<&TemplateProfile>,
    variables: &BTreeMap<String, String>,
    rendered_body: &str,
) -> Result<RenderHistoryItem> {
    let id = format!("render-{}", Uuid::new_v4());
    let copied_at = now_string();
    connection.execute(
        "
        INSERT INTO rendered_history (id, bundle_id, step_id, profile_id, variables_json, rendered_body, copied_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
        ",
        params![
            id,
            bundle.id,
            step.id,
            profile.as_ref().map(|item| item.id.clone()),
            serde_json::to_string(variables)?,
            rendered_body,
            copied_at
        ],
    )?;
    connection
        .query_row(
            "
            SELECT
              h.id, h.bundle_id, b.title, h.step_id, s.title, h.profile_id, p.title,
              h.variables_json, h.rendered_body, h.copied_at
            FROM rendered_history h
            LEFT JOIN template_bundles b ON b.id = h.bundle_id
            LEFT JOIN template_steps s ON s.id = h.step_id
            LEFT JOIN template_profiles p ON p.id = h.profile_id
            WHERE h.id = ?1
            ",
            params![id],
            render_history_from_row,
        )
        .map_err(Into::into)
}

fn update_editable_step(connection: &Connection, input: &EditableStepInput) -> Result<()> {
    let title = input.title.trim();
    let description = input.description.trim();
    let prompt_body = normalize_multiline(&input.prompt_body);
    let trigger_type = input.trigger_type.trim();
    let copy_mode = input.copy_mode.trim();
    if title.is_empty() || prompt_body.is_empty() || trigger_type.is_empty() || copy_mode.is_empty()
    {
        return Err(anyhow!("步骤标题、正文、触发类型和复制模式不能为空"));
    }
    let recommended_order = input.recommended_order.unwrap_or_else(|| {
        connection
            .query_row(
                "SELECT COALESCE(recommended_order, 0) FROM template_steps WHERE id = ?1",
                params![input.id],
                |row| row.get::<_, i64>(0),
            )
            .unwrap_or(0)
    });
    let prompt_source_mode = normalize_step_source_mode(input.prompt_source_mode.as_deref())?;
    connection.execute(
        "
        UPDATE template_steps
        SET title = ?1, description = ?2, prompt_body = ?3, trigger_type = ?4,
            copy_mode = ?5, recommended_order = ?6, parent_step_id = ?7, branch_key = ?8,
            branch_label = ?9, next_steps_json = ?10, source_prompt_id = ?11,
            prompt_source_mode = ?12, updated_at = ?13
        WHERE id = ?14
        ",
        params![
            title,
            description,
            prompt_body,
            trigger_type,
            copy_mode,
            recommended_order,
            input.parent_step_id,
            input.branch_key,
            input.branch_label,
            serde_json::to_string(&input.next_steps)?,
            input.source_prompt_id,
            prompt_source_mode,
            now_string(),
            input.id
        ],
    )?;
    Ok(())
}

fn build_preview(
    prompt_body: &str,
    variables: &[TemplateVariable],
    profile_defaults: &BTreeMap<String, String>,
    submitted: &BTreeMap<String, String>,
) -> Result<RenderPreview> {
    let mut rendered = prompt_body.to_string();
    let mut missing_required = Vec::new();
    let mut warnings = Vec::new();
    let mut resolved_variables = BTreeMap::new();
    let mut invalid_inputs = Vec::new();

    for variable in variables {
        let placeholder = format!("{{{{{}}}}}", variable.variable_key);
        let resolved = resolve_variable_value(
            variable,
            profile_defaults,
            submitted,
            &mut warnings,
            &mut invalid_inputs,
        );
        match resolved {
            Some(value) if !value.trim().is_empty() => {
                rendered = rendered.replace(&placeholder, &value);
                resolved_variables.insert(variable.variable_key.clone(), value);
            }
            Some(value) => {
                rendered = rendered.replace(&placeholder, &value);
                resolved_variables.insert(variable.variable_key.clone(), value);
            }
            None if variable.required => {
                missing_required.push(variable.label.clone());
            }
            None => {
                rendered = rendered.replace(&placeholder, "");
                resolved_variables.insert(variable.variable_key.clone(), String::new());
            }
        }
    }

    for placeholder_key in extract_placeholders(prompt_body) {
        if variables
            .iter()
            .any(|variable| variable.variable_key == placeholder_key)
        {
            continue;
        }
        warnings.push(format!("发现未建模占位符：{{{{{placeholder_key}}}}}"));
    }

    let unresolved = extract_placeholders(&rendered);
    if !unresolved.is_empty() {
        for key in unresolved {
            if !warnings.iter().any(|warning| warning.contains(&key)) {
                warnings.push(format!("仍有未替换占位符：{{{{{key}}}}}"));
            }
        }
    }

    let can_copy = invalid_inputs.is_empty()
        && extract_placeholders(&rendered).is_empty()
        && missing_required.is_empty();

    Ok(RenderPreview {
        rendered_body: rendered,
        missing_required,
        warnings,
        resolved_variables,
        can_copy,
    })
}

fn resolve_variable_value(
    variable: &TemplateVariable,
    profile_defaults: &BTreeMap<String, String>,
    submitted: &BTreeMap<String, String>,
    warnings: &mut Vec<String>,
    invalid_inputs: &mut Vec<String>,
) -> Option<String> {
    let candidate = submitted
        .get(&variable.variable_key)
        .cloned()
        .or_else(|| profile_defaults.get(&variable.variable_key).cloned())
        .or_else(|| {
            if variable.default_value.trim().is_empty() {
                None
            } else {
                Some(variable.default_value.clone())
            }
        });

    match variable.kind {
        VariableKind::Enum => {
            if let Some(value) = candidate.clone() {
                if value.trim().is_empty() {
                    return None;
                }
                let is_valid = variable.options.iter().any(|option| option.value == value);
                if !is_valid {
                    warnings.push(format!(
                        "{} 需要从枚举项中选择，收到 `{}`",
                        variable.label, value
                    ));
                    invalid_inputs.push(variable.variable_key.clone());
                    return None;
                }
                return Some(value);
            }
            None
        }
        VariableKind::Boolean => {
            if let Some(value) = candidate.clone() {
                let normalized = value.trim().to_ascii_lowercase();
                match normalized.as_str() {
                    "true" | "false" => Some(normalized),
                    "yes" => Some("true".into()),
                    "no" => Some("false".into()),
                    "1" => Some("true".into()),
                    "0" => Some("false".into()),
                    "" => None,
                    _ => {
                        warnings.push(format!("{} 只接受 true / false", variable.label));
                        invalid_inputs.push(variable.variable_key.clone());
                        None
                    }
                }
            } else {
                None
            }
        }
        _ => candidate.map(|value| normalize_multiline(&value)),
    }
}

fn normalize_render_inputs(value: &Value) -> BTreeMap<String, String> {
    match value {
        Value::Object(map) => map
            .iter()
            .map(|(key, value)| {
                let stringified = match value {
                    Value::String(inner) => inner.clone(),
                    Value::Bool(inner) => inner.to_string(),
                    Value::Number(inner) => inner.to_string(),
                    Value::Null => String::new(),
                    _ => value.to_string(),
                };
                (key.clone(), stringified)
            })
            .collect(),
        _ => BTreeMap::new(),
    }
}

fn normalize_profile_scope(scope: &str) -> Result<String> {
    let normalized = scope.trim().to_ascii_lowercase();
    match normalized.as_str() {
        "global" | "project" => Ok(normalized),
        _ => Err(anyhow!("Profile scope 只支持 global / project")),
    }
}

fn normalize_profile_defaults(defaults: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    defaults
        .iter()
        .filter_map(|(key, value)| {
            let key = key.trim();
            if key.is_empty() {
                return None;
            }
            Some((key.to_string(), value.trim().to_string()))
        })
        .collect()
}

fn next_bundle_sort_order(connection: &Connection) -> Result<i64> {
    connection
        .query_row(
            "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM template_bundles",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map_err(Into::into)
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

fn get_setting(connection: &Connection, key: &str) -> Result<Option<String>> {
    let raw = connection
        .query_row(
            "SELECT value_json FROM app_settings WHERE key = ?1",
            params![key],
            |row| row.get::<_, String>(0),
        )
        .optional()?;
    raw.map(|value| serde_json::from_str::<String>(&value).context("invalid app setting"))
        .transpose()
}

fn write_setting(connection: &Connection, key: &str, value: &str) -> Result<()> {
    connection.execute(
        "
        INSERT INTO app_settings (key, value_json, updated_at)
        VALUES (?1, ?2, ?3)
        ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at
        ",
        params![key, json!(value).to_string(), now_string()],
    )?;
    Ok(())
}

fn bundle_from_row(row: &Row<'_>) -> rusqlite::Result<TemplateBundle> {
    let tags_json: String = row.get(5)?;
    Ok(TemplateBundle {
        id: row.get(0)?,
        title: row.get(1)?,
        description: row.get(2)?,
        category_id: row.get(3)?,
        toolchain: row.get(4)?,
        tags: serde_json::from_str(&tags_json).unwrap_or_default(),
        source: TemplateSource::from_db_value(&row.get::<_, String>(6)?),
        bundle_kind: BundleKind::from_db_value(&row.get::<_, String>(7)?),
        source_bundle_id: row.get(8)?,
        favorite: row.get::<_, i64>(9)? == 1,
        is_hidden: row.get::<_, i64>(10)? == 1,
        save_state: row.get(11)?,
        sort_order: row.get(12)?,
        step_count: row.get(13)?,
        variable_count: row.get(14)?,
        created_at: row.get(15)?,
        updated_at: row.get(16)?,
    })
}

fn step_from_row(row: &Row<'_>) -> rusqlite::Result<TemplateStep> {
    let next_steps_json: String = row.get(13)?;
    Ok(TemplateStep {
        id: row.get(0)?,
        bundle_id: row.get(1)?,
        step_key: row.get(2)?,
        title: row.get(3)?,
        description: row.get(4)?,
        prompt_body: row.get(5)?,
        prompt_render_mode: row.get(6)?,
        trigger_type: row.get(7)?,
        copy_mode: row.get(8)?,
        recommended_order: row.get(9)?,
        parent_step_id: row.get(10)?,
        branch_key: row.get(11)?,
        branch_label: row.get(12)?,
        next_steps: serde_json::from_str(&next_steps_json).unwrap_or_default(),
        source_prompt_id: row.get(14)?,
        prompt_source_mode: row.get(15)?,
        created_at: row.get(16)?,
        updated_at: row.get(17)?,
    })
}

fn variable_from_row(row: &Row<'_>) -> rusqlite::Result<TemplateVariable> {
    let options_json: String = row.get(7)?;
    Ok(TemplateVariable {
        id: row.get(0)?,
        step_id: row.get(1)?,
        variable_key: row.get(2)?,
        label: row.get(3)?,
        kind: VariableKind::from_db_value(&row.get::<_, String>(4)?),
        required: row.get::<_, i64>(5)? == 1,
        default_value: row.get(6)?,
        options: serde_json::from_str(&options_json).unwrap_or_default(),
        help_text: row.get(8)?,
        example: row.get(9)?,
        validation_rule: row.get(10)?,
        sort_order: row.get(11)?,
        created_at: row.get(12)?,
        updated_at: row.get(13)?,
    })
}

fn profile_from_row(row: &Row<'_>) -> rusqlite::Result<TemplateProfile> {
    let defaults_json: String = row.get(4)?;
    Ok(TemplateProfile {
        id: row.get(0)?,
        title: row.get(1)?,
        scope: row.get(2)?,
        repo_path: row.get(3)?,
        defaults: serde_json::from_str(&defaults_json).unwrap_or_default(),
        created_at: row.get(5)?,
        updated_at: row.get(6)?,
    })
}

fn render_history_from_row(row: &Row<'_>) -> rusqlite::Result<RenderHistoryItem> {
    let variables_json: String = row.get(7)?;
    Ok(RenderHistoryItem {
        id: row.get(0)?,
        bundle_id: row.get(1)?,
        bundle_title: row.get(2)?,
        step_id: row.get(3)?,
        step_title: row.get(4)?,
        profile_id: row.get(5)?,
        profile_title: row.get(6)?,
        variables: serde_json::from_str(&variables_json).unwrap_or_default(),
        rendered_body: row.get(8)?,
        copied_at: row.get(9)?,
    })
}

fn extract_placeholders(body: &str) -> Vec<String> {
    let mut placeholders = Vec::new();
    let mut cursor = 0;
    while let Some(start) = body[cursor..].find("{{") {
        let start_index = cursor + start + 2;
        let remaining = &body[start_index..];
        let Some(end) = remaining.find("}}") else {
            break;
        };
        let key = remaining[..end].trim();
        if !key.is_empty() {
            let value = key.to_string();
            if !placeholders.contains(&value) {
                placeholders.push(value);
            }
        }
        cursor = start_index + end + 2;
    }
    placeholders
}

fn normalize_multiline(raw: &str) -> String {
    raw.replace("\r\n", "\n")
        .replace('\r', "\n")
        .trim()
        .to_string()
}

fn write_clipboard_text(value: &str) -> Result<()> {
    let mut clipboard = Clipboard::new().context("访问剪贴板失败")?;
    clipboard
        .set_text(value.to_string())
        .context("写入剪贴板失败")
}

fn now_string() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_else(|_| "1970-01-01T00:00:00Z".into())
}

fn option(label: &str, value: &str) -> TemplateVariableOption {
    TemplateVariableOption {
        label: label.into(),
        value: value.into(),
    }
}

fn var(
    id: &str,
    key: &str,
    label: &str,
    kind: VariableKind,
    required: bool,
    default_value: &str,
    help_text: &str,
    example: &str,
    sort_order: i64,
) -> VariableSeed {
    VariableSeed {
        id: id.into(),
        variable_key: key.into(),
        label: label.into(),
        kind,
        required,
        default_value: default_value.into(),
        options: Vec::new(),
        help_text: help_text.into(),
        example: example.into(),
        validation_rule: String::new(),
        sort_order,
    }
}

fn enum_var(
    id: &str,
    key: &str,
    label: &str,
    required: bool,
    default_value: &str,
    options: Vec<TemplateVariableOption>,
    help_text: &str,
    example: &str,
    sort_order: i64,
) -> VariableSeed {
    VariableSeed {
        id: id.into(),
        variable_key: key.into(),
        label: label.into(),
        kind: VariableKind::Enum,
        required,
        default_value: default_value.into(),
        options,
        help_text: help_text.into(),
        example: example.into(),
        validation_rule: String::new(),
        sort_order,
    }
}

fn step(
    id: &str,
    step_key: &str,
    title: &str,
    description: &str,
    prompt_body: &str,
    trigger_type: &str,
    copy_mode: &str,
    recommended_order: i64,
    parent_step_id: Option<&str>,
    branch_key: Option<&str>,
    branch_label: Option<&str>,
    next_steps: Vec<&str>,
    variables: Vec<VariableSeed>,
) -> StepSeed {
    StepSeed {
        id: id.into(),
        step_key: step_key.into(),
        title: title.into(),
        description: description.into(),
        prompt_body: normalize_multiline(prompt_body),
        prompt_render_mode: "markdown".into(),
        trigger_type: trigger_type.into(),
        copy_mode: copy_mode.into(),
        recommended_order,
        parent_step_id: parent_step_id.map(str::to_string),
        branch_key: branch_key.map(str::to_string),
        branch_label: branch_label.map(str::to_string),
        next_steps: next_steps.into_iter().map(str::to_string).collect(),
        variables,
    }
}

fn bundle(
    id: &str,
    title: &str,
    description: &str,
    category_id: &str,
    toolchain: &str,
    tags: Vec<&str>,
    bundle_kind: BundleKind,
    sort_order: i64,
    steps: Vec<StepSeed>,
) -> BundleSeed {
    BundleSeed {
        id: id.into(),
        title: title.into(),
        description: description.into(),
        category_id: category_id.into(),
        toolchain: toolchain.into(),
        tags: tags.into_iter().map(str::to_string).collect(),
        bundle_kind,
        sort_order,
        steps,
    }
}

fn built_in_bundle_seeds() -> Vec<BundleSeed> {
    vec![
        bundle(
            "bundle-official-feature-delivery",
            "Feature Delivery",
            "Generic feature-delivery pack for planning, implementation, optional review, verification, and closure.",
            "feature_delivery",
            "general",
            vec!["feature-delivery", "planning", "implementation", "release"],
            BundleKind::Official,
            0,
            vec![
                step(
                    "step-feature-preflight",
                    "preflight",
                    "Preflight Context",
                    "Restate the feature, scope, and operating boundaries before doing any edits.",
                    r#"You are preparing to deliver **{{feature_name}}**.

Context
- repo: {{repo_path}}
- docs root: {{docs_root}}
- PRD: {{prd_path}}
- branch: {{branch_name}}
- service: {{service_name}}

Do:
1. Restate the objective for {{feature_name}} in two sentences.
2. List the files or modules most likely to change inside {{repo_path}}.
3. Call out risky assumptions and missing inputs.
4. Do not edit anything yet; return a compact preflight summary."#,
                    "chat",
                    "single",
                    0,
                    None,
                    None,
                    None,
                    vec!["step-feature-plan"],
                    vec![
                        var("var-feature-preflight-feature-name", "feature_name", "Feature name", VariableKind::Text, true, "", "Name the feature or outcome you are delivering.", "workflow bundles", 0),
                        var("var-feature-preflight-repo-path", "repo_path", "Repo path", VariableKind::Path, true, "", "Absolute or relative repo path.", "/Users/me/project", 1),
                        var("var-feature-preflight-docs-root", "docs_root", "Docs root", VariableKind::Path, false, "docs/beacon/v0.2.1", "Documentation root used for source-of-truth materials.", "docs/beacon/v0.2.1", 2),
                        var("var-feature-preflight-prd-path", "prd_path", "PRD path", VariableKind::Path, true, "", "Primary PRD or spec file.", "docs/beacon/v0.2.1/prd/vibecode-ai-clipboard.md", 3),
                        var("var-feature-preflight-branch-name", "branch_name", "Branch name", VariableKind::Text, true, "main", "Current implementation branch.", "feature/workflow-bundles", 4),
                        var("var-feature-preflight-service-name", "service_name", "Service name", VariableKind::Text, false, "app", "Optional service/module focus.", "clipboard-app", 5),
                    ],
                ),
                step(
                    "step-feature-plan",
                    "planning",
                    "Implementation Plan",
                    "Turn the preflight into a file-level implementation and verification plan.",
                    r#"Plan delivery for **{{feature_name}}** in {{repo_path}}.

Use:
- PRD: {{prd_path}}
- branch: {{branch_name}}
- acceptance focus: {{acceptance_focus}}

Output:
1. File-level implementation plan.
2. Test plan for changed areas.
3. Verification commands to run locally.
4. Risks to watch while implementing {{feature_name}}.

Keep the plan compact and execution-ready."#,
                    "chat",
                    "single",
                    1,
                    Some("step-feature-preflight"),
                    None,
                    None,
                    vec!["step-feature-implement", "step-feature-review"],
                    vec![
                        var("var-feature-plan-feature-name", "feature_name", "Feature name", VariableKind::Text, true, "", "Name the feature or outcome.", "workflow bundles", 0),
                        var("var-feature-plan-repo-path", "repo_path", "Repo path", VariableKind::Path, true, "", "Repo containing the implementation.", "/Users/me/project", 1),
                        var("var-feature-plan-prd-path", "prd_path", "PRD path", VariableKind::Path, true, "", "Spec or PRD file.", "docs/beacon/v0.2.1/prd/vibecode-ai-clipboard.md", 2),
                        var("var-feature-plan-branch-name", "branch_name", "Branch name", VariableKind::Text, true, "main", "Working branch.", "feature/workflow-bundles", 3),
                        var("var-feature-plan-acceptance-focus", "acceptance_focus", "Acceptance focus", VariableKind::Textarea, false, "core flow, regressions, build", "Extra acceptance reminders.", "rendered preview must match copied output", 4),
                    ],
                ),
                step(
                    "step-feature-implement",
                    "implementation",
                    "Implement Main Path",
                    "Carry out the planned code changes on the main path.",
                    r#"Implement **{{feature_name}}** inside {{repo_path}} on branch {{branch_name}}.

Constraints:
- Keep the diff small and reviewable.
- Reuse existing patterns before adding abstractions.
- Update tests for {{service_name}}.
- Use {{prd_path}} as the only source of truth.
- If {{include_tests}} is true, lock new behavior with tests before risky edits.

At the end, summarize changed files and remaining risks."#,
                    "chat",
                    "single",
                    2,
                    Some("step-feature-plan"),
                    Some("main"),
                    Some("Recommended path"),
                    vec!["step-feature-verify"],
                    vec![
                        var("var-feature-implement-feature-name", "feature_name", "Feature name", VariableKind::Text, true, "", "Name the feature or outcome.", "workflow bundles", 0),
                        var("var-feature-implement-repo-path", "repo_path", "Repo path", VariableKind::Path, true, "", "Repo containing the implementation.", "/Users/me/project", 1),
                        var("var-feature-implement-branch-name", "branch_name", "Branch name", VariableKind::Text, true, "main", "Working branch.", "feature/workflow-bundles", 2),
                        var("var-feature-implement-service-name", "service_name", "Service name", VariableKind::Text, false, "app", "Primary service/module being changed.", "clipboard-app", 3),
                        var("var-feature-implement-prd-path", "prd_path", "PRD path", VariableKind::Path, true, "", "Spec or PRD file.", "docs/beacon/v0.2.1/prd/vibecode-ai-clipboard.md", 4),
                        enum_var("var-feature-implement-include-tests", "include_tests", "Include tests", true, "true", vec![option("true", "true"), option("false", "false")], "Whether the workflow should explicitly require test updates before risky edits.", "true", 5),
                    ],
                ),
                step(
                    "step-feature-review",
                    "review-branch",
                    "Optional Review Branch",
                    "Run a focused review branch before merging back into verification.",
                    r#"Review the current implementation plan for **{{feature_name}}**.

Focus on:
- risk area: {{risk_focus}}
- repo: {{repo_path}}
- service: {{service_name}}

Return:
1. Findings first.
2. What should change before verification.
3. Whether the optional branch can merge back into the main path."#,
                    "chat",
                    "single",
                    3,
                    Some("step-feature-plan"),
                    Some("review"),
                    Some("Optional review"),
                    vec!["step-feature-verify"],
                    vec![
                        var("var-feature-review-feature-name", "feature_name", "Feature name", VariableKind::Text, true, "", "Name the feature or outcome.", "workflow bundles", 0),
                        var("var-feature-review-repo-path", "repo_path", "Repo path", VariableKind::Path, true, "", "Repo under review.", "/Users/me/project", 1),
                        var("var-feature-review-service-name", "service_name", "Service name", VariableKind::Text, false, "app", "Primary service/module focus.", "clipboard-app", 2),
                        var("var-feature-review-risk-focus", "risk_focus", "Risk focus", VariableKind::Textarea, false, "correctness, regressions, edge cases", "Main risk areas to inspect.", "migration safety, prompt rendering parity", 3),
                    ],
                ),
                step(
                    "step-feature-verify",
                    "verification",
                    "Verify and Collect Evidence",
                    "Run the local verification loop and capture proof.",
                    r#"Verify **{{feature_name}}** in {{repo_path}}.

Run or request evidence for:
{{verification_commands}}

Report using this format:
- Diagnostics: PASS/FAIL
- Tests: PASS/FAIL
- Build: PASS/FAIL
- Regressions checked: {{regression_focus}}
- Remaining risk: {{remaining_risk}}

Do not claim completion without concrete output snippets."#,
                    "chat",
                    "single",
                    4,
                    Some("step-feature-implement"),
                    None,
                    None,
                    vec!["step-feature-close"],
                    vec![
                        var("var-feature-verify-feature-name", "feature_name", "Feature name", VariableKind::Text, true, "", "Feature being verified.", "workflow bundles", 0),
                        var("var-feature-verify-repo-path", "repo_path", "Repo path", VariableKind::Path, true, "", "Repo containing the implementation.", "/Users/me/project", 1),
                        var("var-feature-verify-verification-commands", "verification_commands", "Verification commands", VariableKind::Textarea, true, "pnpm build\npnpm test", "Commands or checks to run for final verification.", "pnpm build\npnpm tauri build", 2),
                        var("var-feature-verify-regression-focus", "regression_focus", "Regression focus", VariableKind::Textarea, false, "adjacent flows, build stability", "Related areas that need a regression glance.", "recently used, variant editing", 3),
                        var("var-feature-verify-remaining-risk", "remaining_risk", "Remaining risk", VariableKind::Textarea, false, "none", "Known residual risk after verification.", "workflow map layout polish", 4),
                    ],
                ),
                step(
                    "step-feature-close",
                    "closure",
                    "Closure and Handoff",
                    "Prepare the final handoff after verification passes.",
                    r#"Close out **{{feature_name}}**.

Handoff checklist:
1. Summarize changed files.
2. List verification proof from {{repo_path}}.
3. Note branch {{branch_name}} and release target {{version}}.
4. Capture follow-up items, if any.

Keep the final summary brief and evidence-first."#,
                    "chat",
                    "single",
                    5,
                    Some("step-feature-verify"),
                    None,
                    None,
                    vec![],
                    vec![
                        var("var-feature-close-feature-name", "feature_name", "Feature name", VariableKind::Text, true, "", "Feature or outcome being closed.", "workflow bundles", 0),
                        var("var-feature-close-repo-path", "repo_path", "Repo path", VariableKind::Path, true, "", "Repo for the final summary.", "/Users/me/project", 1),
                        var("var-feature-close-branch-name", "branch_name", "Branch name", VariableKind::Text, true, "main", "Branch to mention in handoff.", "feature/workflow-bundles", 2),
                        var("var-feature-close-version", "version", "Version", VariableKind::Text, false, "v0.2.1", "Release or milestone identifier.", "v0.2.1", 3),
                    ],
                ),
            ],
        ),
        bundle(
            "bundle-official-bugfix-loop",
            "Bugfix Closed Loop",
            "Generic bugfix pack for triage, reproduction, implementation, verification, and release notes.",
            "bugfix",
            "general",
            vec!["bugfix", "triage", "verification", "release"],
            BundleKind::Official,
            1,
            vec![
                step(
                    "step-bugfix-triage",
                    "triage",
                    "Bug Triage",
                    "Clarify the bug, impact, and entry points before reproducing it.",
                    r#"Triage bug **{{ticket_id}}**.

Context
- repo: {{repo_path}}
- branch: {{branch_name}}
- component: {{service_name}}
- summary: {{bug_summary}}

Output:
1. Suspected root-cause area.
2. Reproduction entry points.
3. Severity and user impact.
4. A plan for verifying the fix."#,
                    "chat",
                    "single",
                    0,
                    None,
                    None,
                    None,
                    vec!["step-bugfix-reproduce"],
                    vec![
                        var("var-bugfix-triage-ticket", "ticket_id", "Ticket id", VariableKind::Text, true, "", "Bug or ticket identifier.", "BUG-142", 0),
                        var("var-bugfix-triage-repo", "repo_path", "Repo path", VariableKind::Path, true, "", "Repo containing the bug.", "/Users/me/project", 1),
                        var("var-bugfix-triage-branch", "branch_name", "Branch name", VariableKind::Text, true, "main", "Current working branch.", "bugfix/workflow-preview", 2),
                        var("var-bugfix-triage-service", "service_name", "Service name", VariableKind::Text, false, "app", "Affected service/module.", "preview-engine", 3),
                        var("var-bugfix-triage-summary", "bug_summary", "Bug summary", VariableKind::Textarea, true, "", "Short description of the bug.", "preview copy button ignores required fields", 4),
                    ],
                ),
                step(
                    "step-bugfix-reproduce",
                    "reproduce",
                    "Reproduction and Failure Shape",
                    "Confirm the bug and describe the failing behavior precisely.",
                    r#"Reproduce bug **{{ticket_id}}** in {{repo_path}}.

Include:
- reproduction steps: {{reproduction_steps}}
- expected behavior: {{expected_behavior}}
- actual behavior: {{actual_behavior}}

Return:
1. Reproduction confidence.
2. Logs or evidence that show the failure.
3. The smallest likely fix surface."#,
                    "chat",
                    "single",
                    1,
                    Some("step-bugfix-triage"),
                    None,
                    None,
                    vec!["step-bugfix-fix", "step-bugfix-scope-review"],
                    vec![
                        var("var-bugfix-repro-ticket", "ticket_id", "Ticket id", VariableKind::Text, true, "", "Bug or ticket identifier.", "BUG-142", 0),
                        var("var-bugfix-repro-repo", "repo_path", "Repo path", VariableKind::Path, true, "", "Repo containing the bug.", "/Users/me/project", 1),
                        var("var-bugfix-repro-steps", "reproduction_steps", "Reproduction steps", VariableKind::Textarea, true, "", "Minimal steps to reproduce.", "open the fill panel and press copy with a required field empty", 2),
                        var("var-bugfix-repro-expected", "expected_behavior", "Expected behavior", VariableKind::Textarea, true, "", "Expected system behavior.", "copy should stay disabled until required fields are filled", 3),
                        var("var-bugfix-repro-actual", "actual_behavior", "Actual behavior", VariableKind::Textarea, true, "", "Actual system behavior.", "clipboard receives unresolved placeholders", 4),
                    ],
                ),
                step(
                    "step-bugfix-fix",
                    "fix",
                    "Implement Fix",
                    "Apply the smallest safe change for the confirmed bug.",
                    r#"Fix bug **{{ticket_id}}** in {{repo_path}}.

Constraints:
- keep the diff minimal
- update the regression test specified by {{regression_test}}
- do not broaden scope beyond {{fix_scope}}

At the end, summarize what changed and why the fix is safe."#,
                    "chat",
                    "single",
                    2,
                    Some("step-bugfix-reproduce"),
                    Some("main"),
                    Some("Recommended path"),
                    vec!["step-bugfix-verify"],
                    vec![
                        var("var-bugfix-fix-ticket", "ticket_id", "Ticket id", VariableKind::Text, true, "", "Bug or ticket identifier.", "BUG-142", 0),
                        var("var-bugfix-fix-repo", "repo_path", "Repo path", VariableKind::Path, true, "", "Repo containing the bug.", "/Users/me/project", 1),
                        var("var-bugfix-fix-test", "regression_test", "Regression test", VariableKind::Text, true, "pnpm test", "Named test or command that proves the fix.", "cargo test workflow_copy_blocks_on_missing_required", 2),
                        var("var-bugfix-fix-scope", "fix_scope", "Fix scope", VariableKind::Textarea, false, "the preview copy flow only", "Optional scope reminder.", "copy button and render validation only", 3),
                    ],
                ),
                step(
                    "step-bugfix-scope-review",
                    "scope-review",
                    "Optional Scope Review",
                    "Inspect nearby risk before final verification.",
                    r#"Review nearby impact for bug **{{ticket_id}}**.

Look at:
- adjacent surfaces: {{adjacent_surfaces}}
- repo: {{repo_path}}

Return the regressions most likely to appear if the fix drifts beyond scope."#,
                    "chat",
                    "single",
                    3,
                    Some("step-bugfix-reproduce"),
                    Some("review"),
                    Some("Optional review"),
                    vec!["step-bugfix-verify"],
                    vec![
                        var("var-bugfix-review-ticket", "ticket_id", "Ticket id", VariableKind::Text, true, "", "Bug or ticket identifier.", "BUG-142", 0),
                        var("var-bugfix-review-repo", "repo_path", "Repo path", VariableKind::Path, true, "", "Repo containing the bug.", "/Users/me/project", 1),
                        var("var-bugfix-review-adjacent", "adjacent_surfaces", "Adjacent surfaces", VariableKind::Textarea, false, "preview pane, recent renders, variants", "Areas to check for regressions.", "recently used panel, copy shortcut", 2),
                    ],
                ),
                step(
                    "step-bugfix-verify",
                    "verify",
                    "Verify Fix",
                    "Re-run the failure path, regression checks, and build proof.",
                    r#"Verify bugfix **{{ticket_id}}**.

Run:
{{verification_commands}}

Report:
- reproduced before fix: yes/no
- reproduced after fix: yes/no
- regression result: {{regression_result}}
- release note summary: {{release_note_summary}}"#,
                    "chat",
                    "single",
                    4,
                    Some("step-bugfix-fix"),
                    None,
                    None,
                    vec![],
                    vec![
                        var("var-bugfix-verify-ticket", "ticket_id", "Ticket id", VariableKind::Text, true, "", "Bug or ticket identifier.", "BUG-142", 0),
                        var("var-bugfix-verify-commands", "verification_commands", "Verification commands", VariableKind::Textarea, true, "pnpm build\npnpm test", "Commands or steps that prove the bugfix.", "cargo test workflow_copy_tracks_rendered_history", 1),
                        var("var-bugfix-verify-result", "regression_result", "Regression result", VariableKind::Textarea, false, "all affected flows passed", "Result of rerunning adjacent flows.", "copy stays disabled until required fields are filled", 2),
                        var("var-bugfix-verify-note", "release_note_summary", "Release note summary", VariableKind::Textarea, false, "fixes the preview copy guard", "Short changelog line.", "prevents unresolved placeholders from reaching the clipboard", 3),
                    ],
                ),
            ],
        ),
        bundle(
            "bundle-official-review-audit",
            "Review / Audit",
            "Generic review workflow for correctness, safety, and maintainability audits.",
            "review",
            "general",
            vec!["review", "audit", "quality"],
            BundleKind::Official,
            2,
            vec![
                step(
                    "step-review-scope",
                    "scope",
                    "Review Scope",
                    "Define the context and review lens before reading diffs.",
                    r#"Prepare a review for **{{artifact_name}}**.

Context
- repo: {{repo_path}}
- review goal: {{review_goal}}
- diff or artifact: {{artifact_path}}

Return the exact review lens and files you will inspect first."#,
                    "chat",
                    "single",
                    0,
                    None,
                    None,
                    None,
                    vec!["step-review-main", "step-review-security"],
                    vec![
                        var("var-review-scope-artifact", "artifact_name", "Artifact name", VariableKind::Text, true, "", "Name of the change, PR, or component under review.", "workflow snapshot command", 0),
                        var("var-review-scope-repo", "repo_path", "Repo path", VariableKind::Path, true, "", "Repo containing the change.", "/Users/me/project", 1),
                        var("var-review-scope-goal", "review_goal", "Review goal", VariableKind::Textarea, true, "correctness, maintainability, UX risks", "Primary review goal.", "check workflow preview and variant editing", 2),
                        var("var-review-scope-path", "artifact_path", "Artifact path", VariableKind::Path, true, "", "Path or PR range to review.", "src-tauri/src/workflow.rs", 3),
                    ],
                ),
                step(
                    "step-review-main",
                    "main-review",
                    "Main Review Pass",
                    "Run the general review pass and call out the highest-risk findings.",
                    r#"Review **{{artifact_name}}** with a correctness-first lens.

Inspect {{artifact_path}} inside {{repo_path}} and return:
1. Findings first.
2. Severity for each finding.
3. Missing tests or verification gaps.
4. Suggested follow-up questions."#,
                    "chat",
                    "single",
                    1,
                    Some("step-review-scope"),
                    Some("main"),
                    Some("Recommended path"),
                    vec!["step-review-summary"],
                    vec![
                        var("var-review-main-artifact", "artifact_name", "Artifact name", VariableKind::Text, true, "", "Name of the change or artifact.", "workflow snapshot command", 0),
                        var("var-review-main-repo", "repo_path", "Repo path", VariableKind::Path, true, "", "Repo containing the change.", "/Users/me/project", 1),
                        var("var-review-main-path", "artifact_path", "Artifact path", VariableKind::Path, true, "", "Path or PR range to review.", "src/main.ts", 2),
                    ],
                ),
                step(
                    "step-review-security",
                    "security-branch",
                    "Optional Security Branch",
                    "Inspect auth, trust boundaries, and exposed commands if needed.",
                    r#"Perform a focused security review for **{{artifact_name}}**.

Focus on:
- trust boundary: {{trust_boundary}}
- user-controlled inputs: {{user_inputs}}
- artifact: {{artifact_path}}

Return any security-sensitive findings separately from general review notes."#,
                    "chat",
                    "single",
                    2,
                    Some("step-review-scope"),
                    Some("security"),
                    Some("Optional security review"),
                    vec!["step-review-summary"],
                    vec![
                        var("var-review-security-artifact", "artifact_name", "Artifact name", VariableKind::Text, true, "", "Name of the change or artifact.", "workflow snapshot command", 0),
                        var("var-review-security-path", "artifact_path", "Artifact path", VariableKind::Path, true, "", "Path or PR range to review.", "src-tauri/src/lib.rs", 1),
                        var("var-review-security-boundary", "trust_boundary", "Trust boundary", VariableKind::Textarea, false, "clipboard + local file paths + Tauri commands", "Main trust boundary to inspect.", "clipboard render input to Rust command bridge", 2),
                        var("var-review-security-inputs", "user_inputs", "User inputs", VariableKind::Textarea, false, "form fields, profile defaults", "User-controlled inputs relevant to the review.", "render variables and variant text areas", 3),
                    ],
                ),
                step(
                    "step-review-summary",
                    "summary",
                    "Review Summary",
                    "Collapse the review branches into a decision-ready summary.",
                    r#"Summarize the review for **{{artifact_name}}**.

Include:
- go / no-go
- top findings
- required follow-ups
- verification still needed
- confidence level: {{confidence_level}}"#,
                    "chat",
                    "single",
                    3,
                    Some("step-review-main"),
                    None,
                    None,
                    vec![],
                    vec![
                        var("var-review-summary-artifact", "artifact_name", "Artifact name", VariableKind::Text, true, "", "Name of the change or artifact.", "workflow snapshot command", 0),
                        enum_var("var-review-summary-confidence", "confidence_level", "Confidence level", true, "medium", vec![option("low", "low"), option("medium", "medium"), option("high", "high")], "How confident you are in the review coverage.", "medium", 1),
                    ],
                ),
            ],
        ),
        bundle(
            "bundle-official-release-closure",
            "Release Closure",
            "Generic release pack for deploy prep, validation, communication, and rollback awareness.",
            "release",
            "general",
            vec!["release", "closure", "verification"],
            BundleKind::Official,
            3,
            vec![
                step(
                    "step-release-prep",
                    "prep",
                    "Release Prep",
                    "Align scope, artifact, verification plan, and rollback before shipping.",
                    r#"Prepare release **{{version}}**.

Context
- repo: {{repo_path}}
- branch: {{branch_name}}
- artifact path: {{artifact_path}}
- verification commands: {{verification_commands}}

Return a deployment checklist with rollback points and owners."#,
                    "chat",
                    "single",
                    0,
                    None,
                    None,
                    None,
                    vec!["step-release-ship", "step-release-rollback"],
                    vec![
                        var("var-release-prep-version", "version", "Version", VariableKind::Text, true, "", "Release or milestone identifier.", "v0.2.0", 0),
                        var("var-release-prep-repo", "repo_path", "Repo path", VariableKind::Path, true, "", "Repo being shipped.", "/Users/me/project", 1),
                        var("var-release-prep-branch", "branch_name", "Branch name", VariableKind::Text, true, "main", "Release branch.", "main", 2),
                        var("var-release-prep-artifact", "artifact_path", "Artifact path", VariableKind::Path, true, "", "Release artifact path.", "src-tauri/target/release/bundle/dmg/app.dmg", 3),
                        var("var-release-prep-commands", "verification_commands", "Verification commands", VariableKind::Textarea, true, "pnpm build\npnpm tauri build", "Pre-release verification commands.", "pnpm build\npnpm tauri build", 4),
                    ],
                ),
                step(
                    "step-release-ship",
                    "ship",
                    "Ship and Validate",
                    "Run the release, then immediately validate the artifact and critical flows.",
                    r#"Ship release **{{version}}** from {{repo_path}}.

Validate:
- artifact: {{artifact_path}}
- smoke checklist: {{smoke_checklist}}
- monitoring window: {{monitoring_window}}

Return pass/fail for each validation item and the exact artifact path used."#,
                    "chat",
                    "single",
                    1,
                    Some("step-release-prep"),
                    Some("main"),
                    Some("Recommended path"),
                    vec!["step-release-close"],
                    vec![
                        var("var-release-ship-version", "version", "Version", VariableKind::Text, true, "", "Release or milestone identifier.", "v0.2.0", 0),
                        var("var-release-ship-repo", "repo_path", "Repo path", VariableKind::Path, true, "", "Repo being shipped.", "/Users/me/project", 1),
                        var("var-release-ship-artifact", "artifact_path", "Artifact path", VariableKind::Path, true, "", "Built artifact path.", "src-tauri/target/release/bundle/dmg/app.dmg", 2),
                        var("var-release-ship-smoke", "smoke_checklist", "Smoke checklist", VariableKind::Textarea, false, "launch app, open bundles, fill preview, copy", "Post-release smoke checks.", "launch app and copy a rendered step", 3),
                        var("var-release-ship-window", "monitoring_window", "Monitoring window", VariableKind::Text, false, "30 minutes", "Time window for post-release monitoring.", "30 minutes", 4),
                    ],
                ),
                step(
                    "step-release-rollback",
                    "rollback-branch",
                    "Rollback Readiness",
                    "Keep a rollback branch visible while the main release path is active.",
                    r#"Prepare rollback guidance for release **{{version}}**.

Capture:
- previous artifact: {{previous_artifact}}
- rollback trigger: {{rollback_trigger}}
- owner: {{rollback_owner}}

Return the exact rollback sequence and stop conditions."#,
                    "chat",
                    "single",
                    2,
                    Some("step-release-prep"),
                    Some("rollback"),
                    Some("Rollback branch"),
                    vec!["step-release-close"],
                    vec![
                        var("var-release-rollback-version", "version", "Version", VariableKind::Text, true, "", "Release or milestone identifier.", "v0.2.0", 0),
                        var("var-release-rollback-previous", "previous_artifact", "Previous artifact", VariableKind::Path, true, "", "Last known good artifact.", "releases/v0.1.0/app.dmg", 1),
                        var("var-release-rollback-trigger", "rollback_trigger", "Rollback trigger", VariableKind::Textarea, false, "smoke check fails or artifact cannot launch", "Conditions that should trigger rollback.", "copy preview mismatch or app crash on launch", 2),
                        var("var-release-rollback-owner", "rollback_owner", "Rollback owner", VariableKind::Text, false, "release owner", "Person responsible for rollback.", "worker-1", 3),
                    ],
                ),
                step(
                    "step-release-close",
                    "closure",
                    "Release Summary",
                    "Close the release with evidence, artifact path, and next steps.",
                    r#"Close release **{{version}}**.

Include:
- final artifact path
- verification evidence
- smoke outcome
- rollback status
- follow-up items

Keep it compact and release-ready."#,
                    "chat",
                    "single",
                    3,
                    Some("step-release-ship"),
                    None,
                    None,
                    vec![],
                    vec![
                        var("var-release-close-version", "version", "Version", VariableKind::Text, true, "", "Release or milestone identifier.", "v0.2.0", 0),
                    ],
                ),
            ],
        ),
        bundle(
            "bundle-official-research-planning",
            "Research / Planning",
            "Generic research pack for framing a problem, exploring options, and producing an actionable plan.",
            "research",
            "general",
            vec!["research", "planning", "prd"],
            BundleKind::Official,
            4,
            vec![
                step(
                    "step-research-intake",
                    "intake",
                    "Question Intake",
                    "Capture the problem, constraints, and unknowns before researching.",
                    r#"Frame research for **{{problem_statement}}**.

Context
- repo or context path: {{repo_path}}
- target audience: {{target_audience}}
- deadline: {{deadline}}

Return the essential questions that must be answered first."#,
                    "chat",
                    "single",
                    0,
                    None,
                    None,
                    None,
                    vec!["step-research-options"],
                    vec![
                        var("var-research-intake-problem", "problem_statement", "Problem statement", VariableKind::Textarea, true, "", "Problem or opportunity you are exploring.", "How should we structure workflow bundles for reusable delivery?", 0),
                        var("var-research-intake-repo", "repo_path", "Context path", VariableKind::Path, false, "", "Repo or docs path for context.", "/Users/me/project", 1),
                        var("var-research-intake-audience", "target_audience", "Target audience", VariableKind::Text, false, "developers", "Primary audience for the outcome.", "AI-heavy product engineers", 2),
                        var("var-research-intake-deadline", "deadline", "Deadline", VariableKind::Text, false, "this week", "Optional timing constraint.", "Friday", 3),
                    ],
                ),
                step(
                    "step-research-options",
                    "options",
                    "Explore Options",
                    "Generate grounded options with pros, cons, and unknowns.",
                    r#"Research options for **{{problem_statement}}**.

Use this structure:
1. Option A
2. Option B
3. Option C

For each option, include:
- benefits
- costs
- open questions
- recommended next step"#,
                    "chat",
                    "single",
                    1,
                    Some("step-research-intake"),
                    None,
                    None,
                    vec!["step-research-plan"],
                    vec![
                        var("var-research-options-problem", "problem_statement", "Problem statement", VariableKind::Textarea, true, "", "Problem or opportunity you are exploring.", "How should we structure workflow bundles for reusable delivery?", 0),
                    ],
                ),
                step(
                    "step-research-plan",
                    "plan",
                    "Actionable Plan",
                    "Convert the chosen option into a concrete plan and artifact list.",
                    r#"Turn the preferred option for **{{problem_statement}}** into an execution plan.

Include:
- recommended approach
- milestone breakdown
- artifact list
- validation plan
- owner assumptions: {{owner_assumptions}}"#,
                    "chat",
                    "single",
                    2,
                    Some("step-research-options"),
                    None,
                    None,
                    vec![],
                    vec![
                        var("var-research-plan-problem", "problem_statement", "Problem statement", VariableKind::Textarea, true, "", "Problem or opportunity you are exploring.", "How should we structure workflow bundles for reusable delivery?", 0),
                        var("var-research-plan-owner", "owner_assumptions", "Owner assumptions", VariableKind::Textarea, false, "single engineer, local-first, no new deps", "Execution assumptions that shape the plan.", "single engineer, local-first, Tauri + TS only", 1),
                    ],
                ),
            ],
        ),
        bundle(
            "bundle-example-beacon-closure",
            "Beacon Example Pack",
            "Personal example pack showing how Beacon materials can hand off into implementation work.",
            "personal_example",
            "beacon",
            vec!["example-pack", "beacon", "planning", "handoff"],
            BundleKind::PersonalExample,
            100,
            vec![
                step(
                    "step-example-beacon-start",
                    "bootstrap",
                    "Bootstrap Context",
                    "Example Beacon-style bootstrap prompt.",
                    r#"Bootstrap Beacon materials for **{{feature_name}}**.

Commands / prompts to reference:
- docs root: {{docs_root}}
- workspace: {{repo_path}}
- version: {{version}}

Goal: prepare research, PRD, user story, and test cases before implementation."#,
                    "slash",
                    "single",
                    0,
                    None,
                    None,
                    None,
                    vec!["step-example-beacon-handoff"],
                    vec![
                        var("var-example-beacon-feature", "feature_name", "Feature name", VariableKind::Text, true, "", "Feature or project being framed.", "workflow bundles", 0),
                        var("var-example-beacon-docs", "docs_root", "Docs root", VariableKind::Path, false, "docs/beacon/v0.2.1", "Beacon docs root.", "docs/beacon/v0.2.1", 1),
                        var("var-example-beacon-repo", "repo_path", "Repo path", VariableKind::Path, true, "", "Workspace path.", "/Users/me/project", 2),
                        var("var-example-beacon-version", "version", "Version", VariableKind::Text, false, "v0.2.0", "Version or milestone identifier.", "v0.2.0", 3),
                    ],
                ),
                step(
                    "step-example-beacon-handoff",
                    "handoff",
                    "Beacon -> Executor Handoff",
                    "Example handoff prompt after Beacon materials are ready.",
                    r#"Hand off **{{feature_name}}** to implementation.

Source of truth: {{docs_root}}
Execution target: {{repo_path}}
Preferred branch: {{branch_name}}

Ask the executor to implement strictly from Beacon materials, then verify with build and packaging evidence."#,
                    "chat",
                    "single",
                    1,
                    Some("step-example-beacon-start"),
                    None,
                    None,
                    vec![],
                    vec![
                        var("var-example-beacon-handoff-feature", "feature_name", "Feature name", VariableKind::Text, true, "", "Feature or project being handed off.", "workflow bundles", 0),
                        var("var-example-beacon-handoff-docs", "docs_root", "Docs root", VariableKind::Path, false, "docs/beacon/v0.2.1", "Beacon docs root.", "docs/beacon/v0.2.1", 1),
                        var("var-example-beacon-handoff-repo", "repo_path", "Repo path", VariableKind::Path, true, "", "Workspace path.", "/Users/me/project", 2),
                        var("var-example-beacon-handoff-branch", "branch_name", "Branch name", VariableKind::Text, false, "main", "Preferred implementation branch.", "feature/workflow-bundles", 3),
                    ],
                ),
            ],
        ),
        bundle(
            "bundle-example-omx-delivery",
            "OMX Example Pack",
            "Personal example pack for an OMX-heavy delivery loop.",
            "personal_example",
            "omx",
            vec!["example-pack", "omx", "execution", "verification"],
            BundleKind::PersonalExample,
            101,
            vec![
                step(
                    "step-example-omx-delivery",
                    "delivery-loop",
                    "OMX Delivery Loop",
                    "Example OMX handoff prompt for execution and verification.",
                    r#"Use the OMX delivery loop for **{{feature_name}}**.

Workspace: {{repo_path}}
Branch: {{branch_name}}
Verification: {{verification_commands}}

Sequence:
1. explore
2. plan
3. implement
4. verify
5. handoff summary"#,
                    "skill",
                    "single",
                    0,
                    None,
                    None,
                    None,
                    vec![],
                    vec![
                        var("var-example-omx-feature", "feature_name", "Feature name", VariableKind::Text, true, "", "Feature or project being delivered.", "workflow bundles", 0),
                        var("var-example-omx-repo", "repo_path", "Repo path", VariableKind::Path, true, "", "Workspace path.", "/Users/me/project", 1),
                        var("var-example-omx-branch", "branch_name", "Branch name", VariableKind::Text, false, "main", "Preferred branch.", "feature/workflow-bundles", 2),
                        var("var-example-omx-verify", "verification_commands", "Verification commands", VariableKind::Textarea, false, "pnpm build\npnpm tauri build", "Commands to run before completion.", "pnpm build\npnpm tauri build", 3),
                    ],
                ),
            ],
        ),
        bundle(
            "bundle-example-omc-review",
            "OMC Example Pack",
            "Personal example pack for an OMC-style review and execution loop.",
            "personal_example",
            "omc",
            vec!["example-pack", "omc", "review"],
            BundleKind::PersonalExample,
            102,
            vec![
                step(
                    "step-example-omc-review",
                    "review-loop",
                    "OMC Review Loop",
                    "Example OMC prompt for review-led execution.",
                    r#"Run an OMC-style review loop for **{{artifact_name}}**.

Workspace: {{repo_path}}
Artifact: {{artifact_path}}
Goal: {{review_goal}}

Ask for findings first, then request minimal fixes and a closing verification note."#,
                    "skill",
                    "single",
                    0,
                    None,
                    None,
                    None,
                    vec![],
                    vec![
                        var("var-example-omc-artifact", "artifact_name", "Artifact name", VariableKind::Text, true, "", "Artifact or PR under review.", "workflow module", 0),
                        var("var-example-omc-repo", "repo_path", "Repo path", VariableKind::Path, true, "", "Workspace path.", "/Users/me/project", 1),
                        var("var-example-omc-path", "artifact_path", "Artifact path", VariableKind::Path, true, "", "Path to the artifact or diff.", "src-tauri/src/workflow.rs", 2),
                        var("var-example-omc-goal", "review_goal", "Review goal", VariableKind::Textarea, false, "correctness and maintainability", "Primary review goal.", "check rendering and variant updates", 3),
                    ],
                ),
            ],
        ),
        bundle(
            "bundle-example-rolo-dev",
            "rolo-dev Example Pack",
            "Personal example pack for a rolo-dev service validation loop.",
            "personal_example",
            "rolo-dev",
            vec!["example-pack", "rolo-dev", "service-validation"],
            BundleKind::PersonalExample,
            103,
            vec![
                step(
                    "step-example-rolo-dev",
                    "service-validation",
                    "rolo-dev Validation",
                    "Example rolo-dev prompt for local env, gateway, and evidence checks.",
                    r#"Validate service **{{service_name}}** with a rolo-dev style loop.

Repo: {{repo_path}}
Gateway path: {{gateway_path}}
Smoke checks: {{smoke_checklist}}

Return the exact local validation chain, evidence to collect, and rollback notes."#,
                    "command",
                    "single",
                    0,
                    None,
                    None,
                    None,
                    vec![],
                    vec![
                        var("var-example-rolo-service", "service_name", "Service name", VariableKind::Text, true, "", "Service under validation.", "workflow-api", 0),
                        var("var-example-rolo-repo", "repo_path", "Repo path", VariableKind::Path, true, "", "Workspace path.", "/Users/me/project", 1),
                        var("var-example-rolo-gateway", "gateway_path", "Gateway path", VariableKind::Path, false, "/api/workflows", "Gateway or route path.", "/api/workflows", 2),
                        var("var-example-rolo-smoke", "smoke_checklist", "Smoke checklist", VariableKind::Textarea, false, "local start, request path, evidence capture", "Service smoke checks.", "start service, hit gateway, verify artifact", 3),
                    ],
                ),
            ],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use rusqlite::{params, Connection};

    use super::{
        copy_rendered_step_prompt, create_workflow_from_prompts, initialize, load_snapshot,
        render_step_prompt, save_bundle_variant, seed_defaults,
    };
    use crate::models::{AppSettings, CreateWorkflowFromPromptsInput, SaveBundleVariantInput};

    fn seeded_connection() -> Connection {
        let connection = Connection::open_in_memory().expect("in-memory sqlite");
        initialize(&connection).expect("initialize workflow tables");
        connection
            .execute_batch(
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
                  source TEXT NOT NULL DEFAULT 'built_in',
                  source_prompt_id TEXT,
                  is_hidden INTEGER NOT NULL DEFAULT 0,
                  usage_count INTEGER NOT NULL DEFAULT 0,
                  duplicate_hits INTEGER NOT NULL DEFAULT 0,
                  created_at TEXT NOT NULL,
                  updated_at TEXT NOT NULL,
                  last_copied_at TEXT
                );
                ",
            )
            .expect("initialize prompt tables");
        connection
            .execute(
                "INSERT INTO categories (id, slug, name, sort_order, source, is_deletable, created_at, updated_at) VALUES (?1, ?2, ?3, 0, 'system', 0, ?4, ?4)",
                params!["cat-system-summary", "summary", "总结提炼", "2026-03-16T00:00:00Z"],
            )
            .expect("seed summary category");
        connection
            .execute(
                "INSERT INTO categories (id, slug, name, sort_order, source, is_deletable, created_at, updated_at) VALUES (?1, ?2, ?3, 1, 'system', 0, ?4, ?4)",
                params!["cat-system-code", "code", "代码", "2026-03-16T00:00:00Z"],
            )
            .expect("seed code category");
        connection
            .execute(
                "INSERT INTO prompts (id, title, body, body_normalized, content_hash, category_id, tags_json, favorite, source, is_hidden, usage_count, duplicate_hits, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, '[]', 0, 'built_in', 0, 0, 0, ?7, ?7)",
                params![
                    "builtin-summary-dense",
                    "长文本总结",
                    "请阅读 {{artifact_name}}，输出摘要。",
                    "请阅读 {{artifact_name}}，输出摘要。",
                    "hash-summary",
                    "cat-system-summary",
                    "2026-03-16T00:00:00Z"
                ],
            )
            .expect("seed summary prompt");
        connection
            .execute(
                "INSERT INTO prompts (id, title, body, body_normalized, content_hash, category_id, tags_json, favorite, source, is_hidden, usage_count, duplicate_hits, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, '[]', 0, 'built_in', 0, 0, 0, ?7, ?7)",
                params![
                    "builtin-code-review",
                    "代码审查清单",
                    "请审查下面的代码。",
                    "请审查下面的代码。",
                    "hash-code-review",
                    "cat-system-code",
                    "2026-03-16T00:00:00Z"
                ],
            )
            .expect("seed code review prompt");
        seed_defaults(&connection).expect("seed defaults");
        connection
    }

    #[test]
    fn workflow_snapshot_should_include_generic_and_example_packs() {
        let connection = seeded_connection();
        let snapshot = load_snapshot(&connection, AppSettings::default()).expect("snapshot");
        assert!(snapshot
            .bundles
            .iter()
            .any(|bundle| bundle.title == "Feature Delivery"));
        assert!(snapshot
            .bundles
            .iter()
            .any(|bundle| bundle.title == "Beacon Example Pack"));
        assert!(snapshot
            .steps
            .iter()
            .any(|step| step.branch_label.is_some()));
    }

    #[test]
    fn render_should_merge_defaults_and_block_on_missing_required() {
        let connection = seeded_connection();
        let blocked = render_step_prompt(
            &connection,
            "step-feature-preflight",
            serde_json::json!({"repo_path": "/tmp/demo"}),
            Some("profile-default-starter"),
        )
        .expect("preview");
        assert!(!blocked.can_copy);
        assert!(blocked
            .missing_required
            .iter()
            .any(|item| item == "Feature name"));

        let ready = render_step_prompt(
            &connection,
            "step-feature-preflight",
            serde_json::json!({
                "feature_name": "Workflow bundles",
                "repo_path": "/tmp/demo",
                "prd_path": "docs/prd.md",
                "branch_name": "feature/workflow"
            }),
            Some("profile-default-starter"),
        )
        .expect("preview ready");
        assert!(ready.can_copy);
        assert!(ready.rendered_body.contains("Workflow bundles"));
        assert!(ready.rendered_body.contains("docs/prd.md"));
    }

    #[test]
    fn copy_should_write_render_history() {
        let connection = seeded_connection();
        let outcome = copy_rendered_step_prompt(
            &connection,
            "step-feature-close",
            serde_json::json!({
                "feature_name": "Workflow bundles",
                "repo_path": "/tmp/demo",
                "branch_name": "feature/workflow",
                "version": "v0.2.1"
            }),
            Some("profile-default-starter"),
        )
        .expect("copy outcome");
        assert_eq!(
            outcome.history_item.step_id.as_deref(),
            Some("step-feature-close")
        );
        assert!(outcome.clipboard_text.contains("Workflow bundles"));
    }

    #[test]
    fn save_bundle_variant_should_duplicate_built_in_bundle() {
        let connection = seeded_connection();
        let variant = save_bundle_variant(
            &connection,
            SaveBundleVariantInput {
                bundle_id: "bundle-official-feature-delivery".into(),
                title: Some("Feature Delivery Custom".into()),
            },
        )
        .expect("variant");
        assert_eq!(variant.title, "Feature Delivery Custom");
        assert_eq!(variant.source.as_db_value(), "user");
    }

    #[test]
    fn create_workflow_from_prompts_should_reference_selected_prompts_in_order() {
        let connection = seeded_connection();
        let detail = create_workflow_from_prompts(
            &connection,
            CreateWorkflowFromPromptsInput {
                prompt_ids: vec!["builtin-summary-dense".into(), "builtin-code-review".into()],
                title: Some("代码回顾闭环".into()),
                description: None,
                toolchain: None,
                tags: vec!["editor".into()],
                favorite: true,
                save_state: Some("draft".into()),
            },
        )
        .expect("workflow detail");

        assert_eq!(detail.bundle.title, "代码回顾闭环");
        assert_eq!(detail.bundle.save_state, "draft");
        assert!(detail.bundle.favorite);
        assert!(detail.bundle.tags.iter().any(|tag| tag == "draft"));
        assert_eq!(detail.steps.len(), 2);
        assert_eq!(detail.steps[0].title, "长文本总结");
        assert_eq!(detail.steps[1].title, "代码审查清单");
        assert_eq!(detail.steps[0].next_steps, vec![detail.steps[1].id.clone()]);
        assert_eq!(
            detail.steps[0].source_prompt_id.as_deref(),
            Some("builtin-summary-dense")
        );
        assert_eq!(detail.steps[0].prompt_source_mode, "reference");
    }

    #[test]
    fn initialize_should_migrate_legacy_workflow_schema_before_creating_indexes() {
        let connection = Connection::open_in_memory().expect("in-memory sqlite");
        connection
            .execute_batch(
                "
                CREATE TABLE template_bundles (
                  id TEXT PRIMARY KEY,
                  title TEXT NOT NULL,
                  description TEXT NOT NULL DEFAULT '',
                  category_id TEXT NOT NULL DEFAULT 'custom',
                  toolchain TEXT NOT NULL,
                  tags_json TEXT NOT NULL DEFAULT '[]',
                  source TEXT NOT NULL CHECK (source IN ('built_in', 'user')),
                  bundle_kind TEXT NOT NULL CHECK (bundle_kind IN ('official', 'personal_example', 'user')),
                  source_bundle_id TEXT,
                  favorite INTEGER NOT NULL DEFAULT 0,
                  is_hidden INTEGER NOT NULL DEFAULT 0,
                  sort_order INTEGER NOT NULL DEFAULT 0,
                  created_at TEXT NOT NULL,
                  updated_at TEXT NOT NULL
                );
                CREATE TABLE template_steps (
                  id TEXT PRIMARY KEY,
                  bundle_id TEXT NOT NULL,
                  step_key TEXT NOT NULL,
                  title TEXT NOT NULL,
                  description TEXT NOT NULL DEFAULT '',
                  prompt_body TEXT NOT NULL,
                  prompt_render_mode TEXT NOT NULL DEFAULT 'markdown',
                  trigger_type TEXT NOT NULL DEFAULT 'chat',
                  copy_mode TEXT NOT NULL DEFAULT 'single',
                  recommended_order INTEGER NOT NULL DEFAULT 0,
                  parent_step_id TEXT,
                  branch_key TEXT,
                  branch_label TEXT,
                  next_steps_json TEXT NOT NULL DEFAULT '[]',
                  created_at TEXT NOT NULL,
                  updated_at TEXT NOT NULL
                );
                CREATE TABLE template_variables (
                  id TEXT PRIMARY KEY,
                  step_id TEXT NOT NULL,
                  variable_key TEXT NOT NULL,
                  label TEXT NOT NULL,
                  kind TEXT NOT NULL CHECK (kind IN ('text', 'textarea', 'path', 'enum', 'boolean')),
                  required INTEGER NOT NULL DEFAULT 0,
                  default_value TEXT NOT NULL DEFAULT '',
                  options_json TEXT NOT NULL DEFAULT '[]',
                  help_text TEXT NOT NULL DEFAULT '',
                  example TEXT NOT NULL DEFAULT '',
                  validation_rule TEXT NOT NULL DEFAULT '',
                  sort_order INTEGER NOT NULL DEFAULT 0,
                  created_at TEXT NOT NULL,
                  updated_at TEXT NOT NULL
                );
                CREATE TABLE template_profiles (
                  id TEXT PRIMARY KEY,
                  title TEXT NOT NULL,
                  scope TEXT NOT NULL CHECK (scope IN ('global', 'project')),
                  repo_path TEXT NOT NULL DEFAULT '',
                  defaults_json TEXT NOT NULL DEFAULT '{}',
                  created_at TEXT NOT NULL,
                  updated_at TEXT NOT NULL
                );
                CREATE TABLE rendered_history (
                  id TEXT PRIMARY KEY,
                  bundle_id TEXT,
                  step_id TEXT,
                  profile_id TEXT,
                  variables_json TEXT NOT NULL DEFAULT '{}',
                  rendered_body TEXT NOT NULL,
                  copied_at TEXT NOT NULL
                );
                "
            )
            .expect("seed legacy workflow schema");

        initialize(&connection).expect("migrate legacy workflow schema");

        let mut stmt = connection
            .prepare("PRAGMA table_info(template_steps)")
            .expect("pragma steps");
        let cols = stmt
            .query_map([], |row| row.get::<_, String>(1))
            .expect("query columns")
            .collect::<rusqlite::Result<Vec<_>>>()
            .expect("collect columns");
        assert!(cols.iter().any(|col| col == "source_prompt_id"));
        assert!(cols.iter().any(|col| col == "prompt_source_mode"));

        let mut idx_stmt = connection
            .prepare("PRAGMA index_list(template_steps)")
            .expect("pragma indexes");
        let indexes = idx_stmt
            .query_map([], |row| row.get::<_, String>(1))
            .expect("query indexes")
            .collect::<rusqlite::Result<Vec<_>>>()
            .expect("collect indexes");
        assert!(indexes
            .iter()
            .any(|idx| idx == "idx_template_steps_source_prompt"));
    }

    #[test]
    fn create_workflow_from_prompts_should_render_latest_prompt_reference() {
        let connection = seeded_connection();
        let detail = create_workflow_from_prompts(
            &connection,
            CreateWorkflowFromPromptsInput {
                prompt_ids: vec!["builtin-summary-dense".into()],
                title: Some("总结引用工作流".into()),
                description: None,
                toolchain: None,
                tags: vec![],
                favorite: false,
                save_state: Some("saved".into()),
            },
        )
        .expect("workflow detail");
        let step = detail.steps.first().expect("step");

        connection
            .execute(
                "UPDATE prompts SET body = ?1, updated_at = ?2 WHERE id = ?3",
                params![
                    "请阅读 {{artifact_name}} 并输出 3 条结论。",
                    "2026-03-16T00:00:00Z",
                    "builtin-summary-dense"
                ],
            )
            .expect("update prompt body");

        let preview = render_step_prompt(
            &connection,
            &step.id,
            serde_json::json!({"artifact_name": "设计文档"}),
            None,
        )
        .expect("preview");
        assert!(preview.rendered_body.contains("{{artifact_name}}"));
        assert!(preview.rendered_body.contains("3 条结论"));
    }
}
