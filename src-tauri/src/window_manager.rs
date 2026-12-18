use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State, WebviewWindow};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

static ORB_ANIM_GEN: AtomicU64 = AtomicU64::new(0);
static MAIN_BOTTOM_LOCKED: AtomicBool = AtomicBool::new(true);
static ORIG_MAIN_WNDPROC: AtomicIsize = AtomicIsize::new(0);

pub fn set_main_bottom_locked(locked: bool) {
    MAIN_BOTTOM_LOCKED.store(locked, Ordering::SeqCst);
}

#[cfg(windows)]
unsafe extern "system" fn main_bottom_wndproc(
    hwnd: windows::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{
        CallWindowProcW, HWND_BOTTOM, SWP_NOZORDER, WINDOWPOS, WM_WINDOWPOSCHANGING, WNDPROC,
    };

    if msg == WM_WINDOWPOSCHANGING && MAIN_BOTTOM_LOCKED.load(Ordering::Relaxed) && lparam.0 != 0 {
        let wp = &mut *(lparam.0 as *mut WINDOWPOS);
        wp.hwndInsertAfter = HWND_BOTTOM;
        wp.flags &= !SWP_NOZORDER;
    }

    let orig = ORIG_MAIN_WNDPROC.load(Ordering::Relaxed);
    if orig != 0 {
        let orig_fn: WNDPROC = Some(std::mem::transmute(orig));
        return CallWindowProcW(orig_fn, hwnd, msg, wparam, lparam);
    }
    windows::Win32::Foundation::LRESULT(0)
}

#[cfg(windows)]
pub fn install_main_bottom_lock_hook(win: &WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{SetWindowLongPtrW, GWLP_WNDPROC};

    if ORIG_MAIN_WNDPROC.load(Ordering::SeqCst) != 0 {
        return;
    }
    if let Ok(raw_hwnd) = win.hwnd() {
        let hwnd = HWND(raw_hwnd.0);
        unsafe {
            let prev = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, main_bottom_wndproc as isize);
            if prev != 0 {
                ORIG_MAIN_WNDPROC.store(prev, Ordering::SeqCst);
            }
        }
    }
}

#[cfg(not(windows))]
pub fn install_main_bottom_lock_hook(_win: &WebviewWindow) {}

pub struct WorkbenchRuntimeState {
    pub hidden_by_user: Mutex<bool>,
    pub elevated: Mutex<bool>,
    pub restore_hide_after_elevate: Mutex<bool>,
}

impl Default for WorkbenchRuntimeState {
    fn default() -> Self {
        Self {
            hidden_by_user: Mutex::new(false),
            elevated: Mutex::new(false),
            restore_hide_after_elevate: Mutex::new(false),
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

#[cfg(windows)]
pub fn shield_from_show_desktop(win: &WebviewWindow) {
    use windows::core::w;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetWindowLongPtrW, GWL_HWNDPARENT,
    };

    if let Ok(raw_hwnd) = win.hwnd() {
        let hwnd = HWND(raw_hwnd.0);
        unsafe {
            if let Ok(progman) = FindWindowW(w!("Progman"), None) {
                if !progman.0.is_null() {
                    SetWindowLongPtrW(hwnd, GWL_HWNDPARENT, progman.0 as isize);
                }
            }
        }
    }
}

#[cfg(not(windows))]
pub fn shield_from_show_desktop(_win: &WebviewWindow) {}

#[cfg(windows)]
fn clear_desktop_owner(win: &WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{SetWindowLongPtrW, GWL_HWNDPARENT};

    if let Ok(raw_hwnd) = win.hwnd() {
        unsafe {
            SetWindowLongPtrW(HWND(raw_hwnd.0), GWL_HWNDPARENT, 0);
        }
    }
}

#[cfg(not(windows))]
fn clear_desktop_owner(_win: &WebviewWindow) {}

#[cfg(windows)]
fn configure_orb_tool_window(win: &WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongW, SetWindowLongW, GWL_EXSTYLE, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
    };

    if let Ok(raw_hwnd) = win.hwnd() {
        let hwnd = HWND(raw_hwnd.0);
        unsafe {
            let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
            let next = (ex | WS_EX_TOOLWINDOW.0) & !WS_EX_APPWINDOW.0;
            SetWindowLongW(hwnd, GWL_EXSTYLE, next as i32);
        }
    }
}

#[cfg(not(windows))]
fn configure_orb_tool_window(_win: &WebviewWindow) {}

#[cfg(windows)]
fn enforce_orb_exact_size(win: &WebviewWindow) -> (i32, i32) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSENDCHANGING,
    };

    let scale = win.scale_factor().unwrap_or(1.0);
    let px = (56.0 * scale).round().max(40.0) as i32;
    if let Ok(raw_hwnd) = win.hwnd() {
        unsafe {
            let _ = SetWindowPos(
                HWND(raw_hwnd.0),
                HWND_TOPMOST,
                0,
                0,
                px,
                px,
                SWP_NOMOVE | SWP_NOACTIVATE | SWP_NOSENDCHANGING,
            );
        }
    }
    (px, px)
}

