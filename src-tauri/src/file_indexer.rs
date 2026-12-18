use crate::desktop_scanner;
use serde::Serialize;
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::UNIX_EPOCH;
use tauri::State;

const MAX_DEPTH: usize = 6;
const MAX_ENTRIES: usize = 25_000;

const IGNORED_DIRS: &[&str] = &[
    "node_modules",
    ".git",
    "target",
    "dist",
    "build",
    "__pycache__",
    ".venv",
    "venv",
    "appdata",
    "$recycle.bin",
    "system volume information",
    ".cargo",
    ".pnpm-store",
    ".vs",
    ".idea",
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexedFile {
    pub path: String,
    pub name: String,
    pub extension: String,
    pub is_dir: bool,
    pub category: String,
    pub parent_dir: String,
    pub modified_ms: u64,
    #[serde(skip_serializing)]
    pub search_initials: String,
}

#[cfg(windows)]
fn chinese_char_pinyin_initial(ch: char) -> Option<char> {
    use windows::Win32::Globalization::{WideCharToMultiByte, WC_NO_BEST_FIT_CHARS};

    let utf16 = [ch as u16];
    let mut gbk = [0u8; 4];
    let written = unsafe {
        WideCharToMultiByte(
            936,
            WC_NO_BEST_FIT_CHARS,
            &utf16,
            Some(&mut gbk),
            None,
            None,
        )
    };
    if written != 2 {
        return None;
    }
    let code = ((gbk[0] as u16) << 8) | (gbk[1] as u16);
    const BOUNDARIES: &[(u16, char)] = &[
        (0xB0A1, 'a'),
        (0xB0C5, 'b'),
        (0xB2C1, 'c'),
        (0xB4EE, 'd'),
        (0xB6EA, 'e'),
        (0xB7A2, 'f'),
        (0xB8C1, 'g'),
        (0xB9FE, 'h'),
        (0xBBF7, 'j'),
        (0xBFA6, 'k'),
        (0xC0AC, 'l'),
        (0xC2E8, 'm'),
        (0xC4C3, 'n'),
        (0xC5B6, 'o'),
        (0xC5BE, 'p'),
        (0xC6DA, 'q'),
        (0xC8BB, 'r'),
        (0xC8F6, 's'),
        (0xCBF0, 't'),
        (0xCDDA, 'w'),
        (0xCEF4, 'x'),
        (0xD1B9, 'y'),
        (0xD4D1, 'z'),
    ];
    if code < 0xB0A1 || code > 0xD7F9 {
        return None;
    }
    for &(start, letter) in BOUNDARIES.iter().rev() {
        if code >= start {
            return Some(letter);
        }
    }
    None
}

#[cfg(not(windows))]
fn chinese_char_pinyin_initial(_ch: char) -> Option<char> {
    None
}

pub fn extract_search_initials(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let stripped = match text.rfind('.') {
        Some(idx) if idx > 0 && text.len() - idx <= 7 => &text[..idx],
        _ => text,
    };
    let mut out = String::with_capacity(stripped.len().min(32));
    let mut prev_was_ascii_word = false;
    let mut prev_was_upper = false;

    for ch in stripped.chars() {
        if ('\u{4e00}'..='\u{9fff}').contains(&ch) {
            if let Some(py) = chinese_char_pinyin_initial(ch) {
                out.push(py);
            }
            prev_was_ascii_word = false;
            prev_was_upper = false;
            continue;
        }
        if ch.is_ascii_alphanumeric() {
            let is_upper = ch.is_ascii_uppercase();
            if !prev_was_ascii_word || (is_upper && !prev_was_upper) {
                out.push(ch.to_ascii_lowercase());
            }
            prev_was_ascii_word = true;
            prev_was_upper = is_upper;
            continue;
        }
        prev_was_ascii_word = false;
        prev_was_upper = false;
    }
    out
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexStats {
    pub total_files: usize,
    pub indexing: bool,
    pub version: u64,
    pub everything_available: bool,
}

#[derive(Clone, Default)]
pub struct FileIndexState {
    pub entries: Arc<RwLock<Vec<IndexedFile>>>,
    pub indexing: Arc<AtomicBool>,
    pub version: Arc<AtomicU64>,
}

fn classify_entry(is_dir: bool, ext_lower: &str) -> &'static str {
    if is_dir {
        return "folder";
    }
    if matches!(
        ext_lower,
        "lnk" | "exe" | "msi" | "url" | "bat" | "cmd" | "appref-ms"
    ) {
        return "app";
    }
    if matches!(
        ext_lower,
        "pdf"
            | "doc"
            | "docx"
            | "xls"
            | "xlsx"
            | "ppt"
            | "pptx"
            | "txt"
            | "md"
            | "csv"
            | "wps"
            | "et"
            | "dps"
            | "json"
            | "sldprt"
    ) {
        return "doc";
    }
    "file"
}

#[cfg(windows)]
fn is_hidden_or_system(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
    const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;
    (meta.file_attributes() & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM)) != 0
}

