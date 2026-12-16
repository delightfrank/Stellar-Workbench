use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopItem {
    pub path: String,
    pub name: String,
    #[serde(default)]
    pub extension: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub is_dir: bool,
    #[serde(default)]
    pub modified_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_data_url: Option<String>,
}

#[cfg(windows)]
struct ComGuard(bool);

#[cfg(windows)]
impl ComGuard {
    fn init() -> Self {
        use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
        unsafe {
            let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            Self(hr.is_ok())
        }
    }
}

#[cfg(windows)]
impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            use windows::Win32::System::Com::CoUninitialize;
            unsafe { CoUninitialize() };
        }
    }
}

#[cfg(windows)]
fn get_known_folder(folder_id: &windows::core::GUID) -> Option<PathBuf> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{SHGetKnownFolderPath, KF_FLAG_DEFAULT};

    unsafe {
        let raw = SHGetKnownFolderPath(folder_id, KF_FLAG_DEFAULT, None).ok()?;
        let path_str = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0 as *const core::ffi::c_void));
        path_str.map(PathBuf::from)
    }
}

fn desktop_folders() -> Vec<(&'static str, PathBuf)> {
    let mut folders = Vec::new();
    #[cfg(windows)]
    {
        use windows::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_PublicDesktop};
        if let Some(p) = get_known_folder(&FOLDERID_Desktop) {
            folders.push(("user_desktop", p));
        }
        if let Some(p) = get_known_folder(&FOLDERID_PublicDesktop) {
            folders.push(("public_desktop", p));
        }
    }
    #[cfg(not(windows))]
    {
        if let Some(p) = dirs::desktop_dir() {
            folders.push(("user_desktop", p));
        }
    }
    folders
}

pub fn desktop_folder_paths() -> Vec<PathBuf> {
    desktop_folders().into_iter().map(|(_, p)| p).collect()
}

/// Non-destructively cleans redundant shortcut suffixes from display names.
pub fn clean_display_name(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    let suffixes = [
        ".lnk",
        ".url",
        ".exe",
        " - 快捷方式",
        " - Shortcut",
        " (Simplified Chinese)",
        " - 简体中文",
        " (64-bit)",
        " (x64)",
    ];

    loop {
        let mut changed = false;
        let lower = s.to_ascii_lowercase();
        for suf in suffixes {
            let suf_lower = suf.to_ascii_lowercase();
            if lower.ends_with(&suf_lower) && s.len() > suf.len() {
                let cut = s.len() - suf.len();
                s.truncate(cut);
                s = s.trim_end().to_string();
                changed = true;
                break;
            }
        }
        if !changed {
            break;
        }
    }

    if s.is_empty() {
        raw.to_string()
    } else {
        s
    }
}

#[cfg(windows)]
fn is_hidden_or_system(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
    const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;
    let attrs = meta.file_attributes();
    (attrs & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM)) != 0
}

#[cfg(not(windows))]
fn is_hidden_or_system(_meta: &fs::Metadata) -> bool {
    false
}

#[cfg(windows)]
pub fn resolve_lnk_target_path(path: &Path) -> Option<String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::{Interface, PCWSTR};
    use windows::Win32::Storage::FileSystem::WIN32_FIND_DATAW;
    use windows::Win32::System::Com::{
        CoCreateInstance, IPersistFile, CLSCTX_INPROC_SERVER, STGM_READ,
    };
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink, SLGP_RAWPATH};

    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let link =
            CoCreateInstance::<_, IShellLinkW>(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let persist = link.cast::<IPersistFile>().ok()?;
        persist.Load(PCWSTR(wide.as_ptr()), STGM_READ).ok()?;

        let mut buf = [0u16; 520];
        let mut find_data = WIN32_FIND_DATAW::default();
        if link.GetPath(&mut buf, &mut find_data, 0).is_err() {
            link.GetPath(&mut buf, &mut find_data, SLGP_RAWPATH.0 as u32)
                .ok()?;
        }

        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let target = String::from_utf16_lossy(&buf[..len]);
        let trimmed = target.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    }
}

