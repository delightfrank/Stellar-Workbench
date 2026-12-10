use serde::Serialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalWindowInfo {
    pub hwnd: usize,
    pub title: String,
    pub is_topmost: bool,
    pub is_minimized: bool,
    pub pid: u32,
}

#[tauri::command]
pub fn list_external_windows(app: AppHandle) -> Vec<ExternalWindowInfo> {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
        use windows::Win32::UI::WindowsAndMessaging::{
            EnumWindows, GetClassNameW, GetWindowLongW, GetWindowRect, GetWindowTextW,
            GetWindowThreadProcessId, IsIconic, IsWindowVisible, GWL_EXSTYLE, WS_EX_TOPMOST,
            WS_EX_TOOLWINDOW,
        };

        let self_pid = std::process::id();
        let main_hwnd = app
            .get_webview_window("main")
            .and_then(|w| w.hwnd().ok())
            .map(|h| h.0 as usize)
            .unwrap_or(0);

        struct Ctx {
            self_pid: u32,
            main_hwnd: usize,
            items: Vec<ExternalWindowInfo>,
        }

        unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
            let ctx = &mut *(lparam.0 as *mut Ctx);
            if hwnd.0 as usize == ctx.main_hwnd || !IsWindowVisible(hwnd).as_bool() {
                return BOOL(1);
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid == ctx.self_pid {
                return BOOL(1);
            }
            let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
            if (ex_style & WS_EX_TOOLWINDOW.0) != 0 {
                return BOOL(1);
            }
            let mut title_buf = [0u16; 256];
            let title_len = GetWindowTextW(hwnd, &mut title_buf);
            if title_len <= 0 {
                return BOOL(1);
            }
            let title = String::from_utf16_lossy(&title_buf[..title_len as usize]);
            let mut cls_buf = [0u16; 64];
            let cls_len = GetClassNameW(hwnd, &mut cls_buf);
            if cls_len > 0 {
                let cls = String::from_utf16_lossy(&cls_buf[..cls_len as usize]);
                if matches!(
                    cls.as_str(),
                    "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Windows.UI.Core.CoreWindow"
                ) {
                    return BOOL(1);
                }
            }
            let is_minimized = IsIconic(hwnd).as_bool();
            if !is_minimized {
                let mut rect = RECT::default();
                if GetWindowRect(hwnd, &mut rect).is_ok() {
                    if (rect.right - rect.left) < 160 || (rect.bottom - rect.top) < 100 {
                        return BOOL(1);
                    }
                }
            }
            ctx.items.push(ExternalWindowInfo {
                hwnd: hwnd.0 as usize,
                title,
                is_topmost: (ex_style & WS_EX_TOPMOST.0) != 0,
                is_minimized,
                pid,
            });
            BOOL(1)
        }

        let mut ctx = Ctx {
            self_pid,
            main_hwnd,
            items: Vec::new(),
        };
        unsafe {
            let _ = EnumWindows(Some(enum_proc), LPARAM(&mut ctx as *mut Ctx as isize));
        }
        ctx.items
    }

    #[cfg(not(windows))]
    {
        let _ = app;
        Vec::new()
    }
}

#[tauri::command]
pub fn control_external_window(
    app: AppHandle,
    hwnd: usize,
    action: String,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::Graphics::Gdi::{
            GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
        };
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowLongW, SetForegroundWindow, SetWindowPos, ShowWindow, GWL_EXSTYLE,
            HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_MAXIMIZE,
            SW_MINIMIZE, SW_RESTORE, WS_EX_TOPMOST,
        };

        let target = HWND(hwnd as *mut core::ffi::c_void);
        unsafe {
            match action.as_str() {
                "toggle_topmost" => {
                    let ex = GetWindowLongW(target, GWL_EXSTYLE) as u32;
                    let is_top = (ex & WS_EX_TOPMOST.0) != 0;
                    let insert_after = if is_top { HWND_NOTOPMOST } else { HWND_TOPMOST };
                    SetWindowPos(
                        target,
                        insert_after,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    )
                    .map_err(|e| e.to_string())?;
                }
                "snap_left" | "snap_right" => {
                    let _ = ShowWindow(target, SW_RESTORE);
                    let hmon = MonitorFromWindow(target, MONITOR_DEFAULTTONEAREST);
                    let mut mi = MONITORINFO {
                        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                        ..Default::default()
                    };
                    if GetMonitorInfoW(hmon, &mut mi).as_bool() {
                        let wa = mi.rcWork;
                        let total_w = wa.right - wa.left;
                        let total_h = wa.bottom - wa.top;
                        let half_w = total_w / 2;
                        let x = if action == "snap_left" {
                            wa.left
                        } else {
                            wa.left + half_w
                        };
                        SetWindowPos(target, None, x, wa.top, half_w, total_h, SWP_NOACTIVATE)
                            .map_err(|e| e.to_string())?;
                        let _ = SetForegroundWindow(target);
                    }
                }
                "maximize" => {
                    let _ = ShowWindow(target, SW_MAXIMIZE);
                    let _ = SetForegroundWindow(target);
                }
                "focus_only" => {
                    for win in list_external_windows(app) {
                        if win.hwnd != hwnd && !win.is_minimized {
                            let other = HWND(win.hwnd as *mut core::ffi::c_void);
                            let _ = ShowWindow(other, SW_MINIMIZE);
                        }
                    }
                    let _ = ShowWindow(target, SW_RESTORE);
                    let _ = SetForegroundWindow(target);
                }
                _ => return Err(format!("Unsupported window action: {action}")),
            }
        }
        Ok(())
    }

    #[cfg(not(windows))]
    {
        let _ = (app, hwnd, action);
        Ok(())
    }
}
