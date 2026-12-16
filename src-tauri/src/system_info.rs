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
