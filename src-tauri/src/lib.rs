mod imported_skill_prompts;
mod models;
mod service;
mod shell;
mod workflow;

use std::sync::Mutex;

use anyhow::{anyhow, Result};
use tauri::{AppHandle, Manager, State};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::models::{
    AppCapabilities, AppSettings, ClipboardDraftPayload, ClipboardHistoryItem, CopyPromptOutcome,
    CopyRenderedStepOutcome, CreateWorkflowFromPromptsInput, LibrarySnapshot, Prompt,
    PromptFilters, RenderHistoryItem, RenderPreview, SaveBundleVariantInput, SaveProfileInput,
    SavePromptDraft, SavePromptOutcome, SettingsUpdate, TemplateBundle, TemplateBundleDetail,
    TemplateProfile, TemplateStep, TemplateVariable, UpdateProfileInput, UpdatePromptInput,
    UpdateUserBundleInput, WorkflowWorkspaceSnapshot,
};
use crate::service::AppService;
use crate::shell::ShellState;

pub struct AppState {
    service: Mutex<AppService>,
    shell: Mutex<ShellState>,
}

impl AppState {
    fn new(service: AppService) -> Self {
        Self {
            service: Mutex::new(service),
            shell: Mutex::new(ShellState::default()),
        }
    }
}

pub fn with_service<T>(
    state: State<'_, AppState>,
    f: impl FnOnce(&mut AppService) -> Result<T>,
) -> Result<T> {
    let mut service = state
        .service
        .lock()
        .map_err(|_| anyhow!("application service lock poisoned"))?;
    f(&mut service)
}

#[tauri::command]
fn load_library_snapshot(
    state: State<'_, AppState>,
    filters: Option<PromptFilters>,
) -> Result<LibrarySnapshot, String> {
    with_service(state, |service| {
        service.library_snapshot(filters.unwrap_or_default())
    })
    .map_err(error_to_string)
}

#[tauri::command]
fn list_prompts(state: State<'_, AppState>, filters: PromptFilters) -> Result<Vec<Prompt>, String> {
    with_service(state, |service| service.list_prompts(&filters)).map_err(error_to_string)
}

#[tauri::command]
fn prepare_clipboard_draft(state: State<'_, AppState>) -> Result<ClipboardDraftPayload, String> {
    with_service(state, |service| service.prepare_clipboard_draft()).map_err(error_to_string)
}

#[tauri::command]
fn save_clipboard_prompt(
    app: AppHandle,
    state: State<'_, AppState>,
    draft: SavePromptDraft,
) -> Result<SavePromptOutcome, String> {
    let outcome = with_service(state, |service| service.save_clipboard_prompt(draft))
        .map_err(error_to_string)?;
    shell::refresh_tray(&app).map_err(error_to_string)?;
    shell::emit_library_changed(&app);
    Ok(outcome)
}

#[tauri::command]
fn save_prompt_with_body(
    app: AppHandle,
    state: State<'_, AppState>,
    payload: ClipboardDraftPayload,
) -> Result<SavePromptOutcome, String> {
    let outcome = with_service(state, |service| service.save_prompt_with_body(payload))
        .map_err(error_to_string)?;
    shell::refresh_tray(&app).map_err(error_to_string)?;
    shell::emit_library_changed(&app);
    Ok(outcome)
}

#[tauri::command]
fn copy_prompt_to_clipboard(
    app: AppHandle,
    state: State<'_, AppState>,
    prompt_id: String,
) -> Result<CopyPromptOutcome, String> {
    let outcome = with_service(state, |service| {
        service.copy_prompt_to_clipboard(&prompt_id)
    })
    .map_err(error_to_string)?;
    shell::refresh_tray(&app).map_err(error_to_string)?;
    shell::emit_library_changed(&app);
    Ok(outcome)
}

#[tauri::command]
fn copy_history_item_to_clipboard(
    app: AppHandle,
    state: State<'_, AppState>,
    history_id: String,
) -> Result<ClipboardHistoryItem, String> {
    let item = with_service(state, |service| {
        service.copy_history_item_to_clipboard(&history_id)
    })
    .map_err(error_to_string)?;
    shell::emit_library_changed(&app);
    Ok(item)
}

#[tauri::command]
fn save_builtin_as_user_prompt(
    app: AppHandle,
    state: State<'_, AppState>,
    prompt_id: String,
) -> Result<Prompt, String> {
    let prompt = with_service(state, |service| {
        service.save_builtin_as_user_prompt(&prompt_id)
    })
    .map_err(error_to_string)?;
    shell::refresh_tray(&app).map_err(error_to_string)?;
    shell::emit_library_changed(&app);
    Ok(prompt)
}

