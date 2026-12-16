use serde::Serialize;
use std::sync::Mutex;
use tauri::State;

#[derive(Default)]
pub struct CpuSnapshotState {
    prev: Mutex<Option<(u64, u64, u64)>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskMetric {
    pub drive: String,
    pub free_gb: f32,
    pub total_gb: f32,
    pub used_percent: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemMetrics {
    pub cpu_percent: f32,
    pub mem_used_gb: f32,
    pub mem_total_gb: f32,
    pub mem_percent: u32,
    pub disks: Vec<DiskMetric>,
}

#[cfg(windows)]
fn filetime_to_u64(ft: windows::Win32::Foundation::FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

#[tauri::command]
pub fn get_system_metrics(state: State<'_, CpuSnapshotState>) -> SystemMetrics {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::FILETIME;
        use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
        use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        use windows::Win32::System::Threading::GetSystemTimes;

        let mut cpu_percent = 0.0f32;
        let mut idle_ft = FILETIME::default();
        let mut kernel_ft = FILETIME::default();
        let mut user_ft = FILETIME::default();

        if unsafe {
            GetSystemTimes(
                Some(&mut idle_ft),
                Some(&mut kernel_ft),
                Some(&mut user_ft),
            )
        }
        .is_ok()
        {
            let idle = filetime_to_u64(idle_ft);
            let kernel = filetime_to_u64(kernel_ft);
            let user = filetime_to_u64(user_ft);
            if let Ok(mut guard) = state.prev.lock() {
                if let Some((p_idle, p_kernel, p_user)) = *guard {
                    let d_idle = idle.saturating_sub(p_idle);
                    let d_total =
                        kernel.saturating_sub(p_kernel) + user.saturating_sub(p_user);
                    if d_total > 0 {
                        let busy = d_total.saturating_sub(d_idle);
                        cpu_percent = ((busy as f64 / d_total as f64) * 100.0)
                            .clamp(0.0, 100.0) as f32;
                    }
                }
                *guard = Some((idle, kernel, user));
            }
        }

        let mut mem_status = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        let (mut mem_used_gb, mut mem_total_gb, mut mem_percent) = (0.0f32, 0.0f32, 0u32);
        if unsafe { GlobalMemoryStatusEx(&mut mem_status) }.is_ok() {
            let total = mem_status.ullTotalPhys as f64;
            let avail = mem_status.ullAvailPhys as f64;
            let gb = 1024.0 * 1024.0 * 1024.0;
            mem_total_gb = (total / gb) as f32;
            mem_used_gb = ((total - avail) / gb) as f32;
            mem_percent = mem_status.dwMemoryLoad;
        }

        let mut drives = vec!["C:\\".to_string()];
        if let Ok(exe) = std::env::current_exe() {
            if let Some(s) = exe.to_str() {
                if s.len() >= 3 && s.as_bytes()[1] == b':' {
                    let drv = format!("{}:\\", &s[..1].to_ascii_uppercase());
                    if !drives.contains(&drv) {
                        drives.push(drv);
                    }
                }
            }
        }

        let mut disks = Vec::new();
        for drv in drives {
            let wide: Vec<u16> = std::ffi::OsStr::new(&drv)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let mut free_avail = 0u64;
            let mut total_bytes = 0u64;
            if unsafe {
                GetDiskFreeSpaceExW(
                    PCWSTR(wide.as_ptr()),
                    Some(&mut free_avail),
                    Some(&mut total_bytes),
                    None,
                )
            }
            .is_ok()
                && total_bytes > 0
            {
                let gb = 1024.0 * 1024.0 * 1024.0;
                let total_gb = (total_bytes as f64 / gb) as f32;
                let free_gb = (free_avail as f64 / gb) as f32;
                let used_percent =
                    (((total_bytes - free_avail) as f64 / total_bytes as f64) * 100.0).round()
                        as u32;
                disks.push(DiskMetric {
                    drive: drv.trim_end_matches('\\').to_string(),
                    free_gb,
                    total_gb,
                    used_percent,
                });
            }
        }

        SystemMetrics {
            cpu_percent,
            mem_used_gb,
            mem_total_gb,
            mem_percent,
            disks,
        }
    }

    #[cfg(not(windows))]
    {
        let _ = state;
        SystemMetrics {
            cpu_percent: 0.0,
            mem_used_gb: 0.0,
            mem_total_gb: 0.0,
            mem_percent: 0,
            disks: Vec::new(),
        }
    }
}

#[tauri::command]
pub fn read_clipboard_text() -> Option<(u32, String)> {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::HGLOBAL;
        use windows::Win32::System::DataExchange::{
            CloseClipboard, GetClipboardData, GetClipboardSequenceNumber, OpenClipboard,
        };
        use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};

        const CF_UNICODETEXT: u32 = 13;
        let seq = unsafe { GetClipboardSequenceNumber() };

        unsafe {
            if OpenClipboard(None).is_err() {
                return None;
            }
            let result = (|| {
                let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
                let hglobal = HGLOBAL(handle.0);
                let ptr = GlobalLock(hglobal) as *const u16;
                if ptr.is_null() {
                    return None;
                }
                let mut len = 0usize;
                while len < 4096 && *ptr.add(len) != 0 {
                    len += 1;
                }
                let slice = std::slice::from_raw_parts(ptr, len);
                let text = String::from_utf16_lossy(slice);
                let _ = GlobalUnlock(hglobal);
                if text.trim().is_empty() {
                    None
                } else {
                    Some((seq, text))
                }
            })();
            let _ = CloseClipboard();
            result
        }
    }