#[cfg(not(windows))]
fn enforce_orb_exact_size(_win: &WebviewWindow) -> (i32, i32) {
    (56, 56)
}

pub(crate) fn rect_overlap_ratio(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> f64 {
    let aw = (a.2 - a.0).max(0) as i64;
    let ah = (a.3 - a.1).max(0) as i64;
    let a_area = aw * ah;
    if a_area <= 0 {
        return 0.0;
    }
    let ix1 = a.0.max(b.0);
    let iy1 = a.1.max(b.1);
    let ix2 = a.2.min(b.2);
    let iy2 = a.3.min(b.3);
    let iw = (ix2 - ix1).max(0) as i64;
    let ih = (iy2 - iy1).max(0) as i64;
    (iw * ih) as f64 / a_area as f64
}

#[cfg(windows)]
fn is_main_obscured_by_other_window(app: &AppHandle, main_win: &WebviewWindow) -> bool {
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetWindowLongW, GetWindowRect, IsIconic, IsWindowVisible,
        GWL_EXSTYLE, WS_EX_TOOLWINDOW,
    };

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmGetWindowAttribute(
            hwnd: HWND,
            dwattribute: u32,
            pvattribute: *mut core::ffi::c_void,
            cbattribute: u32,
        ) -> i32;
    }
    const DWMWA_CLOAKED: u32 = 14;
    const WS_EX_NOACTIVATE_FLAG: u32 = 0x0800_0000;

    let Ok(raw_main) = main_win.hwnd() else {
        return false;
    };
    let main_hwnd = HWND(raw_main.0);
    let mut main_rect = RECT::default();
    if unsafe { GetWindowRect(main_hwnd, &mut main_rect) }.is_err() {
        return false;
    }
    let main_bounds = (
        main_rect.left,
        main_rect.top,
        main_rect.right,
        main_rect.bottom,
    );
    let orb_hwnd = app
        .get_webview_window("floating-ball")
        .and_then(|w| w.hwnd().ok())
        .map(|h| HWND(h.0));

    struct ScanCtx {
        main: HWND,
        main_bounds: (i32, i32, i32, i32),
        orb: Option<HWND>,
        obscured: bool,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam.0 as *mut ScanCtx);
        if hwnd == ctx.main {
            // Reached our main workbench window in Z-order; nothing above it obscured it.
            return BOOL(0);
        }
        if let Some(orb) = ctx.orb {
            if hwnd == orb {
                return BOOL(1);
            }
        }
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return BOOL(1);
        }
        let mut cloaked: u32 = 0;
        let hr = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut core::ffi::c_void,
            std::mem::size_of::<u32>() as u32,
        );
        if hr == 0 && cloaked != 0 {
            return BOOL(1);
        }
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if (ex_style & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE_FLAG)) != 0 {
            return BOOL(1);
        }
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return BOOL(1);
        }
        let w = rect.right - rect.left;
        let h = rect.bottom - rect.top;
        if w < 240 || h < 200 {
            return BOOL(1);
        }
        let mut buf = [0u16; 64];
        let len = GetClassNameW(hwnd, &mut buf);
        if len > 0 {
            let cls = String::from_utf16_lossy(&buf[..len as usize]);
            if matches!(
                cls.as_str(),
                "Progman"
                    | "WorkerW"
                    | "Shell_TrayWnd"
                    | "Shell_SecondaryTrayWnd"
                    | "NotifyIconOverflowWindow"
                    | "TopLevelWindowForOverflowXamlIsland"
                    | "Windows.UI.Core.CoreWindow"
            ) {
                return BOOL(1);
            }
        }
        let overlap = rect_overlap_ratio(
            ctx.main_bounds,
            (rect.left, rect.top, rect.right, rect.bottom),
        );
        if overlap < 0.15 {
            return BOOL(1);
        }
        ctx.obscured = true;
        BOOL(0)
    }

    let mut ctx = ScanCtx {
        main: main_hwnd,
        main_bounds,
        orb: orb_hwnd,
        obscured: false,
    };
    unsafe {
        let _ = EnumWindows(Some(enum_proc), LPARAM(&mut ctx as *mut ScanCtx as isize));
    }
    ctx.obscured
}

#[cfg(not(windows))]
fn is_main_obscured_by_other_window(_app: &AppHandle, _main_win: &WebviewWindow) -> bool {
    false
}

