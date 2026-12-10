use crate::desktop_visibility;
use crate::storage;
use crate::window_manager::WorkbenchRuntimeState;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let toggle_item = MenuItem::with_id(app, "toggle", "唤出 / 收起工作台", true, None::<&str>)?;
    let toggle_desktop =
        MenuItem::with_id(app, "toggle-desktop", "显示 / 隐藏原生桌面图标", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "安全退出", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&toggle_item, &toggle_desktop, &quit_item])?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("星空工作台 · Stellar Workbench")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "toggle" => {
                let state = app.state::<WorkbenchRuntimeState>();
                let _ = crate::window_manager::toggle_workbench(app.clone(), state);
            }
            "toggle-desktop" => {
                let _ = desktop_visibility::toggle_native_desktop_icons();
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
