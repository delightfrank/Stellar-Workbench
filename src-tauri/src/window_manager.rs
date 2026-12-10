use std::sync::Mutex;
use tauri::{AppHandle, Manager, State};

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

#[tauri::command]
pub fn toggle_workbench(
    app: AppHandle,
    state: State<'_, WorkbenchRuntimeState>,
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
            win.hide().map_err(|e| e.to_string())?;
            return Ok(false);
        } else {
            win.show().map_err(|e| e.to_string())?;
            let _ = win.set_always_on_top(true);
            let _ = win.set_focus();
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
    }
    Ok(*elevated)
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
    if let Some(win) = app.get_webview_window("main") {
        if mode == "background-hidden" {
            let _ = win.set_always_on_top(false);
            let _ = win.hide();
        } else {
            let _ = win.set_always_on_top(false);
            let _ = win.show();
        }
    }
    Ok(())
}