#[cfg(windows)]
fn find_monitor_at_cursor(win: &WebviewWindow) -> Option<tauri::Monitor> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

    let mut pt = POINT::default();
    if unsafe { GetCursorPos(&mut pt) }.is_err() {
        return None;
    }
    let monitors = win.available_monitors().ok()?;
    for m in monitors {
        let pos = m.position();
        let size = m.size();
        if pt.x >= pos.x
            && pt.x < pos.x + size.width as i32
            && pt.y >= pos.y
            && pt.y < pos.y + size.height as i32
        {
            return Some(m);
        }
    }
    None
}

#[cfg(not(windows))]
fn find_monitor_at_cursor(_win: &WebviewWindow) -> Option<tauri::Monitor> {
    None
}

pub fn fit_main_to_work_area_with_cursor(win: &WebviewWindow, follow_cursor: bool) {
    let monitor = if follow_cursor {
        find_monitor_at_cursor(win)
    } else {
        None
    }
    .or_else(|| win.current_monitor().ok().flatten())
    .or_else(|| win.primary_monitor().ok().flatten());

    if let Some(m) = monitor {
        let area = m.work_area();
        let _ = win.set_position(PhysicalPosition::new(area.position.x, area.position.y));
        let _ = win.set_size(PhysicalSize::new(area.size.width, area.size.height));
    }
}

pub fn fit_main_to_work_area(win: &WebviewWindow) {
    fit_main_to_work_area_with_cursor(win, false);
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ElevationPayload {
    elevated: bool,
    open_palette: bool,
}

fn emit_elevation(app: &AppHandle, elevated: bool, open_palette: bool) {
    set_main_bottom_locked(!elevated);
    let _ = app.emit(
        "stellar://elevation-changed",
        ElevationPayload {
            elevated,
            open_palette,
        },
    );
}

fn emit_visibility(app: &AppHandle, visible: bool) {
    let _ = app.emit("stellar://visibility-changed", visible);
}

pub fn apply_initial_window_state(
    app: &AppHandle,
    floating_ball_enabled: bool,
    orb_x: Option<i32>,
    orb_y: Option<i32>,
    preferred_monitor_index: Option<usize>,
) {
    if let Some(main_win) = app.get_webview_window("main") {
        let mut positioned = false;
        if let Some(idx) = preferred_monitor_index {
            if let Ok(monitors) = main_win.available_monitors() {
                if let Some(m) = monitors.get(idx) {
                    let area = m.work_area();
                    let _ = main_win.set_position(area.position);
                    let _ = main_win.set_size(area.size);
                    positioned = true;
                }
            }
        }
        if !positioned {
            fit_main_to_work_area(&main_win);
        }
        let _ = main_win.set_always_on_top(false);
        shield_from_show_desktop(&main_win);
        install_main_bottom_lock_hook(&main_win);
        crate::memory_optimizer::apply_webview_low_memory(&main_win);
        let _ = main_win.show();
        send_window_to_bottom(&main_win);
        emit_visibility(app, true);
    }

    if let Some(orb_win) = app.get_webview_window("floating-ball") {
        configure_orb_tool_window(&orb_win);
        let (ball_w, ball_h) = enforce_orb_exact_size(&orb_win);
        let _ = orb_win.set_always_on_top(true);
        if let Some(m) = orb_win.primary_monitor().ok().flatten() {
            let area = m.work_area();
            let default_x = area.position.x + area.size.width as i32 - ball_w - 6;
            let default_y = area.position.y + (area.size.height as i32) / 2 - ball_h / 2;

            let min_x = area.position.x - ball_w;
            let max_x = area.position.x + area.size.width as i32 - ball_w - 6;
            let min_y = area.position.y + 8;
            let max_y = (area.position.y + area.size.height as i32 - ball_h - 8).max(min_y);

            let x = orb_x.unwrap_or(default_x).clamp(min_x, max_x);
            let y = orb_y.unwrap_or(default_y).clamp(min_y, max_y);
            let _ = orb_win.set_position(PhysicalPosition::new(x, y));
        }
        crate::memory_optimizer::apply_webview_low_memory(&orb_win);
        if floating_ball_enabled {
            let _ = orb_win.show();
        } else {
            let _ = orb_win.hide();
        }
    }
    crate::memory_optimizer::start_periodic_memory_trim();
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
            let _ = hotkey_summon_inner(app, &state);
        }
    })
    .map_err(|e| format!("Failed to register global shortcut '{hotkey}': {e}"))
}