#[cfg(not(windows))]
fn is_hidden_or_system(_meta: &fs::Metadata) -> bool {
    false
}

fn default_system_app_dirs() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for p in desktop_scanner::desktop_folder_paths() {
        out.push(p);
    }
    #[cfg(windows)]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            out.push(PathBuf::from(appdata).join("Microsoft\\Windows\\Start Menu\\Programs"));
        }
        if let Ok(progdata) = std::env::var("PROGRAMDATA") {
            out.push(PathBuf::from(progdata).join("Microsoft\\Windows\\Start Menu\\Programs"));
        }
    }
    out
}

pub fn build_index_from_dirs(dirs: &[String]) -> Vec<IndexedFile> {
    build_index_from_dirs_with_system(dirs, true)
}

pub fn build_index_from_dirs_with_system(
    dirs: &[String],
    include_system_apps: bool,
) -> Vec<IndexedFile> {
    #[cfg(windows)]
    {
        use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
    }

    let mut results = Vec::new();
    let mut queue: VecDeque<(PathBuf, usize)> = VecDeque::new();
    let mut visited_dirs: HashSet<String> = HashSet::new();

    let mut enqueue_dir = |p: PathBuf, depth: usize, q: &mut VecDeque<(PathBuf, usize)>| {
        if !p.exists() || !p.is_dir() {
            return;
        }
        let key = p.to_string_lossy().to_lowercase();
        if visited_dirs.insert(key) {
            q.push_back((p, depth));
        }
    };

    for raw in dirs {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            enqueue_dir(PathBuf::from(trimmed), 0, &mut queue);
        }
    }
    if include_system_apps {
        for sys_dir in default_system_app_dirs() {
            enqueue_dir(sys_dir, 0, &mut queue);
        }
    }

    while let Some((dir, depth)) = queue.pop_front() {
        if results.len() >= MAX_ENTRIES {
            break;
        }
        let Ok(read_dir) = fs::read_dir(&dir) else {
            continue;
        };

        for entry in read_dir.flatten() {
            if results.len() >= MAX_ENTRIES {
                break;
            }
            let path = entry.path();
            let Some(name_os) = path.file_name() else {
                continue;
            };
            let name = name_os.to_string_lossy().to_string();
            let name_lower = name.to_ascii_lowercase();

            if name.starts_with('.')
                || name.starts_with("~$")
                || name_lower == "desktop.ini"
                || name_lower == "thumbs.db"
            {
                continue;
            }

            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if is_hidden_or_system(&meta) {
                continue;
            }

            let is_dir = meta.is_dir();
            if is_dir && IGNORED_DIRS.contains(&name_lower.as_str()) {
                continue;
            }

            let extension = if is_dir {
                String::new()
            } else {
                path.extension()
                    .map(|e| e.to_string_lossy().to_string())
                    .unwrap_or_default()
            };
            let ext_lower = extension.to_ascii_lowercase();
            let category = classify_entry(is_dir, &ext_lower).to_string();

            let parent_dir = path
                .parent()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();

            let modified_ms = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);

            let search_initials = extract_search_initials(&name);

            results.push(IndexedFile {
                path: path.to_string_lossy().to_string(),
                name,
                extension,
                is_dir,
                category,
                parent_dir,
                modified_ms,
                search_initials,
            });

            if is_dir && depth < MAX_DEPTH {
                enqueue_dir(path, depth + 1, &mut queue);
            } else if !is_dir && ext_lower == "lnk" && depth <= 1 {
                if let Some(target_dir) = desktop_scanner::resolve_lnk_target_dir(&path) {
                    enqueue_dir(target_dir, 0, &mut queue);
                }
            }
        }
    }

    results.shrink_to_fit();
    results
}

pub fn spawn_index_refresh(state: FileIndexState, dirs: Vec<String>) {
    if state.indexing.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let built = build_index_from_dirs(&dirs);
        if let Ok(mut guard) = state.entries.write() {
            *guard = built;
        }
        state.version.fetch_add(1, Ordering::SeqCst);
        state.indexing.store(false, Ordering::SeqCst);
        crate::memory_optimizer::trim_process_tree_working_set();
    });
}

