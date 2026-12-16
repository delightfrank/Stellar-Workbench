#[cfg(windows)]
fn find_shell_def_view() -> Option<windows::Win32::Foundation::HWND> {
    use windows::core::w;
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, FindWindowExW, FindWindowW};

    unsafe {
        if let Ok(progman) = FindWindowW(w!("Progman"), None) {
            if let Ok(def_view) = FindWindowExW(progman, None, w!("SHELLDLL_DefView"), None) {
                if !def_view.0.is_null() {
                    return Some(def_view);
                }
            }
        }

        let mut found: HWND = HWND(std::ptr::null_mut());
        unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
            if let Ok(def_view) = FindWindowExW(hwnd, None, w!("SHELLDLL_DefView"), None) {
                if !def_view.0.is_null() {
                    let out = lparam.0 as *mut HWND;
                    *out = def_view;
                    return BOOL(0);
                }
            }
            BOOL(1)
        }

        let _ = EnumWindows(Some(enum_proc), LPARAM(&mut found as *mut HWND as isize));
        if found.0.is_null() {
            None
        } else {
            Some(found)
        }
    }
}

#[cfg(windows)]
pub fn is_native_desktop_icons_visible() -> Option<bool> {
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, IsWindowVisible};

    let def_view = find_shell_def_view()?;
    unsafe {
        let list_view = FindWindowExW(def_view, None, w!("SysListView32"), None).ok()?;
        Some(IsWindowVisible(list_view).as_bool())
    }
}

#[tauri::command]
pub fn toggle_native_desktop_icons() -> Result<bool, String> {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::{LPARAM, WPARAM};
        use windows::Win32::UI::WindowsAndMessaging::{SendMessageW, WM_COMMAND};

        let def_view =
            find_shell_def_view().ok_or_else(|| "Unable to locate SHELLDLL_DefView".to_string())?;
        unsafe {
            SendMessageW(def_view, WM_COMMAND, WPARAM(0x7402), LPARAM(0));
        }
        Ok(is_native_desktop_icons_visible().unwrap_or(true))
    }

    #[cfg(not(windows))]
    {
        Ok(true)
    }
}

pub fn restore_native_desktop_icons_if_hidden() {
    #[cfg(windows)]
    {
        if let Some(false) = is_native_desktop_icons_visible() {
            let _ = toggle_native_desktop_icons();
        }
    }
}

pub fn hide_native_desktop_icons_if_visible() {
    #[cfg(windows)]
    {
        if let Some(true) = is_native_desktop_icons_visible() {
            let _ = toggle_native_desktop_icons();
        }
    }
}