fn hotkey_summon_inner(app: &AppHandle, state: &WorkbenchRuntimeState) -> Result<bool, String> {
    let win = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;

    let is_elevated = state.elevated.lock().map(|g| *g).unwrap_or(false);
    if is_elevated {
        let _ = drop_workbench_inner(app, state);
        return Ok(false);
    }

    let was_hidden = !win.is_visible().unwrap_or(false);
    if let Ok(mut restore) = state.restore_hide_after_elevate.lock() {
        *restore = was_hidden;
    }
    if let Ok(mut hidden) = state.hidden_by_user.lock() {
        *hidden = false;
    }
    if let Ok(mut elevated) = state.elevated.lock() {
        *elevated = true;
    }

    fit_main_to_work_area_with_cursor(&win, true);
    clear_desktop_owner(&win);
    let _ = win.show();
    set_main_bottom_locked(false);
    let _ = win.set_always_on_top(true);
    let _ = win.set_focus();
    emit_visibility(app, true);
    emit_elevation(app, true, true);
    Ok(true)
}

fn drop_workbench_inner(app: &AppHandle, state: &WorkbenchRuntimeState) -> Result<(), String> {
    let win = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;

    if let Ok(mut elevated) = state.elevated.lock() {
        *elevated = false;
    }
    let _ = win.set_always_on_top(false);

    let should_hide = state
        .restore_hide_after_elevate
        .lock()
        .map(|mut g| {
            let v = *g;
            *g = false;
            v
        })
        .unwrap_or(false);

    if should_hide {
        if let Ok(mut hidden) = state.hidden_by_user.lock() {
            *hidden = true;
        }
        emit_visibility(app, false);
        let _ = win.hide();
        crate::memory_optimizer::schedule_working_set_trim(250);
        crate::memory_optimizer::schedule_webview_suspend(app.clone(), 15);
    } else {
        shield_from_show_desktop(&win);
        send_window_to_bottom(&win);
    }

    emit_elevation(app, false, false);
    Ok(())
}

#[tauri::command]
pub fn hide_workbench(
    app: AppHandle,
    state: State<'_, WorkbenchRuntimeState>,
) -> Result<(), String> {
    let win = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;

    if let Ok(mut hidden) = state.hidden_by_user.lock() {
        *hidden = true;
    }
    if let Ok(mut elevated) = state.elevated.lock() {
        *elevated = false;
    }
    if let Ok(mut restore) = state.restore_hide_after_elevate.lock() {
        *restore = false;
    }
    let _ = win.set_always_on_top(false);
    emit_visibility(&app, false);
    win.hide().map_err(|e| e.to_string())?;
    crate::memory_optimizer::schedule_working_set_trim(250);
    emit_elevation(&app, false, false);
    Ok(())
}

#[tauri::command]
pub fn toggle_workbench(
    app: AppHandle,
    state: State<'_, WorkbenchRuntimeState>,
) -> Result<bool, String> {
    let win = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;

    let is_visible = win.is_visible().unwrap_or(false);
    let obscured = is_main_obscured_by_other_window(&app, &win);

    if !is_visible {
        crate::memory_optimizer::resume_webview(&win);
        fit_main_to_work_area_with_cursor(&win, obscured);
        if let Ok(mut hidden) = state.hidden_by_user.lock() {
            *hidden = false;
        }
        if obscured {
            if let Ok(mut elevated) = state.elevated.lock() {
                *elevated = true;
            }
            if let Ok(mut restore) = state.restore_hide_after_elevate.lock() {
                *restore = true;
            }
            clear_desktop_owner(&win);
            win.show().map_err(|e| e.to_string())?;
            set_main_bottom_locked(false);
    let _ = win.set_always_on_top(true);
            let _ = win.set_focus();
            emit_visibility(&app, true);
            emit_elevation(&app, true, false);
        } else {
            if let Ok(mut elevated) = state.elevated.lock() {
                *elevated = false;
            }
            if let Ok(mut restore) = state.restore_hide_after_elevate.lock() {
                *restore = false;
            }
            shield_from_show_desktop(&win);
            win.show().map_err(|e| e.to_string())?;
            let _ = win.set_always_on_top(false);
            send_window_to_bottom(&win);
            let _ = win.set_focus();
            emit_visibility(&app, true);
            emit_elevation(&app, false, false);
        }
        return Ok(true);
    }

    let is_elevated = state.elevated.lock().map(|g| *g).unwrap_or(false);
    if is_elevated {
        if let Ok(mut elevated) = state.elevated.lock() {
            *elevated = false;
        }
        if let Ok(mut restore) = state.restore_hide_after_elevate.lock() {
            *restore = false;
        }
        if let Ok(mut hidden) = state.hidden_by_user.lock() {
            *hidden = true;
        }
        let _ = win.set_always_on_top(false);
        emit_visibility(&app, false);
        win.hide().map_err(|e| e.to_string())?;
        crate::memory_optimizer::schedule_working_set_trim(250);
        crate::memory_optimizer::schedule_webview_suspend(app.clone(), 15);
        emit_elevation(&app, false, false);
        return Ok(false);
    }

    if obscured {
        if let Ok(mut elevated) = state.elevated.lock() {
            *elevated = true;
        }
        if let Ok(mut restore) = state.restore_hide_after_elevate.lock() {
            *restore = false;
        }
        clear_desktop_owner(&win);
        set_main_bottom_locked(false);
    let _ = win.set_always_on_top(true);
        let _ = win.set_focus();
        emit_elevation(&app, true, false);
        return Ok(true);
    }

    // Visible at desktop bottom and unobscured -> one-click hide
    if let Ok(mut hidden) = state.hidden_by_user.lock() {
        *hidden = true;
    }
    let _ = win.set_always_on_top(false);
    emit_visibility(&app, false);
    win.hide().map_err(|e| e.to_string())?;
    crate::memory_optimizer::schedule_working_set_trim(250);
    crate::memory_optimizer::schedule_webview_suspend(app.clone(), 15);
    emit_elevation(&app, false, false);
    Ok(false)
}