    #[cfg(not(windows))]
    {
        None
    }
}

#[tauri::command]
pub fn write_clipboard_text(text: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::System::DataExchange::{
            CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
        };
        use windows::Win32::System::Memory::{
            GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE,
        };

        const CF_UNICODETEXT: u32 = 13;
        let wide: Vec<u16> = std::ffi::OsStr::new(&text)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let byte_len = wide.len() * 2;

        unsafe {
            let hmem = GlobalAlloc(GMEM_MOVEABLE, byte_len)
                .map_err(|e| format!("GlobalAlloc failed: {e}"))?;
            let ptr = GlobalLock(hmem) as *mut u16;
            if ptr.is_null() {
                return Err("GlobalLock failed".to_string());
            }
            std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
            let _ = GlobalUnlock(hmem);

            OpenClipboard(None).map_err(|e| format!("OpenClipboard failed: {e}"))?;
            let _ = EmptyClipboard();
            let set_res = SetClipboardData(CF_UNICODETEXT, HANDLE(hmem.0));
            let _ = CloseClipboard();
            set_res.map_err(|e| format!("SetClipboardData failed: {e}"))?;
        }
        Ok(())
    }

    #[cfg(not(windows))]
    {
        let _ = text;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipboardImageData {
    pub seq: u32,
    pub file_path: String,
    pub thumb_data_url: String,
}

#[cfg(windows)]
fn read_clipboard_image_win() -> Option<ClipboardImageData> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    use windows::Win32::System::DataExchange::{
        GetClipboardSequenceNumber, IsClipboardFormatAvailable,
    };

    const CF_DIB: u32 = 8;
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let (has_img, seq) = unsafe {
        (
            IsClipboardFormatAvailable(CF_DIB).is_ok(),
            GetClipboardSequenceNumber(),
        )
    };
    if !has_img {
        return None;
    }

    let (data_dir, _) = crate::storage::ensure_data_dirs().ok()?;
    let clip_dir = data_dir.join("clip-images");
    let _ = std::fs::create_dir_all(&clip_dir);
    let out_png = clip_dir.join(format!("clip-{seq}.png"));

    // Prune oldest images beyond 20 files
    if let Ok(entries) = std::fs::read_dir(&clip_dir) {
        let mut files: Vec<_> = entries
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "png"))
            .collect();
        if files.len() > 20 {
            files.sort_by_key(|e| {
                e.metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
            });
            for old in files.iter().take(files.len() - 20) {
                let _ = std::fs::remove_file(old.path());
            }
        }
    }

    let script = r#"
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
$img = [System.Windows.Forms.Clipboard]::GetImage()
if ($null -eq $img) { exit 0 }
$dest = $env:SW_CLIP_OUT
if (-not (Test-Path $dest)) {
  $img.Save($dest, [System.Drawing.Imaging.ImageFormat]::Png)
}
$maxW = 240
$w = $img.Width
$h = $img.Height
if ($w -gt $maxW) {
  $nh = [int][Math]::Max(1, [Math]::Round($h * ($maxW / [double]$w)))
  $nw = $maxW
} else {
  $nw = $w; $nh = $h
}
$thumb = New-Object System.Drawing.Bitmap($nw, $nh)
$g = [System.Drawing.Graphics]::FromImage($thumb)
$g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
$g.DrawImage($img, 0, 0, $nw, $nh)
$ms = New-Object System.IO.MemoryStream
$thumb.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
$b64 = [Convert]::ToBase64String($ms.ToArray())
$ms.Dispose(); $g.Dispose(); $thumb.Dispose(); $img.Dispose()
Write-Output ("data:image/png;base64," + $b64)
"#;

    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-STA", "-Command", script])
        .env("SW_CLIP_OUT", &out_png)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let thumb_data_url = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if !thumb_data_url.starts_with("data:image/png;base64,") || !out_png.exists() {
        return None;
    }
    Some(ClipboardImageData {
        seq,
        file_path: out_png.to_string_lossy().to_string(),
        thumb_data_url,
    })
}