#[cfg(not(windows))]
pub fn resolve_lnk_target_path(_path: &Path) -> Option<String> {
    None
}

#[cfg(windows)]
pub fn resolve_lnk_target_dir(path: &Path) -> Option<PathBuf> {
    let target = resolve_lnk_target_path(path)?;
    let target_path = PathBuf::from(target);
    if target_path.is_dir() {
        Some(target_path)
    } else {
        None
    }
}

#[cfg(not(windows))]
pub fn resolve_lnk_target_dir(_path: &Path) -> Option<PathBuf> {
    None
}

pub fn resolve_url_target(path: &Path) -> Option<String> {
    use std::io::Read;
    let mut file = fs::File::open(path).ok()?;
    let mut buf = [0u8; 4096];
    let n = file.read(&mut buf).ok()?;
    let text = String::from_utf8_lossy(&buf[..n]);
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.len() >= 4 && trimmed[..4].eq_ignore_ascii_case("url=") {
            let val = trimmed[4..].trim();
            if !val.is_empty() {
                return Some(val.to_string());
            }
        }
    }
    None
}

fn resolve_item_target(path: &Path, extension: &str) -> Option<String> {
    if extension.eq_ignore_ascii_case("lnk") {
        resolve_lnk_target_path(path)
    } else if extension.eq_ignore_ascii_case("url") {
        resolve_url_target(path)
    } else {
        None
    }
}

fn is_lnk_pointing_to_dir(path: &Path) -> bool {
    resolve_lnk_target_dir(path).is_some()
}

fn collect_dir_entries(dir: &Path, source: &str, out: &mut Vec<DesktopItem>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let Some(file_name_os) = path.file_name() else {
            continue;
        };
        let file_name = file_name_os.to_string_lossy().to_string();

        // Filter system metadata, hidden dotfiles, and Office/SolidWorks ~$ temporary lock files
        if file_name.eq_ignore_ascii_case("desktop.ini")
            || file_name.eq_ignore_ascii_case("thumbs.db")
            || file_name.starts_with('.')
            || file_name.starts_with("~$")
        {
            continue;
        }

        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if is_hidden_or_system(&meta) {
            continue;
        }

        let mut is_dir = meta.is_dir();
        let extension = if is_dir {
            String::new()
        } else {
            path.extension()
                .map(|e| e.to_string_lossy().to_string())
                .unwrap_or_default()
        };

        if !is_dir && extension.eq_ignore_ascii_case("lnk") && is_lnk_pointing_to_dir(&path) {
            is_dir = true;
        }

        let display_name = if extension.eq_ignore_ascii_case("lnk")
            || extension.eq_ignore_ascii_case("url")
            || extension.eq_ignore_ascii_case("exe")
        {
            clean_display_name(&file_name)
        } else {
            file_name
        };

        let modified_ms = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);

        let target_path = resolve_item_target(&path, &extension);

        out.push(DesktopItem {
            path: path.to_string_lossy().to_string(),
            name: display_name,
            extension,
            source: source.to_string(),
            is_dir,
            modified_ms,
            target_path,
            icon_data_url: None,
        });
    }
}

#[tauri::command]
pub fn scan_desktop_items() -> Vec<DesktopItem> {
    #[cfg(windows)]
    let _com = ComGuard::init();

    let mut items = Vec::new();
    for (source, dir) in desktop_folders() {
        collect_dir_entries(&dir, source, &mut items);
    }
    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    items
}