#[tauri::command]
pub fn drop_workbench(
    app: AppHandle,
    state: State<'_, WorkbenchRuntimeState>,
) -> Result<(), String> {
    drop_workbench_inner(&app, &state)
}

pub fn summon_existing_workbench(app: &AppHandle) {
    let Some(win) = app.get_webview_window("main") else {
        return;
    };
    let state = app.state::<WorkbenchRuntimeState>();
    crate::memory_optimizer::resume_webview(&win);
    let obscured = is_main_obscured_by_other_window(app, &win);

    fit_main_to_work_area(&win);
    if let Ok(mut hidden) = state.hidden_by_user.lock() {
        *hidden = false;
    }
    if let Ok(mut restore) = state.restore_hide_after_elevate.lock() {
        *restore = false;
    }

    if obscured {
        if let Ok(mut elevated) = state.elevated.lock() {
            *elevated = true;
        }
        clear_desktop_owner(&win);
        let _ = win.show();
        set_main_bottom_locked(false);
    let _ = win.set_always_on_top(true);
        let _ = win.set_focus();
        emit_visibility(app, true);
        emit_elevation(app, true, false);
    } else {
        if let Ok(mut elevated) = state.elevated.lock() {
            *elevated = false;
        }
        shield_from_show_desktop(&win);
        let _ = win.show();
        let _ = win.set_always_on_top(false);
        send_window_to_bottom(&win);
        let _ = win.set_focus();
        emit_visibility(app, true);
        emit_elevation(app, false, false);
    }
}

fn ensure_orb_on_visible_monitor(orb: &WebviewWindow) {
    let (bw, bh) = enforce_orb_exact_size(orb);
    let Ok(pos) = orb.outer_position() else {
        return;
    };
    let cx = pos.x + bw / 2;
    let cy = pos.y + bh / 2;

    if let Ok(monitors) = orb.available_monitors() {
        let on_any = monitors.iter().any(|m| {
            let area = m.work_area();
            cx >= area.position.x - bw
                && cx <= area.position.x + area.size.width as i32 + bw
                && cy >= area.position.y
                && cy <= area.position.y + area.size.height as i32
        });
        if on_any {
            return;
        }
    }

    if let Some(m) = orb.primary_monitor().ok().flatten() {
        let area = m.work_area();
        let x = area.position.x + area.size.width as i32 - bw - 6;
        let y = area.position.y + (area.size.height as i32) / 2 - bh / 2;
        let _ = orb.set_position(PhysicalPosition::new(x, y));
    }
}

#[tauri::command]
pub fn set_floating_ball_visible(app: AppHandle, visible: bool) -> Result<(), String> {
    if let Some(orb) = app.get_webview_window("floating-ball") {
        if visible {
            ensure_orb_on_visible_monitor(&orb);
            let _ = orb.set_always_on_top(true);
            orb.show().map_err(|e| e.to_string())?;
        } else {
            orb.hide().map_err(|e| e.to_string())?;
            crate::memory_optimizer::schedule_working_set_trim(200);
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

    if let Ok(mut cfg) = crate::storage::load_config() {
        cfg.orb_x = Some(target_x);
        cfg.orb_y = Some(target_y);
        cfg.orb_side = Some(side.clone());
        let _ = crate::storage::save_config_to_disk(&cfg);
    }

    Ok(side)
}

#[tauri::command]
pub fn get_orb_drag_anchor(app: AppHandle) -> Result<(i32, i32, i32, i32), String> {
    let orb = app
        .get_webview_window("floating-ball")
        .ok_or_else(|| "Floating ball window not found".to_string())?;
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::{HWND, POINT, RECT};
        use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetWindowRect};
        let raw_hwnd = orb.hwnd().map_err(|e| e.to_string())?;
        let mut pt = POINT::default();
        let mut rect = RECT::default();
        unsafe {
            GetCursorPos(&mut pt).map_err(|e| e.to_string())?;
            GetWindowRect(HWND(raw_hwnd.0), &mut rect).map_err(|e| e.to_string())?;
        }
        return Ok((pt.x, pt.y, rect.left, rect.top));
    }
    #[cfg(not(windows))]
    {
        let _ = orb;
        Ok((0, 0, 0, 0))
    }
}

