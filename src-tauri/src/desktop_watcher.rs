use crate::desktop_scanner;
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

pub struct DesktopWatcherHandle {
    _watcher: RecommendedWatcher,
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
