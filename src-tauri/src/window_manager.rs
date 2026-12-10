use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State, WebviewWindow};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

pub struct WorkbenchRuntimeState {
    pub mode: Mutex<String>,
    pub elevated: Mutex<bool>,
}

impl Default for WorkbenchRuntimeState {
    fn default() -> Self {
        Self {
            mode: Mutex::new("desktop-pinned".to_string()),
            elevated: Mutex::new(false),
        }
    }
}

#[cfg(windows)]
pub fn send_window_to_bottom(win: &WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_BOTTOM, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };

    if let Ok(raw_hwnd) = win.hwnd() {
        let hwnd = HWND(raw_hwnd.0);
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                HWND_BOTTOM,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
}

#[cfg(not(windows))]
pub fn send_window_to_bottom(_win: &WebviewWindow) {}

pub fn fit_main_to_work_area(win: &WebviewWindow) {
    let monitor = win
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| win.primary_monitor().ok().flatten());

    if let Some(m) = monitor {
        let area = m.work_area();
        let _ = win.set_position(PhysicalPosition::new(area.position.x, area.position.y));
        let _ = win.set_size(PhysicalSize::new(area.size.width, area.size.height));
    }
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ElevationPayload {
    elevated: bool,
    open_palette: bool,
}

pub fn apply_initial_window_state(app: &AppHandle, mode: &str, floating_ball_enabled: bool) {
    if let Some(main_win) = app.get_webview_window("main") {
        if mode == "background-hidden" {
            let _ = main_win.set_always_on_top(false);
            let _ = main_win.hide();
        } else {
            fit_main_to_work_area(&main_win);
            let _ = main_win.set_always_on_top(false);
            let _ = main_win.show();
            send_window_to_bottom(&main_win);
        }
    }

    if let Some(orb_win) = app.get_webview_window("floating-ball") {
        if let Some(m) = orb_win.primary_monitor().ok().flatten() {
            let area = m.work_area();
            let x = area.position.x + area.size.width as i32 - 92;
            let y = area.position.y + (area.size.height as i32) / 2 - 34;
            let _ = orb_win.set_position(PhysicalPosition::new(x, y));
        }
        if floating_ball_enabled {
            let _ = orb_win.show();
        } else {
            let _ = orb_win.hide();
        }
    }
}

pub fn apply_global_hotkey(app: &AppHandle, enabled: bool, hotkey: &str) -> Result<(), String> {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();

    if !enabled || hotkey.trim().is_empty() {
        return Ok(());
    }

    gs.on_shortcut(hotkey, |app, _shortcut, event| {
        if event.state == ShortcutState::Pressed {
            let state = app.state::<WorkbenchRuntimeState>();
            let _ = toggle_workbench_inner(app, &state, true);
        }
    })
    .map_err(|e| format!("Failed to register global shortcut '{hotkey}': {e}"))
}

fn toggle_workbench_inner(
    app: &AppHandle,
    state: &WorkbenchRuntimeState,
    open_palette: bool,
) -> Result<bool, String> {
    let win = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;

    let mode = state
        .mode
        .lock()
        .map(|g| g.clone())
        .unwrap_or_else(|_| "desktop-pinned".to_string());

    if mode == "background-hidden" {
        let visible = win.is_visible().unwrap_or(false);
        if visible {
            let _ = win.set_always_on_top(false);
            win.hide().map_err(|e| e.to_string())?;
            let _ = app.emit(
                "stellar://elevation-changed",
                ElevationPayload {
                    elevated: false,
                    open_palette: false,
                },
            );
            return Ok(false);
        } else {
            fit_main_to_work_area(&win);
            win.show().map_err(|e| e.to_string())?;
            let _ = win.set_always_on_top(true);
            let _ = win.set_focus();
            let _ = app.emit(
                "stellar://elevation-changed",
                ElevationPayload {
                    elevated: true,
                    open_palette,
                },
            );
            return Ok(true);
        }
    }

    // desktop-pinned mode: toggle temporary TopMost elevation
    let mut elevated = state.elevated.lock().map_err(|e| e.to_string())?;
    *elevated = !*elevated;
    let _ = win.show();
    let _ = win.set_always_on_top(*elevated);
    if *elevated {
        let _ = win.set_focus();
    } else {
        send_window_to_bottom(&win);
    }
    let _ = app.emit(
        "stellar://elevation-changed",
        ElevationPayload {
            elevated: *elevated,
            open_palette: *elevated && open_palette,
        },
    );
    Ok(*elevated)
}