#[tauri::command]
pub fn move_orb_to_cursor(app: AppHandle, offset_x: i32, offset_y: i32) -> Result<(), String> {
    let orb = app
        .get_webview_window("floating-ball")
        .ok_or_else(|| "Floating ball window not found".to_string())?;
    ORB_ANIM_GEN.fetch_add(1, Ordering::Relaxed);
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::{HWND, POINT};
        use windows::Win32::UI::WindowsAndMessaging::{
            GetCursorPos, SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOSENDCHANGING,
        };
        let (px, _) = enforce_orb_exact_size(&orb);
        let raw_hwnd = orb.hwnd().map_err(|e| e.to_string())?;
        let mut pt = POINT::default();
        unsafe {
            GetCursorPos(&mut pt).map_err(|e| e.to_string())?;
            let _ = SetWindowPos(
                HWND(raw_hwnd.0),
                HWND_TOPMOST,
                pt.x - offset_x,
                pt.y - offset_y,
                px,
                px,
                SWP_NOACTIVATE | SWP_NOSENDCHANGING,
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (orb, offset_x, offset_y);
    }
    Ok(())
}

#[tauri::command]
pub fn set_orb_dock_state(
    app: AppHandle,
    tucked: bool,
    save_pos: bool,
) -> Result<String, String> {
    let orb = app
        .get_webview_window("floating-ball")
        .ok_or_else(|| "Floating ball window not found".to_string())?;
    let (bw, bh) = enforce_orb_exact_size(&orb);
    let pos = orb.outer_position().map_err(|e| e.to_string())?;
    let monitor = orb
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| orb.primary_monitor().ok().flatten())
        .ok_or_else(|| "No monitor found".to_string())?;

    let area = monitor.work_area();
    let area_left = area.position.x;
    let area_right = area.position.x + area.size.width as i32;
    let mid_x = area_left + (area.size.width as i32) / 2;
    let side = if pos.x + bw / 2 <= mid_x {
        "left".to_string()
    } else {
        "right".to_string()
    };

    let expanded_x = if side == "left" {
        area_left + 6
    } else {
        area_right - bw - 6
    };
    let target_x = if tucked {
        if side == "left" {
            area_left - (bw * 56 / 100)
        } else {
            area_right - (bw * 44 / 100)
        }
    } else {
        expanded_x
    };

    let min_y = area.position.y + 8;
    let max_y = (area.position.y + area.size.height as i32 - bh - 8).max(min_y);
    let target_y = pos.y.clamp(min_y, max_y);

    if save_pos {
        if let Ok(mut cfg) = crate::storage::load_config() {
            cfg.orb_x = Some(expanded_x);
            cfg.orb_y = Some(target_y);
            cfg.orb_side = Some(side.clone());
            let _ = crate::storage::save_config_to_disk(&cfg);
        }
    }

    let gen = ORB_ANIM_GEN.fetch_add(1, Ordering::Relaxed) + 1;
    let start_x = pos.x;
    let start_y = pos.y;

    #[cfg(windows)]
    {
        if let Ok(raw_hwnd) = orb.hwnd() {
            let hwnd_val = raw_hwnd.0 as isize;
            std::thread::spawn(move || {
                use windows::Win32::Foundation::HWND;
                use windows::Win32::UI::WindowsAndMessaging::{
                    SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOSENDCHANGING, SWP_NOSIZE,
                };
                let steps = 10;
                for i in 1..=steps {
                    if ORB_ANIM_GEN.load(Ordering::Relaxed) != gen {
                        return;
                    }
                    let t = i as f32 / steps as f32;
                    let ease = 1.0 - (1.0 - t).powi(3);
                    let cur_x = start_x + ((target_x - start_x) as f32 * ease).round() as i32;
                    let cur_y = start_y + ((target_y - start_y) as f32 * ease).round() as i32;
                    unsafe {
                        let _ = SetWindowPos(
                            HWND(hwnd_val as *mut core::ffi::c_void),
                            HWND_TOPMOST,
                            cur_x,
                            cur_y,
                            0,
                            0,
                            SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOSENDCHANGING,
                        );
                    }
                    std::thread::sleep(std::time::Duration::from_millis(14));
                }
            });
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (gen, start_x, start_y, target_x, target_y);
    }

    Ok(side)
}

#[tauri::command]
pub fn is_cursor_over_orb(app: AppHandle) -> Result<bool, String> {
    let orb = app
        .get_webview_window("floating-ball")
        .ok_or_else(|| "Floating ball window not found".to_string())?;
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::{HWND, POINT, RECT};
        use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetWindowRect};
        let raw_hwnd = orb.hwnd().map_err(|e| e.to_string())?;
        let mut pt = POINT::default();
        let mut rect = RECT::default();
        unsafe {
            if GetCursorPos(&mut pt).is_err() || GetWindowRect(HWND(raw_hwnd.0), &mut rect).is_err() {
                return Ok(false);
            }
        }
        let pad = 8;
        return Ok(pt.x >= rect.left - pad
            && pt.x <= rect.right + pad
            && pt.y >= rect.top - pad
            && pt.y <= rect.bottom + pad);
    }
    #[cfg(not(windows))]
    {
        let _ = orb;
        Ok(false)
    }
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub index: usize,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub is_primary: bool,
}