#[tauri::command]
pub async fn read_clipboard_image() -> Option<ClipboardImageData> {
    #[cfg(windows)]
    {
        tauri::async_runtime::spawn_blocking(read_clipboard_image_win)
            .await
            .ok()
            .flatten()
    }

    #[cfg(not(windows))]
    {
        None
    }
}

#[tauri::command]
pub async fn write_clipboard_image(file_path: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;

        const CREATE_NO_WINDOW: u32 = 0x08000000;
        if !std::path::Path::new(&file_path).exists() {
            return Err("缓存图片文件不存在".to_string());
        }
        tauri::async_runtime::spawn_blocking(move || {
            let script = r#"
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
$img = [System.Drawing.Image]::FromFile($env:SW_CLIP_IMG)
[System.Windows.Forms.Clipboard]::SetImage($img)
$img.Dispose()
"#;
            let status = Command::new("powershell.exe")
                .args(["-NoProfile", "-NonInteractive", "-STA", "-Command", script])
                .env("SW_CLIP_IMG", &file_path)
                .creation_flags(CREATE_NO_WINDOW)
                .status()
                .map_err(|e| format!("回填剪贴板图片失败: {e}"))?;
            if !status.success() {
                return Err("写入剪贴板图片失败".to_string());
            }
            Ok(())
        })
        .await
        .map_err(|e| format!("任务异常: {e}"))?
    }

    #[cfg(not(windows))]
    {
        let _ = file_path;
        Err("仅支持 Windows".to_string())
    }
}