#[tauri::command]
pub fn toggle_workbench(
    app: AppHandle,
    state: State<'_, WorkbenchRuntimeState>,
) -> Result<bool, String> {
    toggle_workbench_inner(&app, &state, false)
}

#[tauri::command]
pub fn drop_workbench(
    app: AppHandle,
    state: State<'_, WorkbenchRuntimeState>,
) -> Result<(), String> {
    let win = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;

    let mode = state
        .mode
        .lock()
        .map(|g| g.clone())
        .unwrap_or_else(|_| "desktop-pinned".to_string());

    if let Ok(mut elevated) = state.elevated.lock() {
        *elevated = false;
    }
    let _ = win.set_always_on_top(false);

    if mode == "background-hidden" {
        let _ = win.hide();
    } else {
        send_window_to_bottom(&win);
    }
    let _ = app.emit(
        "stellar://elevation-changed",
        ElevationPayload {
            elevated: false,
            open_palette: false,
        },
    );
    Ok(())
}

#[tauri::command]
pub fn set_workbench_mode(
    app: AppHandle,
    state: State<'_, WorkbenchRuntimeState>,
    mode: String,
) -> Result<(), String> {
    if let Ok(mut guard) = state.mode.lock() {
        *guard = mode.clone();
    }
    if let Ok(mut elevated) = state.elevated.lock() {
        *elevated = false;
    }

    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_always_on_top(false);
        if mode == "background-hidden" {
            let _ = win.hide();
        } else {
            fit_main_to_work_area(&win);
            let _ = win.show();
            send_window_to_bottom(&win);
        }
        let _ = app.emit(
            "stellar://elevation-changed",
            ElevationPayload {
                elevated: false,
                open_palette: false,
            },
        );
    }
    Ok(())
}

#[tauri::command]
pub fn set_floating_ball_visible(app: AppHandle, visible: bool) -> Result<(), String> {
    if let Some(orb) = app.get_webview_window("floating-ball") {
        if visible {
            orb.show().map_err(|e| e.to_string())?;
        } else {
            orb.hide().map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn snap_floating_ball_to_edge(app: AppHandle) -> Result<String, String> {
    let orb = app
        .get_webview_window("floating-ball")
        .ok_or_else(|| "Floating ball window not found".to_string())?;

    let pos = orb.outer_position().map_err(|e| e.to_string())?;
    let size = orb.outer_size().map_err(|e| e.to_string())?;
    let monitor = orb
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| orb.primary_monitor().ok().flatten())
        .ok_or_else(|| "No monitor found".to_string())?;

    let area = monitor.work_area();
    let ball_w = size.width as i32;
    let ball_h = size.height as i32;
    let left_x = area.position.x;
    let right_x = area.position.x + area.size.width as i32 - ball_w;
    let center_x = pos.x + ball_w / 2;
    let mid_screen = area.position.x + (area.size.width as i32) / 2;

    let (target_x, side) = if center_x <= mid_screen {
        (left_x, "left".to_string())
    } else {
        (right_x, "right".to_string())
    };

    let min_y = area.position.y;
    let max_y = (area.position.y + area.size.height as i32 - ball_h).max(min_y);
    let target_y = pos.y.clamp(min_y, max_y);

    orb.set_position(PhysicalPosition::new(target_x, target_y))
        .map_err(|e| e.to_string())?;

    Ok(side)
}

#[tauri::command]
pub fn update_global_hotkey(
    app: AppHandle,
    enabled: bool,
    hotkey: String,
) -> Result<(), String> {
    apply_global_hotkey(&app, enabled, &hotkey)
}