#[tauri::command]
pub fn list_monitors(app: AppHandle) -> Result<Vec<MonitorInfo>, String> {
    let win = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;
    let primary_name = win
        .primary_monitor()
        .ok()
        .flatten()
        .and_then(|m| m.name().map(|s| s.to_string()));
    let monitors = win.available_monitors().map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(monitors.len());
    for (idx, m) in monitors.into_iter().enumerate() {
        let name = m
            .name()
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("显示器 {}", idx + 1));
        let size = m.size();
        let is_primary = primary_name.as_deref() == Some(name.as_str()) || idx == 0;
        out.push(MonitorInfo {
            index: idx,
            name,
            width: size.width,
            height: size.height,
            is_primary,
        });
    }
    Ok(out)
}

#[tauri::command]
pub fn move_workbench_to_monitor(
    app: AppHandle,
    monitor_index: Option<usize>,
) -> Result<(), String> {
    let win = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;
    let target = if let Some(idx) = monitor_index {
        win.available_monitors()
            .ok()
            .and_then(|list| list.into_iter().nth(idx))
            .or_else(|| win.primary_monitor().ok().flatten())
    } else {
        win.primary_monitor().ok().flatten()
    };
    if let Some(m) = target {
        let area = m.work_area();
        let _ = win.set_position(area.position);
        let _ = win.set_size(area.size);
    }
    if let Ok(mut cfg) = crate::storage::load_config() {
        cfg.preferred_monitor_index = monitor_index;
        let _ = crate::storage::save_config_to_disk(&cfg);
    }
    Ok(())
}

#[tauri::command]
pub fn update_global_hotkey(
    app: AppHandle,
    enabled: bool,
    hotkey: String,
) -> Result<(), String> {
    apply_global_hotkey(&app, enabled, &hotkey)
}

#[cfg(windows)]
fn get_progman_hwnd() -> usize {
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
    unsafe { FindWindowW(w!("Progman"), None).map(|h| h.0 as usize).unwrap_or(0) }
}

#[cfg(windows)]
fn is_fullscreen_or_presentation_active() -> bool {
    use windows::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
    };
    unsafe {
        if let Ok(state) = SHQueryUserNotificationState() {
            return state == QUNS_RUNNING_D3D_FULL_SCREEN || state == QUNS_PRESENTATION_MODE;
        }
    }
    false
}

pub fn reset_window_positions(app: &AppHandle) {
    if let Ok(mut cfg) = crate::storage::load_config() {
        cfg.preferred_monitor_index = None;
        cfg.orb_x = None;
        cfg.orb_y = None;
        let _ = crate::storage::save_config_to_disk(&cfg);
    }
    if let Some(main_win) = app.get_webview_window("main") {
        if let Ok(Some(m)) = main_win.primary_monitor() {
            let area = m.work_area();
            let _ = main_win.set_position(area.position);
            let _ = main_win.set_size(area.size);
        }
        let _ = main_win.show();
        send_window_to_bottom(&main_win);
    }
    if let Some(orb) = app.get_webview_window("floating-ball") {
        let (bw, bh) = enforce_orb_exact_size(&orb);
        if let Ok(Some(m)) = orb.primary_monitor() {
            let area = m.work_area();
            let x = area.position.x + area.size.width as i32 - bw - 8;
            let y = area.position.y + (area.size.height as i32 - bh) / 2;
            let _ = orb.set_position(PhysicalPosition::new(x, y));
            let _ = orb.show();
        }
    }
}

