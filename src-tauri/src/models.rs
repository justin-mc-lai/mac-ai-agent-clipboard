use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PromptSource {
    BuiltIn,
    UserSaved,
}

impl PromptSource {
    pub fn as_db_value(&self) -> &'static str {
        match self {
            Self::BuiltIn => "built_in",
            Self::UserSaved => "user_saved",
        }
    }

    pub fn from_db_value(value: &str) -> Self {
        match value {
            "built_in" => Self::BuiltIn,
            _ => Self::UserSaved,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PickerView {
    Recent,
    Favorites,
    Common,
    All,
}

impl Default for PickerView {
    fn default() -> Self {
        Self::Recent
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TemplateSource {
    BuiltIn,
    User,
}

impl TemplateSource {
    pub fn as_db_value(&self) -> &'static str {
        match self {
            Self::BuiltIn => "built_in",
            Self::User => "user",
        }
    }

    pub fn from_db_value(value: &str) -> Self {
        match value {
            "user" => Self::User,
            _ => Self::BuiltIn,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BundleKind {
    Official,
    PersonalExample,
    User,
}

impl BundleKind {
    pub fn as_db_value(&self) -> &'static str {
        match self {
            Self::Official => "official",
            Self::PersonalExample => "personal_example",
            Self::User => "user",
        }
    }

    pub fn from_db_value(value: &str) -> Self {
        match value {
            "personal_example" => Self::PersonalExample,
            "user" => Self::User,
            _ => Self::Official,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum VariableKind {
    Text,
    Textarea,
    Path,
    Enum,
    Boolean,
}

impl VariableKind {
    pub fn as_db_value(&self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Textarea => "textarea",
            Self::Path => "path",
            Self::Enum => "enum",
            Self::Boolean => "boolean",
        }
    }

    pub fn from_db_value(value: &str) -> Self {
        match value {
            "textarea" => Self::Textarea,
            "path" => Self::Path,
            "enum" => Self::Enum,
            "boolean" => Self::Boolean,
            _ => Self::Text,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub sort_order: i64,
    pub source: String,
    pub is_deletable: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Prompt {
    pub id: String,
    pub title: String,
    pub body: String,
    pub body_normalized: String,
    pub content_hash: String,
    pub category_id: String,
    pub category_name: String,
    pub tags: Vec<String>,
    pub favorite: bool,
    pub source: PromptSource,
    pub source_prompt_id: Option<String>,
    pub is_hidden: bool,
    pub usage_count: i64,
    pub duplicate_hits: i64,
    pub created_at: String,
    pub updated_at: String,
    pub last_copied_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub picker_hotkey: String,
    pub save_hotkey: String,
    pub default_category_id: String,
    pub built_in_seed_version: String,
    pub workflow_seed_version: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            picker_hotkey: "Alt+Space".into(),
            save_hotkey: "Ctrl+Alt+S".into(),
            default_category_id: "cat-system-general".into(),
            built_in_seed_version: "v0.2.1".into(),
            workflow_seed_version: "v0.2.1".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PromptFilters {
    #[serde(default)]
    pub query: Option<String>,
    #[serde(default)]
    pub category_id: Option<String>,
    #[serde(default)]
    pub view: PickerView,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SavePromptDraft {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub category_id: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub favorite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePromptInput {
    pub id: String,
    pub title: String,
    pub body: String,
    pub category_id: String,
    pub tags: Vec<String>,
    pub favorite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ClipboardDraftPayload {
    pub title: String,
    pub body: String,
    pub category_id: String,
    pub tags: Vec<String>,
    pub favorite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SettingsUpdate {
    pub picker_hotkey: String,
    pub save_hotkey: String,
    pub default_category_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SavePromptOutcome {
    pub status: String,
    pub prompt: Prompt,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CopyPromptOutcome {
    pub prompt: Prompt,
    pub clipboard_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ClipboardHistoryItem {
    pub id: String,
    pub title: String,
    pub body: String,
    pub body_normalized: String,
    pub content_hash: String,
    pub seen_count: i64,
    pub created_at: String,
    pub updated_at: String,
    pub last_seen_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppCapabilities {
    pub auto_paste_supported: bool,
    pub cloud_sync_enabled: bool,
    pub llm_execution_enabled: bool,
    pub mcp_exposure_enabled: bool,
}

impl Default for AppCapabilities {
    fn default() -> Self {
        Self {
            auto_paste_supported: false,
            cloud_sync_enabled: false,
            llm_execution_enabled: false,
            mcp_exposure_enabled: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySnapshot {
    pub recent_history: Vec<ClipboardHistoryItem>,
    pub prompts: Vec<Prompt>,
    pub categories: Vec<Category>,
    pub settings: AppSettings,
    pub capabilities: AppCapabilities,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TemplateVariableOption {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TemplateBundle {
    pub id: String,
    pub title: String,
    pub description: String,
    pub category_id: String,
    pub toolchain: String,
    pub tags: Vec<String>,
    pub source: TemplateSource,
    pub bundle_kind: BundleKind,
    pub source_bundle_id: Option<String>,
    pub favorite: bool,
    pub is_hidden: bool,
    pub save_state: String,
    pub sort_order: i64,
    pub step_count: i64,
    pub variable_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TemplateStep {
    pub id: String,
    pub bundle_id: String,
    pub step_key: String,
    pub title: String,
    pub description: String,
    pub prompt_body: String,
    pub prompt_render_mode: String,
    pub trigger_type: String,
    pub copy_mode: String,
    pub recommended_order: i64,
    pub parent_step_id: Option<String>,
    pub branch_key: Option<String>,
    pub branch_label: Option<String>,
    pub next_steps: Vec<String>,
    pub source_prompt_id: Option<String>,
    pub prompt_source_mode: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TemplateVariable {
    pub id: String,
    pub step_id: String,
    pub variable_key: String,
    pub label: String,
    pub kind: VariableKind,
    pub required: bool,
    pub default_value: String,
    pub options: Vec<TemplateVariableOption>,
    pub help_text: String,
    pub example: String,
    pub validation_rule: String,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TemplateProfile {
    pub id: String,
    pub title: String,
    pub scope: String,
    pub repo_path: String,
    pub defaults: BTreeMap<String, String>,
    pub created_at: String,
    pub updated_at: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RenderRequest {
    pub step_id: String,
    #[serde(default)]
    pub variables_json: Value,
    #[serde(default)]
    pub profile_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RenderPreview {
    pub rendered_body: String,
    pub missing_required: Vec<String>,
    pub warnings: Vec<String>,
    pub resolved_variables: BTreeMap<String, String>,
    pub can_copy: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RenderHistoryItem {
    pub id: String,
    pub bundle_id: Option<String>,
    pub bundle_title: Option<String>,
    pub step_id: Option<String>,
    pub step_title: Option<String>,
    pub profile_id: Option<String>,
    pub profile_title: Option<String>,
    pub variables: BTreeMap<String, String>,
    pub rendered_body: String,
    pub copied_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TemplateBundleDetail {
    pub bundle: TemplateBundle,
    pub steps: Vec<TemplateStep>,
    pub variables: Vec<TemplateVariable>,
}

#[allow(dead_code)]
pub type RenderResult = RenderPreview;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowWorkspaceSnapshot {
    pub bundles: Vec<TemplateBundle>,
    pub steps: Vec<TemplateStep>,
    pub variables: Vec<TemplateVariable>,
    pub profiles: Vec<TemplateProfile>,
    pub recent_renders: Vec<RenderHistoryItem>,
    pub settings: AppSettings,
    pub capabilities: AppCapabilities,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CopyRenderedStepOutcome {
    pub preview: RenderPreview,
    pub history_item: RenderHistoryItem,
    pub clipboard_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SaveBundleVariantInput {
    pub bundle_id: String,
    #[serde(default)]
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CreateWorkflowFromPromptsInput {
    pub prompt_ids: Vec<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub toolchain: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub save_state: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EditableStepInput {
    pub id: String,
    pub title: String,
    pub description: String,
    pub prompt_body: String,
    pub trigger_type: String,
    pub copy_mode: String,
    #[serde(default)]
    pub recommended_order: Option<i64>,
    #[serde(default)]
    pub parent_step_id: Option<String>,
    #[serde(default)]
    pub branch_key: Option<String>,
    #[serde(default)]
    pub branch_label: Option<String>,
    #[serde(default)]
    pub next_steps: Vec<String>,
    #[serde(default)]
    pub source_prompt_id: Option<String>,
    #[serde(default)]
    pub prompt_source_mode: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserBundleInput {
    pub bundle_id: String,
    pub title: String,
    pub description: String,
    pub toolchain: String,
    pub category_id: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub steps: Vec<EditableStepInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SaveProfileInput {
    pub title: String,
    pub scope: String,
    #[serde(default)]
    pub repo_path: String,
    #[serde(default)]
    pub defaults: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProfileInput {
    pub id: String,
    pub title: String,
    pub scope: String,
    #[serde(default)]
    pub repo_path: String,
    #[serde(default)]
    pub defaults: BTreeMap<String, String>,
}