#[tauri::command]
fn hide_builtin_prompt(
    app: AppHandle,
    state: State<'_, AppState>,
    prompt_id: String,
) -> Result<Prompt, String> {
    let prompt = with_service(state, |service| service.hide_builtin_prompt(&prompt_id))
        .map_err(error_to_string)?;
    shell::refresh_tray(&app).map_err(error_to_string)?;
    shell::emit_library_changed(&app);
    Ok(prompt)
}

#[tauri::command]
fn update_user_prompt(
    app: AppHandle,
    state: State<'_, AppState>,
    input: UpdatePromptInput,
) -> Result<Prompt, String> {
    let prompt = with_service(state, |service| service.update_user_prompt(input))
        .map_err(error_to_string)?;
    shell::refresh_tray(&app).map_err(error_to_string)?;
    shell::emit_library_changed(&app);
    Ok(prompt)
}

#[tauri::command]
fn delete_user_prompt(
    app: AppHandle,
    state: State<'_, AppState>,
    prompt_id: String,
) -> Result<(), String> {
    with_service(state, |service| service.delete_user_prompt(&prompt_id))
        .map_err(error_to_string)?;
    shell::refresh_tray(&app).map_err(error_to_string)?;
    shell::emit_library_changed(&app);
    Ok(())
}

#[tauri::command]
fn delete_category(
    app: AppHandle,
    state: State<'_, AppState>,
    category_id: String,
) -> Result<(), String> {
    with_service(state, |service| service.delete_category(&category_id))
        .map_err(error_to_string)?;
    shell::refresh_tray(&app).map_err(error_to_string)?;
    shell::emit_library_changed(&app);
    Ok(())
}

#[tauri::command]
fn create_category(state: State<'_, AppState>, name: String) -> Result<models::Category, String> {
    with_service(state, |service| service.create_category(&name)).map_err(error_to_string)
}

#[tauri::command]
fn reorder_categories(
    state: State<'_, AppState>,
    ordered_ids: Vec<String>,
) -> Result<Vec<models::Category>, String> {
    with_service(state, |service| service.reorder_categories(ordered_ids)).map_err(error_to_string)
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    with_service(state, |service| service.settings()).map_err(error_to_string)
}

#[tauri::command]
fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    update: SettingsUpdate,
) -> Result<AppSettings, String> {
    let settings =
        with_service(state, |service| service.update_settings(update)).map_err(error_to_string)?;
    shell::register_hotkeys(&app).map_err(error_to_string)?;
    Ok(settings)
}

#[tauri::command]
fn get_capabilities() -> AppCapabilities {
    AppCapabilities::default()
}

#[tauri::command]
fn load_workflow_snapshot(state: State<'_, AppState>) -> Result<WorkflowWorkspaceSnapshot, String> {
    with_service(state, |service| service.workflow_snapshot()).map_err(error_to_string)
}

#[tauri::command]
fn list_bundles(state: State<'_, AppState>) -> Result<Vec<TemplateBundle>, String> {
    with_service(state, |service| service.list_workflow_bundles()).map_err(error_to_string)
}

#[tauri::command]
fn get_bundle_detail(
    state: State<'_, AppState>,
    bundle_id: String,
) -> Result<TemplateBundleDetail, String> {
    with_service(state, |service| service.get_bundle_detail(&bundle_id)).map_err(error_to_string)
}

#[tauri::command]
fn list_steps_by_bundle(
    state: State<'_, AppState>,
    bundle_id: String,
) -> Result<Vec<TemplateStep>, String> {
    with_service(state, |service| service.list_steps_by_bundle(&bundle_id)).map_err(error_to_string)
}

#[tauri::command]
fn list_variables_by_step(
    state: State<'_, AppState>,
    step_id: String,
) -> Result<Vec<TemplateVariable>, String> {
    with_service(state, |service| service.list_variables_by_step(&step_id)).map_err(error_to_string)
}

#[tauri::command]
fn list_profiles(state: State<'_, AppState>) -> Result<Vec<TemplateProfile>, String> {
    with_service(state, |service| service.list_profiles()).map_err(error_to_string)
}

#[tauri::command]
fn get_recent_rendered_history(
    state: State<'_, AppState>,
) -> Result<Vec<RenderHistoryItem>, String> {
    with_service(state, |service| service.recent_rendered_history()).map_err(error_to_string)
}

#[tauri::command]
fn render_step_prompt(
    state: State<'_, AppState>,
    step_id: String,
    variables_json: serde_json::Value,
    profile_id: Option<String>,
) -> Result<RenderPreview, String> {
    with_service(state, |service| {
        service.render_step_prompt(&step_id, variables_json, profile_id)
    })
    .map_err(error_to_string)
}