pub fn start_desktop_guard(app: AppHandle) {
    #[cfg(windows)]
    std::thread::spawn(move || {
        use std::time::{Duration, SystemTime};
        let mut last_progman = get_progman_hwnd();
        let mut last_wall = SystemTime::now();
        let mut quiet_active = false;
        let mut orb_hidden_by_quiet = false;

        loop {
            std::thread::sleep(Duration::from_secs(3));
            let cfg = crate::storage::load_config().unwrap_or_default();

            let want_quiet = cfg.fullscreen_quiet_mode && is_fullscreen_or_presentation_active();
            if want_quiet != quiet_active {
                quiet_active = want_quiet;
                if quiet_active {
                    if let Some(orb) = app.get_webview_window("floating-ball") {
                        if orb.is_visible().unwrap_or(false) {
                            let _ = orb.hide();
                            orb_hidden_by_quiet = true;
                        }
                    }
                    let _ = app.emit("stellar://quiet-mode-changed", true);
                } else {
                    if orb_hidden_by_quiet && cfg.floating_ball_enabled {
                        if let Some(orb) = app.get_webview_window("floating-ball") {
                            let _ = orb.show();
                            let _ = enforce_orb_exact_size(&orb);
                        }
                    }
                    orb_hidden_by_quiet = false;
                    let _ = app.emit("stellar://quiet-mode-changed", false);
                }
            }

            let cur_progman = get_progman_hwnd();
            let now_wall = SystemTime::now();
            let elapsed_wall = now_wall.duration_since(last_wall).unwrap_or(Duration::from_secs(3));
            last_wall = now_wall;

            let explorer_restarted = cur_progman != 0 && last_progman != 0 && cur_progman != last_progman;
            let woke_from_sleep = elapsed_wall > Duration::from_secs(15);
            if cur_progman != 0 {
                last_progman = cur_progman;
            }

            if explorer_restarted || woke_from_sleep {
                let _ = heal_window_bounds(app.clone());
                if let Some(main_win) = app.get_webview_window("main") {
                    let is_elevated = app
                        .state::<WorkbenchRuntimeState>()
                        .elevated
                        .lock()
                        .map(|g| *g)
                        .unwrap_or(false);
                    if main_win.is_visible().unwrap_or(false) && !is_elevated {
                        shield_from_show_desktop(&main_win);
                        send_window_to_bottom(&main_win);
                    }
                }
                if cfg.hide_native_icons_on_start {
                    crate::desktop_visibility::hide_native_desktop_icons_if_visible();
                }
            }
        }
    });
    #[cfg(not(windows))]
    let _ = app;
}

#[cfg(test)]
mod tests {
    use super::rect_overlap_ratio;

    #[test]
    fn test_rect_overlap_ratio_cases() {
        let main = (0, 0, 1920, 1080);
        // No overlap (secondary monitor)
        assert_eq!(rect_overlap_ratio(main, (1920, 0, 3840, 1080)), 0.0);
        // Small floating window (< 15%)
        assert!(rect_overlap_ratio(main, (100, 100, 400, 300)) < 0.15);
        // Large foreground app (>= 15%)
        assert!(rect_overlap_ratio(main, (100, 100, 1200, 900)) >= 0.15);
    }
}

#[tauri::command]
pub fn heal_window_bounds(app: AppHandle) -> Result<(), String> {
    let cfg = crate::storage::load_config().unwrap_or_default();
    if let Some(main_win) = app.get_webview_window("main") {
        let target = if let Some(idx) = cfg.preferred_monitor_index {
            main_win
                .available_monitors()
                .ok()
                .and_then(|list| list.into_iter().nth(idx))
                .or_else(|| main_win.primary_monitor().ok().flatten())
        } else {
            main_win.primary_monitor().ok().flatten()
        };
        if let Some(m) = target {
            let area = m.work_area();
            let _ = main_win.set_position(area.position);
            let _ = main_win.set_size(area.size);
        }
    }

    if let Some(orb) = app.get_webview_window("floating-ball") {
        let (bw, bh) = enforce_orb_exact_size(&orb);
        if let Some(monitor) = orb
            .current_monitor()
            .ok()
            .flatten()
            .or_else(|| orb.primary_monitor().ok().flatten())
        {
            let area = monitor.work_area();
            if let Ok(pos) = orb.outer_position() {
                let min_x = area.position.x - (bw * 56 / 100);
                let max_x = area.position.x + area.size.width as i32 - (bw * 44 / 100);
                let min_y = area.position.y + 8;
                let max_y = (area.position.y + area.size.height as i32 - bh - 8).max(min_y);
                let clamped_x = pos.x.clamp(min_x, max_x.max(min_x));
                let clamped_y = pos.y.clamp(min_y, max_y);
                if clamped_x != pos.x || clamped_y != pos.y {
                    let _ = orb.set_position(PhysicalPosition::new(clamped_x, clamped_y));
                }
            }
        }
    }
    Ok(())
}