pub fn detect_process_elevated() -> bool {
    #[cfg(windows)]
    {
        use core::ffi::c_void;
        use windows::Win32::Foundation::{CloseHandle, HANDLE};
        use windows::Win32::Security::{
            GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
        };
        use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

        unsafe {
            let mut token = HANDLE::default();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
                return false;
            }
            let mut elevation = TOKEN_ELEVATION::default();
            let mut ret_len = 0u32;
            let ok = GetTokenInformation(
                token,
                TokenElevation,
                Some(&mut elevation as *mut _ as *mut c_void),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut ret_len,
            )
            .is_ok();
            let _ = CloseHandle(token);
            ok && elevation.TokenIsElevated != 0
        }
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[tauri::command]
pub fn is_process_elevated() -> bool {
    detect_process_elevated()
}

#[tauri::command]
pub fn relaunch_non_elevated(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;

    let exe = std::env::current_exe().map_err(|e| format!("获取程序路径失败: {e}"))?;
    // Release the single-instance mutex before spawning the medium-IL child so it never collides
    // with the elevated process's high-IL ACL on the named mutex/event.
    app.state::<crate::single_instance::SingleInstanceGuard>()
        .release_for_relaunch();

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let mut launched = false;
        unsafe {
            use std::os::windows::ffi::OsStrExt;
            use windows::core::{PCWSTR, PWSTR};
            use windows::Win32::Foundation::{CloseHandle, HANDLE};
            use windows::Win32::Security::{
                DuplicateTokenEx, SecurityImpersonation, TokenPrimary, TOKEN_ADJUST_DEFAULT,
                TOKEN_ADJUST_SESSIONID, TOKEN_ASSIGN_PRIMARY, TOKEN_DUPLICATE, TOKEN_QUERY,
            };
            use windows::Win32::System::Threading::{
                OpenProcess, OpenProcessToken, PROCESS_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION,
                STARTUPINFOW,
            };
            use windows::Win32::UI::WindowsAndMessaging::{GetShellWindow, GetWindowThreadProcessId};

            #[link(name = "advapi32")]
            extern "system" {
                fn CreateProcessWithTokenW(
                    hToken: HANDLE,
                    dwLogonFlags: u32,
                    lpApplicationName: PCWSTR,
                    lpCommandLine: PWSTR,
                    dwCreationFlags: u32,
                    lpEnvironment: *const core::ffi::c_void,
                    lpCurrentDirectory: PCWSTR,
                    lpStartupInfo: *const STARTUPINFOW,
                    lpProcessInformation: *mut PROCESS_INFORMATION,
                ) -> windows::Win32::Foundation::BOOL;
            }

            let shell_hwnd = GetShellWindow();
            if !shell_hwnd.0.is_null() {
                let mut shell_pid = 0u32;
                GetWindowThreadProcessId(shell_hwnd, Some(&mut shell_pid));
                if shell_pid != 0 {
                    if let Ok(proc_handle) =
                        OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, shell_pid)
                    {
                        let mut shell_token = HANDLE::default();
                        if OpenProcessToken(
                            proc_handle,
                            TOKEN_DUPLICATE | TOKEN_QUERY,
                            &mut shell_token,
                        )
                        .is_ok()
                        {
                            let mut primary_token = HANDLE::default();
                            if DuplicateTokenEx(
                                shell_token,
                                TOKEN_ASSIGN_PRIMARY
                                    | TOKEN_DUPLICATE
                                    | TOKEN_QUERY
                                    | TOKEN_ADJUST_DEFAULT
                                    | TOKEN_ADJUST_SESSIONID,
                                None,
                                SecurityImpersonation,
                                TokenPrimary,
                                &mut primary_token,
                            )
                            .is_ok()
                            {
                                let app_wide: Vec<u16> = exe
                                    .as_os_str()
                                    .encode_wide()
                                    .chain(std::iter::once(0))
                                    .collect();
                                let cmd_str = format!("\"{}\" --replace", exe.to_string_lossy());
                                let mut cmd_wide: Vec<u16> = std::ffi::OsStr::new(&cmd_str)
                                    .encode_wide()
                                    .chain(std::iter::once(0))
                                    .collect();
                                let dir_wide: Vec<u16> = exe
                                    .parent()
                                    .map(|p| {
                                        p.as_os_str()
                                            .encode_wide()
                                            .chain(std::iter::once(0))
                                            .collect()
                                    })
                                    .unwrap_or_default();
                                let dir_ptr = if dir_wide.is_empty() {
                                    PCWSTR::null()
                                } else {
                                    PCWSTR(dir_wide.as_ptr())
                                };
                                let si = STARTUPINFOW {
                                    cb: std::mem::size_of::<STARTUPINFOW>() as u32,
                                    ..Default::default()
                                };
                                let mut pi = PROCESS_INFORMATION::default();
                                if CreateProcessWithTokenW(
                                    primary_token,
                                    0,
                                    PCWSTR(app_wide.as_ptr()),
                                    PWSTR(cmd_wide.as_mut_ptr()),
                                    0,
                                    core::ptr::null(),
                                    dir_ptr,
                                    &si,
                                    &mut pi,
                                )
                                .as_bool()
                                {
                                    launched = true;
                                    let _ = CloseHandle(pi.hThread);
                                    let _ = CloseHandle(pi.hProcess);
                                }
                                let _ = CloseHandle(primary_token);
                            }
                            let _ = CloseHandle(shell_token);
                        }
                        let _ = CloseHandle(proc_handle);
                    }
                }
            }
        }
        if !launched {
            let cmd_arg = format!("\"{}\" --replace", exe.to_string_lossy());
            if std::process::Command::new("runas.exe")
                .args(["/trustlevel:0x20000", &cmd_arg])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .is_ok()
            {
                launched = true;
            }
        }
        if !launched {
            std::process::Command::new("explorer.exe")
                .arg(&exe)
                .spawn()
                .map_err(|e| format!("降权启动失败: {e}"))?;
        }
    }
    #[cfg(not(windows))]
    {
        let _ = exe;
    }

    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(300));
        std::process::exit(0);
    });
    app.exit(0);
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SanitizedMonitor {
    pub index: usize,
    pub width: u32,
    pub height: u32,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticConfigSummary {
    pub schema_version: u32,
    pub theme_id: String,
    pub glass_opacity: u32,
    pub glass_blur: u32,
    pub card_radius: u32,
    pub card_shadow: u32,
    pub dock_shadow: u32,
    pub icon_size: String,
    pub font_scale: String,
    pub orb_style: String,
    pub floating_ball_enabled: bool,
    pub hotkey_enabled: bool,
    pub auto_start: bool,
    pub auto_route_enabled: bool,
    pub auto_route_rule_count: usize,
    pub show_clock: bool,
    pub show_dock: bool,
    pub ai_enabled: bool,
    pub has_privacy_pin: bool,
    pub preferred_monitor_index: Option<usize>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticWorkspaceSummary {
    pub schema_version: u32,
    pub workspace_count: usize,
    pub total_widgets: usize,
    pub total_mapped_folder_boxes: usize,
    pub total_tab_grouped_boxes: usize,
    pub total_topology_snapshots: usize,
    pub total_item_refs: usize,
    pub total_external_entries: usize,
    pub total_workflows: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticMemorySummary {
    pub mem_used_gb: f32,
    pub mem_total_gb: f32,
    pub mem_percent: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticBundle {
    pub app_version: String,
    pub exported_at_unix: u64,
    pub os: String,
    pub arch: String,
    pub is_portable: bool,
    pub is_elevated: bool,
    pub has_recent_crash_log: bool,
    pub monitors: Vec<SanitizedMonitor>,
    pub memory: DiagnosticMemorySummary,
    pub config_summary: DiagnosticConfigSummary,
    pub workspace_summary: DiagnosticWorkspaceSummary,
}

pub fn build_sanitized_diagnostic_bundle(
    cfg: &crate::storage::WorkbenchConfig,
    ws: &crate::storage::WorkspacesData,
    is_portable: bool,
    is_elevated: bool,
    monitors: Vec<SanitizedMonitor>,
    memory: DiagnosticMemorySummary,
) -> DiagnosticBundle {
    let exported_at_unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let total_widgets: usize = ws.workspaces.iter().map(|w| w.widgets.len()).sum();
    let total_mapped_folder_boxes: usize = ws
        .workspaces
        .iter()
        .flat_map(|w| w.widgets.iter())
        .filter(|b| b.mapped_folder_path.is_some())
        .count();
    let total_tab_grouped_boxes: usize = ws
        .workspaces
        .iter()
        .flat_map(|w| w.widgets.iter())
        .filter(|b| b.tab_group_id.is_some())
        .count();
    let total_topology_snapshots: usize = ws
        .workspaces
        .iter()
        .map(|w| w.topology_layouts.len())
        .sum();
    let total_item_refs: usize = ws
        .workspaces
        .iter()
        .flat_map(|w| w.widgets.iter())
        .map(|b| b.item_paths.len())
        .sum();

    let has_recent_crash_log = crate::storage::resolve_data_dir()
        .0
        .join("backups")
        .join("crash-last.log")
        .exists();

    DiagnosticBundle {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        exported_at_unix,
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        is_portable,
        is_elevated,
        has_recent_crash_log,
        monitors,
        memory,
        config_summary: DiagnosticConfigSummary {
            schema_version: cfg.schema_version,
            theme_id: cfg.theme_id.clone(),
            glass_opacity: cfg.glass_opacity,
            glass_blur: cfg.glass_blur,
            card_radius: cfg.card_radius,
            card_shadow: cfg.card_shadow,
            dock_shadow: cfg.dock_shadow,
            icon_size: cfg.icon_size.clone(),
            font_scale: cfg.font_scale.clone(),
            orb_style: cfg.orb_style.clone(),
            floating_ball_enabled: cfg.floating_ball_enabled,
            hotkey_enabled: cfg.hotkey_enabled,
            auto_start: cfg.auto_start,
            auto_route_enabled: cfg.auto_route_enabled,
            auto_route_rule_count: cfg.auto_route_rules.len(),
            show_clock: cfg.show_clock,
            show_dock: cfg.show_dock,
            ai_enabled: cfg.ai_enabled,
            has_privacy_pin: cfg.privacy_pin.as_ref().is_some_and(|p| !p.is_empty()),
            preferred_monitor_index: cfg.preferred_monitor_index,
        },
        workspace_summary: DiagnosticWorkspaceSummary {
            schema_version: ws.schema_version,
            workspace_count: ws.workspaces.len(),
            total_widgets,
            total_mapped_folder_boxes,
            total_tab_grouped_boxes,
            total_topology_snapshots,
            total_item_refs,
            total_external_entries: ws.external_entries.len(),
            total_workflows: ws.workflows.len(),
        },
    }
}

#[tauri::command]
pub fn export_diagnostic_bundle(
    app: tauri::AppHandle,
    state: State<'_, CpuSnapshotState>,
) -> Result<String, String> {
    let (data_dir, is_portable) = crate::storage::ensure_data_dirs()?;
    let cfg = crate::storage::load_config().unwrap_or_default();
    let ws = crate::storage::load_workspaces().unwrap_or_default();
    let is_elevated = detect_process_elevated();
    let metrics = get_system_metrics(state);
    let monitors = crate::window_manager::list_monitors(app.clone())
        .unwrap_or_default()
        .into_iter()
        .map(|m| SanitizedMonitor {
            index: m.index,
            width: m.width,
            height: m.height,
            is_primary: m.is_primary,
        })
        .collect();

    let bundle = build_sanitized_diagnostic_bundle(
        &cfg,
        &ws,
        is_portable,
        is_elevated,
        monitors,
        DiagnosticMemorySummary {
            mem_used_gb: metrics.mem_used_gb,
            mem_total_gb: metrics.mem_total_gb,
            mem_percent: metrics.mem_percent,
        },
    );

    let out_path = data_dir.join("backups").join(format!(
        "diagnostic-v{}-{}.json",
        bundle.app_version, bundle.exported_at_unix
    ));
    let json = serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())?;
    std::fs::write(&out_path, json).map_err(|e| format!("写入诊断包失败: {e}"))?;

    let out_str = out_path.to_string_lossy().to_string();
    let _ = crate::launcher::reveal_in_explorer(out_str.clone());
    Ok(out_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{WorkbenchConfig, WorkspacesData};

    #[test]
    fn diagnostic_bundle_strips_all_sensitive_fields() {
        let mut cfg = WorkbenchConfig::default();
        cfg.privacy_pin = Some("123456".to_string());
        cfg.search_dirs = vec!["C:\\Users\\SecretUser\\Desktop".to_string()];

        let mut ws = WorkspacesData::default();
        ws.item_aliases
            .insert("C:\\Secret\\app.exe".to_string(), "PrivateAlias".to_string());
        if let Some(page) = ws.workspaces.first_mut() {
            if let Some(widget) = page.widgets.first_mut() {
                widget.mapped_folder_path = Some("D:\\PrivateDocs".to_string());
                widget.item_paths.push("C:\\Users\\SecretUser\\note.txt".to_string());
            }
        }

        let bundle = build_sanitized_diagnostic_bundle(
            &cfg,
            &ws,
            false,
            true,
            vec![SanitizedMonitor {
                index: 0,
                width: 1920,
                height: 1080,
                is_primary: true,
            }],
            DiagnosticMemorySummary {
                mem_used_gb: 8.0,
                mem_total_gb: 16.0,
                mem_percent: 50,
            },
        );
        let json = serde_json::to_string(&bundle).expect("serialize diagnostic bundle");
        assert!(!json.contains("SecretUser"));
        assert!(!json.contains("PrivateDocs"));
        assert!(!json.contains("PrivateAlias"));
        assert!(!json.contains("123456"));
        assert!(json.contains("\"hasPrivacyPin\":true"));
        assert!(json.contains("\"isElevated\":true"));
    }

    #[test]
    fn classify_install_mode_handles_all_variants() {
        assert_eq!(classify_install_mode(true, false), "installed");
        assert_eq!(classify_install_mode(true, true), "installed");
        assert_eq!(classify_install_mode(false, true), "portable");
        assert_eq!(classify_install_mode(false, false), "standalone");
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallModeInfo {
    pub mode: String,
    pub exe_dir: String,
    pub data_dir: String,
    pub has_uninstaller: bool,
}

pub(crate) fn classify_install_mode(has_uninstaller: bool, has_portable_flag: bool) -> &'static str {
    if has_uninstaller {
        "installed"
    } else if has_portable_flag {
        "portable"
    } else {
        "standalone"
    }
}

#[tauri::command]
pub fn get_install_mode() -> InstallModeInfo {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    let has_uninstaller = exe_dir.join("uninstall.exe").exists();
    let has_portable_flag = exe_dir.join("portable.flag").exists();
    let mode = classify_install_mode(has_uninstaller, has_portable_flag).to_string();
    let (data_dir, _) = crate::storage::resolve_data_dir();
    InstallModeInfo {
        mode,
        exe_dir: exe_dir.to_string_lossy().to_string(),
        data_dir: data_dir.to_string_lossy().to_string(),
        has_uninstaller,
    }
}

#[tauri::command]
pub fn uninstall_workbench(app: tauri::AppHandle, delete_user_data: bool) -> Result<(), String> {
    use tauri::Manager;

    let _ = crate::autostart::set_autostart(false);
    crate::desktop_visibility::restore_native_desktop_icons_if_hidden();
    app.state::<crate::single_instance::SingleInstanceGuard>()
        .release_for_relaunch();

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;

        let info = get_install_mode();
        let exe_dir = std::path::PathBuf::from(&info.exe_dir);
        let data_dir = info.data_dir.clone();

        match info.mode.as_str() {
            "installed" => {
                let uninstaller = exe_dir.join("uninstall.exe");
                let _ = std::process::Command::new(&uninstaller)
                    .arg("/S")
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn();
                if delete_user_data && !data_dir.is_empty() {
                    let cmd = format!("ping -n 4 127.0.0.1 >nul & rmdir /s /q \"{data_dir}\"");
                    let _ = std::process::Command::new("cmd.exe")
                        .args(["/C", &cmd])
                        .creation_flags(CREATE_NO_WINDOW)
                        .spawn();
                }
            }
            "portable" => {
                let exe_path = exe_dir.join("stellar-workbench.exe");
                let flag_path = exe_dir.join("portable.flag");
                let guide_path = exe_dir.join("使用与卸载说明.txt");
                let mut parts = vec![
                    "ping -n 3 127.0.0.1 >nul".to_string(),
                    format!("del /f /q \"{}\"", exe_path.to_string_lossy()),
                    format!("del /f /q \"{}\"", flag_path.to_string_lossy()),
                    format!("del /f /q \"{}\"", guide_path.to_string_lossy()),
                ];
                if delete_user_data {
                    let portable_data = exe_dir.join("data");
                    parts.push(format!("rmdir /s /q \"{}\"", portable_data.to_string_lossy()));
                }
                parts.push(format!("rmdir \"{}\"", exe_dir.to_string_lossy()));
                let cmd = parts.join(" & ");
                let _ = std::process::Command::new("cmd.exe")
                    .args(["/C", &cmd])
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn();
            }
            _ => {
                if delete_user_data && !data_dir.is_empty() {
                    let cmd = format!("ping -n 3 127.0.0.1 >nul & rmdir /s /q \"{data_dir}\"");
                    let _ = std::process::Command::new("cmd.exe")
                        .args(["/C", &cmd])
                        .creation_flags(CREATE_NO_WINDOW)
                        .spawn();
                }
            }
        }
    }

    #[cfg(not(windows))]
    let _ = delete_user_data;

    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(300));
        std::process::exit(0);
    });
    app.exit(0);
    Ok(())
}
