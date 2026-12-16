use crate::desktop_visibility;
use crate::storage;
use crate::window_manager::WorkbenchRuntimeState;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

fn build_app_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let toggle_item =
        MenuItem::with_id(app, "toggle", "一键显示 / 隐藏工作台", true, None::<&str>)?;
    let ai_item =
        MenuItem::with_id(app, "ai-assistant", "✦ AI 工作台助手", true, None::<&str>)?;
    let toggle_desktop =
        MenuItem::with_id(app, "toggle-desktop", "显示 / 隐藏原生桌面图标", true, None::<&str>)?;
    let reset_pos =
        MenuItem::with_id(app, "reset-pos", "重置窗口与悬浮球位置", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "安全退出", true, None::<&str>)?;

    Menu::with_items(
        app,
        &[&toggle_item, &ai_item, &toggle_desktop, &reset_pos, &quit_item],
    )
}

fn handle_menu_action(app: &AppHandle, id: &str) {
    match id {
        "toggle" => {
            let state = app.state::<WorkbenchRuntimeState>();
            let _ = crate::window_manager::toggle_workbench(app.clone(), state);
        }
        "ai-assistant" => {
            crate::window_manager::summon_existing_workbench(app);
            use tauri::Emitter;
            let _ = app.emit("stellar://open-ai-assistant", ());
        }
        "toggle-desktop" => {
            let _ = desktop_visibility::toggle_native_desktop_icons();
        }
        "reset-pos" => {
            crate::window_manager::reset_window_positions(app);
        }
        "quit" => {
            if let Ok(cfg) = storage::load_config() {
                if cfg.restore_native_icons_on_exit {
                    desktop_visibility::restore_native_desktop_icons_if_hidden();
                }
            }
            app.exit(0);
        }
        _ => {}
    }
}

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let menu = build_app_menu(app)?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("星空工作台 · Stellar Workbench")
        .on_menu_event(|app, event| {
            handle_menu_action(app, event.id.as_ref());
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                let state = app.state::<WorkbenchRuntimeState>();
                let _ = crate::window_manager::toggle_workbench(app.clone(), state);
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;
    Ok(())
}

pub fn bind_orb_menu_events(app: &AppHandle) {
    if let Some(orb) = app.get_webview_window("floating-ball") {
        orb.on_menu_event(|win, event| {
            handle_menu_action(win.app_handle(), event.id.as_ref());
        });
    }
}

#[tauri::command]
pub fn show_orb_context_menu(app: AppHandle) -> Result<(), String> {
    let orb = app
        .get_webview_window("floating-ball")
        .ok_or_else(|| "Floating ball window not found".to_string())?;
    let menu = build_app_menu(&app).map_err(|e| e.to_string())?;
    orb.popup_menu(&menu).map_err(|e| e.to_string())?;
    Ok(())
}