#[tauri::command]
pub fn inspect_external_paths(paths: Vec<String>) -> Vec<DesktopItem> {
    #[cfg(windows)]
    let _com = ComGuard::init();

    let mut out = Vec::new();
    for raw in paths {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let path = PathBuf::from(trimmed);
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        let mut is_dir = meta.is_dir();
        let file_name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| trimmed.to_string());
        let extension = if is_dir {
            String::new()
        } else {
            path.extension()
                .map(|e| e.to_string_lossy().to_string())
                .unwrap_or_default()
        };
        if !is_dir && extension.eq_ignore_ascii_case("lnk") && is_lnk_pointing_to_dir(&path) {
            is_dir = true;
        }
        let display_name = if extension.eq_ignore_ascii_case("lnk")
            || extension.eq_ignore_ascii_case("url")
            || extension.eq_ignore_ascii_case("exe")
        {
            clean_display_name(&file_name)
        } else {
            file_name
        };
        let modified_ms = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);

        let target_path = resolve_item_target(&path, &extension);

        out.push(DesktopItem {
            path: path.to_string_lossy().to_string(),
            name: display_name,
            extension,
            source: "external_ref".to_string(),
            is_dir,
            modified_ms,
            target_path,
            icon_data_url: None,
        });
    }
    out
}

#[tauri::command]
pub fn list_directory_entries(dir_path: String) -> Result<Vec<DesktopItem>, String> {
    #[cfg(windows)]
    let _com = ComGuard::init();

    let mut dir = PathBuf::from(&dir_path);
    if dir
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("lnk"))
    {
        if let Some(target) = resolve_item_target(&dir, "lnk") {
            dir = PathBuf::from(target);
        }
    }

    if !dir.exists() || !dir.is_dir() {
        return Err("目标目录不存在或不是文件夹".to_string());
    }
    let mut out = Vec::new();
    let entries = fs::read_dir(&dir).map_err(|e| format!("无法读取目录: {e}"))?;
    for entry in entries.flatten() {
        if out.len() >= 150 {
            break;
        }
        let path = entry.path();
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if file_name.is_empty()
            || file_name.starts_with('.')
            || file_name.eq_ignore_ascii_case("desktop.ini")
            || file_name.eq_ignore_ascii_case("thumbs.db")
        {
            continue;
        }
        let mut is_dir = path.is_dir();
        let ext = if is_dir {
            String::new()
        } else {
            path.extension()
                .and_then(|e| e.to_str())
                .unwrap_or_default()
                .to_string()
        };
        if !is_dir && ext.eq_ignore_ascii_case("lnk") && is_lnk_pointing_to_dir(&path) {
            is_dir = true;
        }
        let target_path = resolve_item_target(&path, &ext);
        let modified_ms = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        out.push(DesktopItem {
            path: path.to_string_lossy().to_string(),
            name: clean_display_name(file_name),
            extension: ext,
            source: "folder_map".to_string(),
            is_dir,
            modified_ms,
            target_path,
            icon_data_url: None,
        });
    }
    out.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::clean_display_name;

    #[test]
    fn test_clean_display_name() {
        assert_eq!(
            clean_display_name("Plain Craft Launcher 2.exe - 快捷方式.lnk"),
            "Plain Craft Launcher 2"
        );
        assert_eq!(
            clean_display_name("AutoCAD 2020 - 简体中文 (Simplified Chinese).lnk"),
            "AutoCAD 2020"
        );
        assert_eq!(
            clean_display_name("AiCube-ISP-v6.96G.exe.lnk"),
            "AiCube-ISP-v6.96G"
        );
        assert_eq!(clean_display_name("Visual Studio Code.lnk"), "Visual Studio Code");
    }

    #[test]
    fn test_resolve_url_target() {
        let tmp = std::env::temp_dir().join(format!("stellar_url_test_{}.url", std::process::id()));
        std::fs::write(
            &tmp,
            "[InternetShortcut]\r\nURL=steam://rungameid/730\r\nIconIndex=0\r\n",
        )
        .unwrap();
        let target = super::resolve_url_target(&tmp);
        assert_eq!(target.as_deref(), Some("steam://rungameid/730"));
        let _ = std::fs::remove_file(&tmp);
    }
}