fn score_file(entry: &IndexedFile, tokens: &[&str]) -> i32 {
    let name_lower = entry.name.to_lowercase();
    let parent_lower = entry.parent_dir.to_lowercase();
    let mut total = 0;

    for tok in tokens {
        if name_lower == *tok {
            total += 140;
        } else if name_lower.starts_with(tok) {
            total += 110;
        } else if tok.chars().all(|c| c.is_ascii_alphanumeric())
            && !entry.search_initials.is_empty()
            && entry.search_initials.contains(tok)
        {
            total += 95;
        } else if name_lower.contains(tok) {
            total += 85;
        } else if tok.len() >= 3 && parent_lower.contains(tok) {
            total += 20;
        } else {
            return 0;
        }
    }
    total
}

pub fn search_entries(
    entries: &[IndexedFile],
    query: &str,
    category: Option<&str>,
    limit: usize,
) -> Vec<IndexedFile> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let tokens: Vec<&str> = q.split_whitespace().collect();
    if tokens.is_empty() {
        return Vec::new();
    }

    let mut scored: Vec<(i32, &IndexedFile)> = entries
        .iter()
        .filter(|e| match category {
            Some("all") | None => true,
            Some("doc") => e.category == "doc" || e.category == "file",
            Some(cat) => e.category == cat,
        })
        .filter_map(|e| {
            let s = score_file(e, &tokens);
            if s > 0 {
                Some((s, e))
            } else {
                None
            }
        })
        .collect();

    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.modified_ms.cmp(&a.1.modified_ms))
    });

    scored
        .into_iter()
        .take(limit)
        .map(|(_, e)| e.clone())
        .collect()
}

#[tauri::command]
pub fn rebuild_file_index(state: State<'_, FileIndexState>, dirs: Vec<String>) -> Result<(), String> {
    spawn_index_refresh(state.inner().clone(), dirs);
    Ok(())
}

#[cfg(windows)]
fn locate_everything_cli() -> Option<&'static PathBuf> {
    static ES_PATH: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    ES_PATH
        .get_or_init(|| {
            let mut candidates: Vec<PathBuf> = Vec::new();
            if let Ok(pf) = std::env::var("ProgramFiles") {
                candidates.push(PathBuf::from(pf).join("Everything").join("es.exe"));
            }
            if let Ok(pf86) = std::env::var("ProgramFiles(x86)") {
                candidates.push(PathBuf::from(pf86).join("Everything").join("es.exe"));
            }
            if let Ok(local) = std::env::var("LOCALAPPDATA") {
                candidates.push(PathBuf::from(local).join("Everything").join("es.exe"));
            }
            if let Ok(profile) = std::env::var("USERPROFILE") {
                candidates.push(PathBuf::from(profile).join("scoop").join("shims").join("es.exe"));
            }
            for c in candidates {
                if c.is_file() {
                    return Some(c);
                }
            }
            if let Ok(path_env) = std::env::var("PATH") {
                for dir in std::env::split_paths(&path_env) {
                    let p = dir.join("es.exe");
                    if p.is_file() {
                        return Some(p);
                    }
                }
            }
            None
        })
        .as_ref()
}

#[cfg(windows)]
fn search_via_everything(
    query: &str,
    category: Option<&str>,
    limit: usize,
) -> Option<Vec<IndexedFile>> {
    use std::io::Read;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    const CREATE_NO_WINDOW: u32 = 0x08000000;
    let es = locate_everything_cli()?;
    let trimmed = query.trim();
    if trimmed.len() < 2 {
        return None;
    }
    let fetch_limit = (limit * 2).clamp(20, 100);
    let mut child = Command::new(es)
        .args(["-n", &fetch_limit.to_string(), trimmed])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .ok()?;

    let deadline = Instant::now() + Duration::from_millis(350);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return None;
                }
                break;
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(12));
            }
            Err(_) => return None,
        }
    }

    let mut raw = String::new();
    if let Some(mut stdout) = child.stdout.take() {
        let _ = stdout.read_to_string(&mut raw);
    }
    if raw.trim().is_empty() {
        return None;
    }

    let mut results = Vec::new();
    for line in raw.lines() {
        let p_str = line.trim();
        if p_str.is_empty() {
            continue;
        }
        let path = PathBuf::from(p_str);
        let is_dir = path.is_dir();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(p_str)
            .to_string();
        let extension = if is_dir {
            String::new()
        } else {
            path.extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase()
        };
        let cat = classify_entry(is_dir, &extension).to_string();
        if let Some(want) = category {
            if want != "all" && cat != want {
                continue;
            }
        }
        let parent_dir = path
            .parent()
            .and_then(|p| p.to_str())
            .unwrap_or("")
            .to_string();
        let modified_ms = fs::metadata(&path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        results.push(IndexedFile {
            path: p_str.to_string(),
            name,
            extension,
            is_dir,
            category: cat,
            parent_dir,
            modified_ms,
            search_initials: String::new(),
        });
        if results.len() >= limit {
            break;
        }
    }
    Some(results)
}

