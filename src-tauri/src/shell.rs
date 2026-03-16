use anyhow::{anyhow, Context, Result};
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use tauri::menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem, SubmenuBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};

use crate::models::Prompt;
use crate::{with_service, AppState};

pub const MAIN_WINDOW_LABEL: &str = "main";
pub const EVENT_OPEN_SAVE_DRAFT: &str = "shell:open-save-draft";
pub const EVENT_LIBRARY_CHANGED: &str = "shell:library-changed";
pub const EVENT_OPEN_SETTINGS: &str = "shell:open-settings";

const TRAY_ID: &str = "menubar";
const MENU_OPEN_PICKER: &str = "shell:open-picker";
const MENU_SAVE_CLIPBOARD: &str = "shell:save-clipboard";
const MENU_OPEN_SETTINGS: &str = "shell:open-settings";
const MENU_QUIT: &str = "shell:quit";
const MENU_COPY_PREFIX: &str = "shell:copy:";

#[derive(Default)]
pub struct ShellState {
    manager: Option<GlobalHotKeyManager>,
    picker_hotkey: Option<HotKey>,
    save_hotkey: Option<HotKey>,
    listener_started: bool,
}

pub fn configure(app: &AppHandle) -> Result<()> {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = window.hide();
    }
    register_hotkeys(app)?;
    refresh_tray(app)?;
    Ok(())
}

pub fn register_hotkeys(app: &AppHandle) -> Result<()> {
    let settings = with_service(app.state::<AppState>(), |service| service.settings())?;
    let picker_hotkey = parse_hotkey(&settings.picker_hotkey)?;
    let save_hotkey = parse_hotkey(&settings.save_hotkey)?;

    let state = app.state::<AppState>();
    let mut shell = state
        .shell
        .lock()
        .map_err(|_| anyhow!("shell state lock poisoned"))?;
    let previous_picker = shell.picker_hotkey.take();
    let previous_save = shell.save_hotkey.take();

    if let Some(manager) = shell.manager.as_mut() {
        if let Some(hotkey) = previous_picker {
            let _ = manager.unregister(hotkey);
        }
        if let Some(hotkey) = previous_save {
            let _ = manager.unregister(hotkey);
        }
        manager.register(picker_hotkey)?;
        manager.register(save_hotkey)?;
    } else {
        let manager = GlobalHotKeyManager::new().context("create global hotkey manager")?;
        manager.register(picker_hotkey)?;
        manager.register(save_hotkey)?;
        shell.manager = Some(manager);
    }

    shell.picker_hotkey = Some(picker_hotkey);
    shell.save_hotkey = Some(save_hotkey);
    let should_start_listener = !shell.listener_started;
    shell.listener_started = true;
    drop(shell);

    if should_start_listener {
        let app_handle = app.clone();
        std::thread::spawn(move || {
            let receiver = GlobalHotKeyEvent::receiver();
            while let Ok(event) = receiver.recv() {
                if event.state != HotKeyState::Released {
                    continue;
                }
                let state = app_handle.state::<AppState>();
                let shell = match state.shell.lock() {
                    Ok(shell) => shell,
                    Err(_) => continue,
                };
                if shell.picker_hotkey.as_ref().map(|hotkey| hotkey.id()) == Some(event.id) {
                    let _ = show_picker(&app_handle);
                } else if shell.save_hotkey.as_ref().map(|hotkey| hotkey.id()) == Some(event.id) {
                    let _ = open_save_flow(&app_handle);
                }
            }
        });
    }

    Ok(())
}

pub fn refresh_tray(app: &AppHandle) -> Result<()> {
    let (recent, favorites) =
        with_service(app.state::<AppState>(), |service| service.tray_sections())?;
    let menu = build_menu(app, &recent, &favorites)?;

    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        tray.set_menu(Some(menu))?;
    } else {
        TrayIconBuilder::with_id(TRAY_ID)
            .tooltip("mac-ai-agent-clipboard")
            .menu(&menu)
            .show_menu_on_left_click(false)
            .on_menu_event(|app, event| {
                let _ = handle_menu_event(app, event.id().as_ref());
            })
            .on_tray_icon_event(|tray, event| {
                if matches!(
                    event,
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    }
                ) {
                    let _ = show_picker(tray.app_handle());
                }
            })
            .build(app)?;
    }

    Ok(())
}

pub fn emit_library_changed(app: &AppHandle) {
    let _ = app.emit(EVENT_LIBRARY_CHANGED, ());
}

pub fn show_picker(app: &AppHandle) -> Result<()> {
    let window = app
        .get_webview_window(MAIN_WINDOW_LABEL)
        .ok_or_else(|| anyhow!("main window not found"))?;
    window.show()?;
    window.set_focus()?;
    Ok(())
}

