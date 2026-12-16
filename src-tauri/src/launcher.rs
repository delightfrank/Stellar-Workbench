use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

static LAST_LAUNCH: OnceLock<Mutex<HashMap<(String, bool), Instant>>> = OnceLock::new();

fn should_skip_duplicate_launch(path: &str, as_admin: bool) -> bool {
    let map = LAST_LAUNCH.get_or_init(|| Mutex::new(HashMap::new()));
    let key = (path.trim().to_lowercase(), as_admin);
    let now = Instant::now();
    if let Ok(mut guard) = map.lock() {
        if let Some(prev) = guard.get(&key) {
            if now.duration_since(*prev) < Duration::from_millis(800) {
                return true;
            }
        }
        guard.insert(key, now);
    }
    false
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

#[tauri::command]
pub fn launch_item(path: String, as_admin: Option<bool>) -> Result<(), String> {
    let admin = as_admin.unwrap_or(false);
    if should_skip_duplicate_launch(&path, admin) {
        return Ok(());
    }

    #[cfg(windows)]
    {
        use windows::core::PCWSTR;
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let verb = if admin {
            to_wide_null("runas")
        } else {
            to_wide_null("open")
        };
        let target = to_wide_null(&path);

        let res = unsafe {
            ShellExecuteW(
                None,
                PCWSTR(verb.as_ptr()),
                PCWSTR(target.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            )
        };

        if (res.0 as isize) <= 32 {
            return Err(format!("ShellExecuteW failed with code {}", res.0 as isize));
        }
        Ok(())
    }

    #[cfg(not(windows))]
    {
        let _ = (path, as_admin);
        Err("launch_item is only supported on Windows".to_string())
    }
}

#[tauri::command]
pub fn reveal_in_explorer(path: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer.exe")
            .arg(format!("/select,{}", path))
            .spawn();
        Ok(())
    }

    #[cfg(not(windows))]
    {
        let _ = path;
        Err("reveal_in_explorer is only supported on Windows".to_string())
    }
}

#[tauri::command]
pub fn run_system_action(action: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        match action.as_str() {
            "lock_screen" => {
                std::process::Command::new("rundll32.exe")
                    .args(["user32.dll,LockWorkStation"])
                    .spawn()
                    .map_err(|e| e.to_string())?;
            }
            "open_this_pc" => {
                std::process::Command::new("explorer.exe")
                    .arg("shell:MyComputerFolder")
                    .spawn()
                    .map_err(|e| e.to_string())?;
            }
            "open_recycle_bin" => {
                std::process::Command::new("explorer.exe")
                    .arg("shell:RecycleBinFolder")
                    .spawn()
                    .map_err(|e| e.to_string())?;
            }
            "task_manager" => {
                std::process::Command::new("taskmgr.exe")
                    .spawn()
                    .map_err(|e| e.to_string())?;
            }
            "system_settings" => {
                std::process::Command::new("cmd")
                    .args(["/C", "start", "", "ms-settings:"])
                    .spawn()
                    .map_err(|e| e.to_string())?;
            }
            "control_panel" => {
                std::process::Command::new("control.exe")
                    .spawn()
                    .map_err(|e| e.to_string())?;
            }
            _ => return Err(format!("Unsupported system action: {action}")),
        }
        Ok(())
    }

    #[cfg(not(windows))]
    {
        let _ = action;
        Ok(())
    }
}

#[tauri::command]
pub fn empty_recycle_bin() -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows::core::PCWSTR;
        use windows::Win32::UI::Shell::SHEmptyRecycleBinW;
        // Flags = 0: shows native Windows confirmation dialog + progress + sound
        let _ = unsafe { SHEmptyRecycleBinW(None, PCWSTR::null(), 0) };
        Ok(())
    }

    #[cfg(not(windows))]
    {
        Err("empty_recycle_bin is only supported on Windows".to_string())
    }
}

#[tauri::command]
pub fn move_to_recycle_bin(path: String) -> Result<(), String> {
    let trimmed = path.trim();
    if trimmed.is_empty()
        || trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
    {
        return Err("Only local files or folders can be moved to the Recycle Bin".to_string());
    }

    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows::core::PCWSTR;
        use windows::Win32::UI::Shell::{
            SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_SILENT, FO_DELETE,
            SHFILEOPSTRUCTW,
        };

        // SHFileOperationW requires double-null-terminated pFrom
        let wide: Vec<u16> = std::ffi::OsStr::new(trimmed)
            .encode_wide()
            .chain([0u16, 0u16])
            .collect();

        let mut op = SHFILEOPSTRUCTW {
            hwnd: Default::default(),
            wFunc: FO_DELETE,
            pFrom: PCWSTR(wide.as_ptr()),
            pTo: PCWSTR::null(),
            fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT).0 as u16,
            fAnyOperationsAborted: Default::default(),
            hNameMappings: std::ptr::null_mut(),
            lpszProgressTitle: PCWSTR::null(),
        };

        let code = unsafe { SHFileOperationW(&mut op) };
        if code != 0 || op.fAnyOperationsAborted.as_bool() {
            return Err(format!("SHFileOperationW failed with code {code}"));
        }
        Ok(())
    }

    #[cfg(not(windows))]
    {
        Err("move_to_recycle_bin is only supported on Windows".to_string())
    }
}