#[cfg(not(windows))]
fn search_via_everything(
    _query: &str,
    _category: Option<&str>,
    _limit: usize,
) -> Option<Vec<IndexedFile>> {
    None
}

#[tauri::command]
pub fn search_indexed_files(
    state: State<'_, FileIndexState>,
    query: String,
    category: Option<String>,
    limit: Option<usize>,
) -> Vec<IndexedFile> {
    let max_hits = limit.unwrap_or(40);
    if let Some(es_hits) = search_via_everything(&query, category.as_deref(), max_hits) {
        if !es_hits.is_empty() {
            return es_hits;
        }
    }
    let Ok(guard) = state.entries.read() else {
        return Vec::new();
    };
    search_entries(&guard, &query, category.as_deref(), max_hits)
}

#[tauri::command]
pub fn get_index_stats(state: State<'_, FileIndexState>) -> IndexStats {
    let total_files = state.entries.read().map(|g| g.len()).unwrap_or(0);
    let indexing = state.indexing.load(Ordering::SeqCst);
    let version = state.version.load(Ordering::SeqCst);
    #[cfg(windows)]
    let everything_available = locate_everything_cli().is_some();
    #[cfg(not(windows))]
    let everything_available = false;
    IndexStats {
        total_files,
        indexing,
        version,
        everything_available,
    }
}

#[tauri::command]
pub fn get_indexed_files_snapshot(
    state: State<'_, FileIndexState>,
    limit: Option<usize>,
) -> Vec<IndexedFile> {
    let max_items = limit.unwrap_or(50_000);
    let Ok(guard) = state.entries.read() else {
        return Vec::new();
    };
    guard.iter().take(max_items).cloned().collect()
}

pub fn collect_recent_files(entries: &[IndexedFile], limit: usize) -> Vec<IndexedFile> {
    let mut filtered: Vec<IndexedFile> = entries
        .iter()
        .filter(|e| !e.is_dir && e.category != "app")
        .cloned()
        .collect();
    filtered.sort_by(|a, b| b.modified_ms.cmp(&a.modified_ms));
    filtered.truncate(limit);
    filtered
}

#[tauri::command]
pub fn get_recent_files(
    state: State<'_, FileIndexState>,
    limit: Option<usize>,
) -> Vec<IndexedFile> {
    let Ok(guard) = state.entries.read() else {
        return Vec::new();
    };
    collect_recent_files(&guard, limit.unwrap_or(25))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_indexer_excludes_junk_and_ranks_matches() {
        let base = std::env::temp_dir().join(format!("stellar_idx_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("docs")).unwrap();
        fs::create_dir_all(base.join("node_modules/pkg")).unwrap();
        fs::create_dir_all(base.join(".git/objects")).unwrap();

        fs::write(base.join("docs/report_2026.pdf"), b"pdf").unwrap();
        fs::write(base.join("docs/~$temp.docx"), b"tmp").unwrap();
        fs::write(base.join("node_modules/pkg/report_ignored.js"), b"js").unwrap();
        fs::write(base.join(".git/objects/report_git"), b"git").unwrap();

        let indexed = build_index_from_dirs_with_system(&[base.to_string_lossy().to_string()], false);
        assert!(indexed.iter().any(|e| e.name == "report_2026.pdf" && e.category == "doc"));
        assert!(!indexed.iter().any(|e| e.name.contains("ignored")));
        assert!(!indexed.iter().any(|e| e.name.contains("~$temp")));
        assert!(!indexed.iter().any(|e| e.name.contains("report_git")));

        let hits = search_entries(&indexed, "report", Some("doc"), 10);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].name, "report_2026.pdf");

        let recent = collect_recent_files(&indexed, 10);
        assert_eq!(recent.len(), 1);
        assert_eq!(recent[0].name, "report_2026.pdf");

        fs::write(base.join("docs/项目规划.md"), b"plan").unwrap();
        let indexed_zh =
            build_index_from_dirs_with_system(&[base.to_string_lossy().to_string()], false);
        let py_hits = search_entries(&indexed_zh, "xmgh", Some("doc"), 10);
        assert!(py_hits.iter().any(|e| e.name == "项目规划.md"));

        let _ = fs::remove_dir_all(&base);
    }
}
