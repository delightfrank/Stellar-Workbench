mod autostart;
mod desktop_scanner;
mod desktop_visibility;
mod desktop_watcher;
mod icon_extractor;
mod launcher;
mod storage;
mod tray;
mod window_manager;

use tauri::Manager;
use window_manager::WorkbenchRuntimeState;

#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    if let Ok(cfg) = storage::load_config() {
        if cfg.restore_native_icons_on_exit {
            desktop_visibility::restore_native_desktop_icons_if_hidden();
        }
    }
    app.exit(0);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_cfg = storage::load_config().unwrap_or_default();
    let runtime_state = WorkbenchRuntimeState::default();
    if let Ok(mut guard) = runtime_state.mode.lock() {
        *guard = initial_cfg.mode.clone();
    }

    tauri::Builder::default()
        .manage(runtime_state)
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            tray::setup_tray(app.handle())?;
            if let Ok(watcher_handle) = desktop_watcher::start_desktop_watcher(app.handle().clone()) {
                app.manage(watcher_handle);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            desktop_scanner::scan_desktop_items,
            icon_extractor::get_item_icons,
            launcher::launch_item,
            launcher::reveal_in_explorer,
            desktop_visibility::toggle_native_desktop_icons,
            window_manager::toggle_workbench,
            window_manager::set_workbench_mode,
            autostart::get_autostart,
            autostart::set_autostart,
            storage::get_data_paths,
            storage::load_config,
            storage::save_config,
            storage::load_workspaces,
            storage::save_workspaces,
            quit_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Stellar Workbench");
}
