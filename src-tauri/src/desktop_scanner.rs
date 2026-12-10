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

        if file_name.eq_ignore_ascii_case("desktop.ini") || file_name.starts_with('.') {
            continue;
        }

        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let is_dir = meta.is_dir();
        let extension = if is_dir {
            String::new()
        } else {
            path.extension()
                .map(|e| e.to_string_lossy().to_string())
                .unwrap_or_default()
        };

        let display_name = if extension.eq_ignore_ascii_case("lnk") || extension.eq_ignore_ascii_case("url") {
            path.file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| file_name.clone())
        } else {
            file_name
        };

        let modified_ms = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);

        out.push(DesktopItem {
            path: path.to_string_lossy().to_string(),
            name: display_name,
            extension,
            source: source.to_string(),
            is_dir,
            modified_ms,
        });
    }
}

#[tauri::command]
pub fn scan_desktop_items() -> Vec<DesktopItem> {
    let mut items = Vec::new();
    for (source, dir) in desktop_folders() {
        collect_dir_entries(&dir, source, &mut items);
    }
    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    items
}
