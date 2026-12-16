mod autostart;
mod desktop_scanner;
mod desktop_visibility;
mod desktop_watcher;
mod file_indexer;
mod file_preview;
mod icon_extractor;
mod launcher;
mod media_control;
mod memory_optimizer;
mod native_dialogs;
mod plugins_host;
mod port_inspector;
mod script_runner;
mod single_instance;
mod storage;
mod system_info;
mod tray;
mod updater;
mod window_control;
mod window_manager;

use file_indexer::FileIndexState;
use system_info::CpuSnapshotState;
use tauri::{Emitter, Manager, WindowEvent};
use window_manager::WorkbenchRuntimeState;

#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    if let Ok(cfg) = storage::load_config() {
        if cfg.restore_native_icons_on_exit {
            desktop_visibility::restore_native_desktop_icons_if_hidden();
        }
    }
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(2000));
        std::process::exit(0);
    });
    app.exit(0);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    std::panic::set_hook(Box::new(|info| {
        desktop_visibility::restore_native_desktop_icons_if_hidden();
        if let Ok((dir, _)) = storage::ensure_data_dirs() {
            let loc = info
                .location()
                .map(|l| format!("{}:{}", l.file(), l.line()))
                .unwrap_or_else(|| "unknown".to_string());
            let summary = format!("v{} panic at {}\n", env!("CARGO_PKG_VERSION"), loc);
            let _ = std::fs::write(dir.join("backups").join("crash-last.log"), summary);
        }
    }));

    let Some(instance_guard) = single_instance::acquire_or_notify_existing() else {
        return;
    };

    let initial_cfg = storage::load_config().unwrap_or_default();
    let runtime_state = WorkbenchRuntimeState::default();
    let file_index_state = FileIndexState::default();
    let cpu_snapshot_state = CpuSnapshotState::default();
    let initial_search_dirs = initial_cfg.search_dirs.clone();

    tauri::Builder::default()
        .manage(instance_guard)
        .manage(runtime_state)
        .manage(file_index_state.clone())
        .manage(cpu_snapshot_state)
        .manage(desktop_watcher::MappedFolderWatcherState::default())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .on_window_event(|window, event| {
            if let WindowEvent::ScaleFactorChanged { .. } = event {
                if window.label() == "main" || window.label() == "floating-ball" {
                    let _ = window.emit("stellar://display-topology-changed", ());
                }
            }
            if let WindowEvent::Resized(_) = event {
                let label = window.label();
                if label == "main" || label == "floating-ball" {
                    if let Ok(true) = window.is_minimized() {
                        let _ = window.unminimize();
                        if label == "floating-ball" {
                            let _ = window.set_always_on_top(true);
                        }
                    }
                }
            }
        })
        .setup(move |app| {
            tray::setup_tray(app.handle())?;
            tray::bind_orb_menu_events(app.handle());
            plugins_host::ensure_sample_external_plugin();
            single_instance::spawn_ipc_listener(
                app.handle().clone(),
                app.state::<single_instance::SingleInstanceGuard>().inner(),
            );
            window_manager::apply_initial_window_state(
                app.handle(),
                initial_cfg.floating_ball_enabled,
                initial_cfg.orb_x,
                initial_cfg.orb_y,
                initial_cfg.preferred_monitor_index,
            );
            let _ = window_manager::apply_global_hotkey(
                app.handle(),
                initial_cfg.hotkey_enabled,
                &initial_cfg.hotkey,
            );
            if let Ok(watcher_handle) = desktop_watcher::start_desktop_watcher(app.handle().clone())
            {
                app.manage(watcher_handle);
            }
            if initial_cfg.hide_native_icons_on_start {
                desktop_visibility::hide_native_desktop_icons_if_visible();
                std::thread::spawn(|| {
                    std::thread::sleep(std::time::Duration::from_millis(450));
                    desktop_visibility::hide_native_desktop_icons_if_visible();
                });
            }
            file_indexer::spawn_index_refresh(file_index_state, initial_search_dirs);
            window_manager::start_desktop_guard(app.handle().clone());
            std::thread::spawn(|| {
                std::thread::sleep(std::time::Duration::from_secs(5));
                if let Ok((dir, _)) = storage::ensure_data_dirs() {
                    storage::prune_cache_dir(&dir.join("icon-cache"), 30, 32 * 1024 * 1024);
                    storage::prune_cache_dir(&dir.join("clipboard-cache"), 14, 48 * 1024 * 1024);
                }
                std::thread::sleep(std::time::Duration::from_secs(3));
                storage::maybe_create_daily_snapshot();
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            desktop_scanner::scan_desktop_items,
            desktop_scanner::inspect_external_paths,
            desktop_scanner::list_directory_entries,
            desktop_watcher::sync_watched_folders,
            icon_extractor::get_item_icons,
            icon_extractor::fetch_web_entry_meta,
            icon_extractor::read_local_image_data_url,
            launcher::launch_item,
            launcher::reveal_in_explorer,
            launcher::run_system_action,
            launcher::move_to_recycle_bin,
            launcher::empty_recycle_bin,
            launcher::transfer_files_to_folder,
            media_control::get_media_session,
            media_control::send_media_command,
            file_indexer::rebuild_file_index,
            file_indexer::search_indexed_files,
            file_indexer::get_index_stats,
            file_indexer::get_indexed_files_snapshot,
            file_indexer::get_recent_files,
            native_dialogs::pick_path_dialog,
            system_info::get_system_metrics,
            system_info::read_clipboard_text,
            system_info::write_clipboard_text,
            system_info::read_clipboard_image,
            system_info::write_clipboard_image,
            system_info::is_process_elevated,
            system_info::relaunch_non_elevated,
            system_info::export_diagnostic_bundle,
            system_info::get_install_mode,
            system_info::uninstall_workbench,
            plugins_host::list_external_plugins,
            plugins_host::load_external_plugin_code,
            plugins_host::plugin_storage_get,
            plugins_host::plugin_storage_set,
            plugins_host::open_plugins_folder,
            plugins_host::create_external_plugin_template,
            plugins_host::import_external_plugin_zip,
            plugins_host::uninstall_external_plugin,
            desktop_visibility::toggle_native_desktop_icons,
            window_manager::toggle_workbench,
            window_manager::hide_workbench,
            window_manager::drop_workbench,
            window_manager::set_floating_ball_visible,
            window_manager::snap_floating_ball_to_edge,
            window_manager::get_orb_drag_anchor,
            window_manager::move_orb_to_cursor,
            window_manager::set_orb_dock_state,
            window_manager::is_cursor_over_orb,
            window_manager::list_monitors,
            window_manager::move_workbench_to_monitor,
            window_manager::heal_window_bounds,
            window_manager::update_global_hotkey,
            autostart::get_autostart,
            autostart::set_autostart,
            storage::get_data_paths,
            storage::load_config,
            storage::save_config,
            storage::load_workspaces,
            storage::save_workspaces,
            storage::export_backup_json,
            storage::import_backup_json,
            storage::get_cache_stats,
            storage::clear_app_caches,
            storage::list_snapshot_backups,
            storage::create_snapshot_backup,
            storage::restore_snapshot_backup,
            storage::delete_snapshot_backup,
            storage::check_recovery_prompt,
            storage::dismiss_recovery_prompt,
            storage::export_migration_bundle,
            storage::import_migration_bundle,
            tray::show_orb_context_menu,
            window_control::list_external_windows,
            window_control::control_external_window,
            file_preview::preview_file_quick,
            file_preview::copy_files_to_clipboard,
            script_runner::run_custom_script,
            port_inspector::list_tcp_ports,
            port_inspector::list_com_ports,
            port_inspector::kill_process_by_pid,
            updater::download_and_apply_update,
            quit_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Stellar Workbench");
}
