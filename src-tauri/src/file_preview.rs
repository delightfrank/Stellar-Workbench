use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Serialize;
use std::fs;
use std::io::Read;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirPreviewEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilePreviewData {
    pub kind: String, // "text" | "image" | "dir" | "binary"
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub text_content: Option<String>,
    pub image_data_url: Option<String>,
    pub dir_entries: Option<Vec<DirPreviewEntry>>,
    pub truncated: bool,
}

#[tauri::command]
pub fn preview_file_quick(path: String) -> Result<FilePreviewData, String> {
    let p = Path::new(&path);
    let meta = fs::metadata(p).map_err(|e| format!("无法读取文件信息: {e}"))?;
    let name = p
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.clone());

    if meta.is_dir() {
        let mut entries = Vec::new();
        if let Ok(rd) = fs::read_dir(p) {
            for e in rd.flatten().take(60) {
                let ep = e.path();
                let ename = ep
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let is_dir = e.metadata().map(|m| m.is_dir()).unwrap_or(false);
                entries.push(DirPreviewEntry {
                    name: ename,
                    path: ep.to_string_lossy().to_string(),
                    is_dir,
                });
            }
        }
        entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));
        return Ok(FilePreviewData {
            kind: "dir".to_string(),
            name,
            path,
            size_bytes: 0,
            text_content: None,
            image_data_url: None,
            dir_entries: Some(entries),
            truncated: false,
        });
    }

    let ext = p
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    let size_bytes = meta.len();

    if matches!(
        ext.as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "svg"
    ) && size_bytes <= 8 * 1024 * 1024
    {
        let bytes = fs::read(p).map_err(|e| e.to_string())?;
        let mime = match ext.as_str() {
            "jpg" | "jpeg" => "image/jpeg",
            "webp" => "image/webp",
            "gif" => "image/gif",
            "bmp" => "image/bmp",
            "svg" => "image/svg+xml",
            _ => "image/png",
        };
        let b64 = STANDARD.encode(&bytes);
        return Ok(FilePreviewData {
            kind: "image".to_string(),
            name,
            path,
            size_bytes,
            text_content: None,
            image_data_url: Some(format!("data:{mime};base64,{b64}")),
            dir_entries: None,
            truncated: false,
        });
    }

    if matches!(
        ext.as_str(),
        "txt"
            | "md"
            | "json"
            | "ts"
            | "tsx"
            | "js"
            | "jsx"
            | "vue"
            | "rs"
            | "py"
            | "c"
            | "h"
            | "cpp"
            | "hpp"
            | "css"
            | "html"
            | "xml"
            | "yaml"
            | "yml"
            | "toml"
            | "ini"
            | "cfg"
            | "log"
            | "csv"
            | "bat"
            | "ps1"
            | "sh"
            | "sql"
    ) {
        let mut f = fs::File::open(p).map_err(|e| e.to_string())?;
        const MAX_BYTES: usize = 65_536;
        let mut buf = vec![0u8; MAX_BYTES];
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        buf.truncate(n);
        let text = String::from_utf8_lossy(&buf).to_string();
        return Ok(FilePreviewData {
            kind: "text".to_string(),
            name,
            path,
            size_bytes,
            text_content: Some(text),
            image_data_url: None,
            dir_entries: None,
            truncated: size_bytes as usize > MAX_BYTES,
        });
    }

    Ok(FilePreviewData {
        kind: "binary".to_string(),
        name,
        path,
        size_bytes,
        text_content: None,
        image_data_url: None,
        dir_entries: None,
        truncated: false,
    })
}

#[tauri::command]
pub fn copy_files_to_clipboard(paths: Vec<String>) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::System::DataExchange::{
            CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
        };
        use windows::Win32::System::Memory::{
            GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE, GMEM_ZEROINIT,
        };

        const CF_HDROP: u32 = 15;
        #[repr(C)]
        struct DropFilesHeader {
            p_files: u32,
            pt_x: i32,
            pt_y: i32,
            f_nc: i32,
            f_wide: i32,
        }

        let mut wide_list: Vec<u16> = Vec::new();
        for p in &paths {
            let trimmed = p.trim();
            if trimmed.is_empty() {
                continue;
            }
            wide_list.extend(std::ffi::OsStr::new(trimmed).encode_wide());
            wide_list.push(0);
        }
        if wide_list.is_empty() {
            return Err("No valid file paths".to_string());
        }
        wide_list.push(0); // double null terminator

        let header_size = std::mem::size_of::<DropFilesHeader>();
        let total_bytes = header_size + wide_list.len() * 2;

        unsafe {
            let hmem = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, total_bytes)
                .map_err(|e| format!("GlobalAlloc failed: {e}"))?;
            let ptr = GlobalLock(hmem) as *mut u8;
            if ptr.is_null() {
                return Err("GlobalLock failed".to_string());
            }
            let header = DropFilesHeader {
                p_files: header_size as u32,
                pt_x: 0,
                pt_y: 0,
                f_nc: 0,
                f_wide: 1,
            };
            std::ptr::copy_nonoverlapping(
                &header as *const DropFilesHeader as *const u8,
                ptr,
                header_size,
            );
            std::ptr::copy_nonoverlapping(
                wide_list.as_ptr() as *const u8,
                ptr.add(header_size),
                wide_list.len() * 2,
            );
            let _ = GlobalUnlock(hmem);

            OpenClipboard(None).map_err(|e| format!("OpenClipboard failed: {e}"))?;
            let _ = EmptyClipboard();
            let res = SetClipboardData(CF_HDROP, HANDLE(hmem.0));
            let _ = CloseClipboard();
            res.map_err(|e| format!("SetClipboardData failed: {e}"))?;
        }
        Ok(())
    }

    #[cfg(not(windows))]
    {
        let _ = paths;
        Ok(())
    }
}