#[tauri::command]
fn copy_rendered_step_prompt(
    app: AppHandle,
    state: State<'_, AppState>,
    step_id: String,
    variables_json: serde_json::Value,
    profile_id: Option<String>,
) -> Result<CopyRenderedStepOutcome, String> {
    let outcome = with_service(state, |service| {
        service.copy_rendered_step_prompt(&step_id, variables_json, profile_id)
    })
    .map_err(error_to_string)?;
    shell::emit_library_changed(&app);
    Ok(outcome)
}

#[tauri::command]
fn save_bundle_variant(
    app: AppHandle,
    state: State<'_, AppState>,
    input: SaveBundleVariantInput,
) -> Result<TemplateBundle, String> {
    let bundle = with_service(state, |service| service.save_bundle_variant(input))
        .map_err(error_to_string)?;
    shell::emit_library_changed(&app);
    Ok(bundle)
}

#[tauri::command]
fn create_workflow_from_prompts(
    app: AppHandle,
    state: State<'_, AppState>,
    input: CreateWorkflowFromPromptsInput,
) -> Result<TemplateBundleDetail, String> {
    let detail = with_service(state, |service| service.create_workflow_from_prompts(input))
        .map_err(error_to_string)?;
    shell::emit_library_changed(&app);
    Ok(detail)
}

#[tauri::command]
fn update_user_bundle(
    app: AppHandle,
    state: State<'_, AppState>,
    input: UpdateUserBundleInput,
) -> Result<TemplateBundle, String> {
    let bundle = with_service(state, |service| service.update_user_bundle(input))
        .map_err(error_to_string)?;
    shell::emit_library_changed(&app);
    Ok(bundle)
}

#[tauri::command]
fn create_profile(
    app: AppHandle,
    state: State<'_, AppState>,
    input: SaveProfileInput,
) -> Result<TemplateProfile, String> {
    let profile =
        with_service(state, |service| service.create_profile(input)).map_err(error_to_string)?;
    shell::emit_library_changed(&app);
    Ok(profile)
}

#[tauri::command]
fn update_profile(
    app: AppHandle,
    state: State<'_, AppState>,
    input: UpdateProfileInput,
) -> Result<TemplateProfile, String> {
    let profile =
        with_service(state, |service| service.update_profile(input)).map_err(error_to_string)?;
    shell::emit_library_changed(&app);
    Ok(profile)
}

#[tauri::command]
fn toggle_bundle_favorite(
    app: AppHandle,
    state: State<'_, AppState>,
    bundle_id: String,
    favorite: bool,
) -> Result<TemplateBundle, String> {
    let bundle = with_service(state, |service| {
        service.toggle_bundle_favorite(&bundle_id, favorite)
    })
    .map_err(error_to_string)?;
    shell::emit_library_changed(&app);
    Ok(bundle)
}

#[tauri::command]
fn toggle_bundle_hidden(
    app: AppHandle,
    state: State<'_, AppState>,
    bundle_id: String,
    hidden: bool,
) -> Result<TemplateBundle, String> {
    let bundle = with_service(state, |service| {
        service.toggle_bundle_hidden(&bundle_id, hidden)
    })
    .map_err(error_to_string)?;
    shell::emit_library_changed(&app);
    Ok(bundle)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tauri::Builder::default()
        .setup(|app| {
            let service = AppService::new(&app.handle())?;
            app.manage(AppState::new(service));
            shell::configure(&app.handle())?;
            start_clipboard_watcher(&app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == shell::MAIN_WINDOW_LABEL {
                    let _ = window.hide();
                    api.prevent_close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            load_library_snapshot,
            list_prompts,
            prepare_clipboard_draft,
            save_clipboard_prompt,
            save_prompt_with_body,
            copy_prompt_to_clipboard,
            copy_history_item_to_clipboard,
            save_builtin_as_user_prompt,
            hide_builtin_prompt,
            update_user_prompt,
            delete_user_prompt,
            delete_category,
            create_category,
            reorder_categories,
            get_settings,
            update_settings,
            get_capabilities,
            load_workflow_snapshot,
            list_bundles,
            get_bundle_detail,
            list_steps_by_bundle,
            list_variables_by_step,
            render_step_prompt,
            copy_rendered_step_prompt,
            save_bundle_variant,
            create_workflow_from_prompts,
            list_profiles,
            get_recent_rendered_history,
            update_user_bundle,
            create_profile,
            update_profile,
            toggle_bundle_favorite,
            toggle_bundle_hidden,
        ])
        .run(tauri::generate_context!())
        .expect("run tauri application");
}

fn error_to_string(error: anyhow::Error) -> String {
    error.to_string()
}

fn start_clipboard_watcher(app: &AppHandle) {
    let app_handle = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(900));
        let state = app_handle.state::<AppState>();
        let changed = with_service(state, |service| service.capture_clipboard_snapshot())
            .ok()
            .flatten()
            .is_some();
        if changed {
            shell::emit_library_changed(&app_handle);
        }
    });
}
