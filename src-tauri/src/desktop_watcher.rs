use crate::desktop_scanner;
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

pub struct DesktopWatcherHandle {
    _watcher: RecommendedWatcher,
}

#[derive(Default)]
pub struct MappedFolderWatcherState(Mutex<HashMap<String, RecommendedWatcher>>);

#[tauri::command]
pub fn sync_watched_folders(
    app: AppHandle,
    state: tauri::State<'_, MappedFolderWatcherState>,
    paths: Vec<String>,
) -> Result<(), String> {
    let mut guard = state.0.lock().map_err(|e| e.to_string())?;
    let desired: HashSet<String> = paths
        .into_iter()
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty() && PathBuf::from(p).is_dir())
        .collect();

    guard.retain(|k, _| desired.contains(k));

    for dir_str in desired {
        if guard.contains_key(&dir_str) {
            continue;
        }
        let dir_path = PathBuf::from(&dir_str);
        let (tx, rx) = mpsc::channel::<()>();
        let Ok(mut watcher) = notify::recommended_watcher(move |res: Result<Event, notify::Error>| {
            if res.is_ok() {
                let _ = tx.send(());
            }
        }) else {
            continue;
        };
        if watcher.watch(&dir_path, RecursiveMode::NonRecursive).is_err() {
            continue;
        }
        let app_clone = app.clone();
        let emit_dir = dir_str.clone();
        std::thread::spawn(move || {
            let debounce = Duration::from_millis(300);
            while rx.recv().is_ok() {
                let mut deadline = Instant::now() + debounce;
                loop {
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        break;
                    }
                    match rx.recv_timeout(remaining) {
                        Ok(()) => deadline = Instant::now() + debounce,
                        Err(mpsc::RecvTimeoutError::Timeout) => break,
                        Err(mpsc::RecvTimeoutError::Disconnected) => return,
                    }
                }
                let _ = app_clone.emit("stellar://folder-changed", &emit_dir);
            }
        });
        guard.insert(dir_str, watcher);
    }
    Ok(())
}

pub fn start_desktop_watcher(app: AppHandle) -> Result<DesktopWatcherHandle, String> {
    let (tx, rx) = mpsc::channel::<()>();

    let mut watcher = notify::recommended_watcher(move |res: Result<Event, notify::Error>| {
        if res.is_ok() {
            let _ = tx.send(());
        }
    })
    .map_err(|e| e.to_string())?;

    for dir in desktop_scanner::desktop_folder_paths() {
        if dir.exists() {
            let _ = watcher.watch(&dir, RecursiveMode::NonRecursive);
        }
    }

    // Coalesce bursty Explorer file notifications over a 250ms debounce window
    std::thread::spawn(move || {
        let debounce = Duration::from_millis(250);
        while rx.recv().is_ok() {
            let mut deadline = Instant::now() + debounce;
            loop {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    break;
                }
                match rx.recv_timeout(remaining) {
                    Ok(()) => {
                        deadline = Instant::now() + debounce;
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => break,
                    Err(mpsc::RecvTimeoutError::Disconnected) => return,
                }
            }
            let _ = app.emit("stellar://desktop-changed", ());
        }
    });

    Ok(DesktopWatcherHandle { _watcher: watcher })
}
