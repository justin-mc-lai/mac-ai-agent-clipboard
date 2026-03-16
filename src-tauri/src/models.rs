use serde::{Deserialize, Serialize};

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
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            picker_hotkey: "Alt+Space".into(),
            save_hotkey: "Ctrl+Alt+S".into(),
            default_category_id: "cat-system-general".into(),
            built_in_seed_version: "v0.2.0".into(),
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