pub fn open_save_flow(app: &AppHandle) -> Result<()> {
    let draft = with_service(app.state::<AppState>(), |service| {
        service.prepare_clipboard_draft()
    })?;
    show_picker(app)?;
    app.emit(EVENT_OPEN_SAVE_DRAFT, draft)?;
    Ok(())
}

pub fn open_settings_panel(app: &AppHandle) -> Result<()> {
    show_picker(app)?;
    app.emit(EVENT_OPEN_SETTINGS, ())?;
    Ok(())
}

fn build_menu(
    app: &AppHandle<Wry>,
    recent: &[Prompt],
    favorites: &[Prompt],
) -> Result<tauri::menu::Menu<Wry>> {
    let open_picker = MenuItemBuilder::with_id(MENU_OPEN_PICKER, "Open Prompt Picker")
        .accelerator("Option+Space")
        .build(app)?;
    let save_clipboard = MenuItemBuilder::with_id(MENU_SAVE_CLIPBOARD, "Save Current Clipboard")
        .accelerator("Ctrl+Option+S")
        .build(app)?;
    let open_settings = MenuItemBuilder::with_id(MENU_OPEN_SETTINGS, "Settings").build(app)?;
    let quit = MenuItemBuilder::with_id(MENU_QUIT, "Quit").build(app)?;

    let recent_menu = build_section(app, "Recent Prompts", "recent", recent)?;
    let favorites_menu = build_section(app, "Favorite Prompts", "favorite", favorites)?;

    Ok(MenuBuilder::new(app)
        .item(&open_picker)
        .item(&save_clipboard)
        .separator()
        .item(&recent_menu)
        .item(&favorites_menu)
        .separator()
        .item(&open_settings)
        .item(&PredefinedMenuItem::separator(app)?)
        .item(&quit)
        .build()?)
}

fn build_section(
    app: &AppHandle<Wry>,
    title: &str,
    prefix: &str,
    prompts: &[Prompt],
) -> Result<tauri::menu::Submenu<Wry>> {
    let mut builder = SubmenuBuilder::new(app, title);
    if prompts.is_empty() {
        let empty = MenuItemBuilder::with_id(format!("noop:{prefix}"), "No prompts yet")
            .enabled(false)
            .build(app)?;
        builder = builder.item(&empty);
    } else {
        for prompt in prompts.iter().take(3) {
            let item = MenuItemBuilder::with_id(
                format!("{MENU_COPY_PREFIX}{prefix}:{}", prompt.id),
                prompt.title.clone(),
            )
            .build(app)?;
            builder = builder.item(&item);
        }
    }
    builder.build().map_err(Into::into)
}

fn handle_menu_event(app: &AppHandle<Wry>, menu_id: &str) -> Result<()> {
    match menu_id {
        MENU_OPEN_PICKER => show_picker(app),
        MENU_OPEN_SETTINGS => open_settings_panel(app),
        MENU_SAVE_CLIPBOARD => open_save_flow(app),
        MENU_QUIT => {
            app.exit(0);
            Ok(())
        }
        _ if menu_id.starts_with(MENU_COPY_PREFIX) => {
            let prompt_id = menu_id
                .split(':')
                .last()
                .ok_or_else(|| anyhow!("invalid prompt menu id"))?;
            with_service(app.state::<AppState>(), |service| {
                service.copy_prompt_to_clipboard(prompt_id).map(|_| ())
            })?;
            refresh_tray(app)?;
            emit_library_changed(app);
            Ok(())
        }
        _ => Ok(()),
    }
}

fn parse_hotkey(raw: &str) -> Result<HotKey> {
    let mut modifiers = Modifiers::empty();
    let mut code = None;

    for token in raw
        .split('+')
        .map(str::trim)
        .filter(|token| !token.is_empty())
    {
        match token.to_ascii_lowercase().as_str() {
            "alt" | "option" => modifiers |= Modifiers::ALT,
            "ctrl" | "control" => modifiers |= Modifiers::CONTROL,
            "shift" => modifiers |= Modifiers::SHIFT,
            "cmd" | "command" | "super" | "meta" => modifiers |= Modifiers::SUPER,
            "space" => code = Some(Code::Space),
            "s" | "keys" => code = Some(Code::KeyS),
            "p" | "keyp" => code = Some(Code::KeyP),
            "a" | "keya" => code = Some(Code::KeyA),
            "r" | "keyr" => code = Some(Code::KeyR),
            value => return Err(anyhow!("unsupported hotkey token `{value}`")),
        }
    }

    let code = code.ok_or_else(|| anyhow!("hotkey is missing a primary key"))?;
    Ok(HotKey::new(Some(modifiers), code))
}
