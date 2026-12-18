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
        use std::os::windows::process::CommandExt;
        use windows::core::PCWSTR;
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let trimmed = path.trim();
        let lower = trimmed.to_ascii_lowercase();

        // UWP / shell:AppsFolder items must be launched via explorer.exe
        if lower.starts_with("shell:") {
            std::process::Command::new("explorer.exe")
                .arg(trimmed)
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .map_err(|e| format!("启动系统应用失败: {e}"))?;
            return Ok(());
        }

        // PowerShell scripts (.ps1) with Run as Admin: elevate powershell.exe -File "<path>"
        if admin && lower.ends_with(".ps1") {
            let verb = to_wide_null("runas");
            let ps_exe = to_wide_null("powershell.exe");
            let args = to_wide_null(&format!(
                "-NoProfile -ExecutionPolicy Bypass -File \"{}\"",
                trimmed.replace('"', "`\"")
            ));
            let res = unsafe {
                ShellExecuteW(
                    None,
                    PCWSTR(verb.as_ptr()),
                    PCWSTR(ps_exe.as_ptr()),
                    PCWSTR(args.as_ptr()),
                    PCWSTR::null(),
                    SW_SHOWNORMAL,
                )
            };
            if (res.0 as isize) <= 32 {
                return Err(format!("ShellExecuteW failed with code {}", res.0 as isize));
            }
            return Ok(());
        }

        let verb = if admin {
            to_wide_null("runas")
        } else {
            to_wide_null("open")
        };
        let target = to_wide_null(trimmed);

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
            // Fallback to explorer.exe for Store/UWP .lnk shortcuts in normal mode
            if !admin {
                if std::process::Command::new("explorer.exe")
                    .arg(trimmed)
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn()
                    .is_ok()
                {
                    return Ok(());
                }
            }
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

pub(crate) fn resolve_unique_dest_path(target_dir: &std::path::Path, file_name: &str) -> std::path::PathBuf {
    let direct = target_dir.join(file_name);
    if !direct.exists() {
        return direct;
    }
    let src_path = std::path::Path::new(file_name);
    let stem = src_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(file_name);
    let ext = src_path.extension().and_then(|s| s.to_str());

    for idx in 1..1000 {
        let candidate_name = match ext {
            Some(e) if !e.is_empty() => format!("{stem} ({idx}).{e}"),
            _ => format!("{stem} ({idx})"),
        };
        let candidate = target_dir.join(candidate_name);
        if !candidate.exists() {
            return candidate;
        }
    }
    target_dir.join(format!("{stem} (copy)"))
}

fn copy_path_recursively(src: &std::path::Path, dst: &std::path::Path) -> Result<(), String> {
    if src.is_dir() {
        std::fs::create_dir_all(dst).map_err(|e| format!("创建目录失败: {e}"))?;
        let entries = std::fs::read_dir(src).map_err(|e| format!("读取目录失败: {e}"))?;
        for entry in entries.flatten() {
            let child_src = entry.path();
            let child_dst = dst.join(entry.file_name());
            copy_path_recursively(&child_src, &child_dst)?;
        }
        Ok(())
    } else {
        std::fs::copy(src, dst)
            .map(|_| ())
            .map_err(|e| format!("复制文件失败: {e}"))
    }
}

#[tauri::command]
pub fn transfer_files_to_folder(
    source_paths: Vec<String>,
    target_dir: String,
    mode: String,
) -> Result<usize, String> {
    let target = std::path::PathBuf::from(&target_dir);
    if !target.is_dir() {
        return Err("目标映射目录不存在".to_string());
    }
    let mut count = 0usize;
    for raw in source_paths {
        let src = std::path::PathBuf::from(&raw);
        if !src.exists() {
            continue;
        }
        if src.parent() == Some(target.as_path()) || target.starts_with(&src) {
            continue;
        }
        let Some(name) = src.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let dest = resolve_unique_dest_path(&target, name);
        if mode == "move" {
            if std::fs::rename(&src, &dest).is_err() {
                copy_path_recursively(&src, &dest)?;
                if dest.exists() {
                    if src.is_dir() {
                        std::fs::remove_dir_all(&src).map_err(|e| format!("清理源目录失败: {e}"))?;
                    } else {
                        std::fs::remove_file(&src).map_err(|e| format!("清理源文件失败: {e}"))?;
                    }
                }
            }
        } else {
            copy_path_recursively(&src, &dest)?;
        }
        count += 1;
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::{resolve_unique_dest_path, transfer_files_to_folder};
    use std::fs;

    #[test]
    fn resolve_unique_dest_path_avoids_overwrite() {
        let base = std::env::temp_dir().join(format!("sw_xfer_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("dst")).unwrap();
        fs::write(base.join("dst").join("note.txt"), b"old").unwrap();

        let unique = resolve_unique_dest_path(&base.join("dst"), "note.txt");
        assert_eq!(unique.file_name().unwrap().to_string_lossy(), "note (1).txt");

        let src_file = base.join("note.txt");
        fs::write(&src_file, b"new").unwrap();
        let moved = transfer_files_to_folder(
            vec![src_file.to_string_lossy().to_string()],
            base.join("dst").to_string_lossy().to_string(),
            "copy".to_string(),
        )
        .unwrap();
        assert_eq!(moved, 1);
        assert_eq!(fs::read(base.join("dst").join("note.txt")).unwrap(), b"old");
        assert_eq!(fs::read(base.join("dst").join("note (1).txt")).unwrap(), b"new");

        let _ = fs::remove_dir_all(&base);
    }
}
