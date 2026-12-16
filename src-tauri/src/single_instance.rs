use tauri::AppHandle;

#[cfg(windows)]
mod win_impl {
    use super::AppHandle;
    use crate::window_manager;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{
        CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, WAIT_OBJECT_0,
    };
    use windows::Win32::System::Threading::{
        CreateEventW, CreateMutexW, OpenEventW, SetEvent, WaitForSingleObject,
        EVENT_MODIFY_STATE, INFINITE,
    };

    const MUTEX_NAME: &str = "Local\\StellarWorkbench_SingleInstance_Mutex_v1";
    const EVENT_NAME: &str = "Local\\StellarWorkbench_ActivateEvent_v1";
    const REPLACE_EVENT_NAME: &str = "Local\\StellarWorkbench_ReplaceEvent_v1";

    fn meta_file_path() -> std::path::PathBuf {
        std::env::temp_dir().join("stellar_workbench_instance.meta")
    }

    fn current_instance_signature() -> String {
        let exe = std::env::current_exe()
            .map(|p| p.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        format!("{}|{}", env!("CARGO_PKG_VERSION"), exe)
    }

    fn should_replace_existing() -> bool {
        if std::env::args().any(|a| a == "--replace") {
            return true;
        }
        let Ok(prev) = std::fs::read_to_string(meta_file_path()) else {
            return false;
        };
        prev.trim() != current_instance_signature()
    }

    fn to_wide_null(s: &str) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt;
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    pub struct SingleInstanceGuard {
        mutex: std::sync::Mutex<usize>,
        event: HANDLE,
        stop: Arc<AtomicBool>,
    }

    // Win32 HANDLEs are process-wide kernel object handles safe to hold across threads.
    unsafe impl Send for SingleInstanceGuard {}
    unsafe impl Sync for SingleInstanceGuard {}

    impl SingleInstanceGuard {
        pub fn listener_handles(&self) -> (usize, Arc<AtomicBool>) {
            (self.event.0 as usize, self.stop.clone())
        }

        pub fn release_for_relaunch(&self) {
            self.stop.store(true, Ordering::SeqCst);
            if let Ok(mut guard) = self.mutex.lock() {
                let raw = *guard;
                if raw != 0 {
                    unsafe {
                        let _ = CloseHandle(HANDLE(raw as *mut core::ffi::c_void));
                    }
                    *guard = 0;
                }
            }
            unsafe {
                if !self.event.is_invalid() {
                    let _ = SetEvent(self.event);
                }
            }
        }
    }

    impl Drop for SingleInstanceGuard {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
            unsafe {
                if !self.event.is_invalid() {
                    let _ = SetEvent(self.event);
                    let _ = CloseHandle(self.event);
                }
                if let Ok(mut guard) = self.mutex.lock() {
                    let raw = *guard;
                    if raw != 0 {
                        let _ = CloseHandle(HANDLE(raw as *mut core::ffi::c_void));
                        *guard = 0;
                    }
                }
            }
        }
    }

    pub fn try_acquire_named(mutex_name: &str, event_name: &str) -> Option<SingleInstanceGuard> {
        let wide_mutex = to_wide_null(mutex_name);
        let wide_event = to_wide_null(event_name);

        unsafe {
            let mutex = CreateMutexW(None, false, PCWSTR(wide_mutex.as_ptr())).ok()?;
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = CloseHandle(mutex);
                if let Ok(existing_ev) =
                    OpenEventW(EVENT_MODIFY_STATE, false, PCWSTR(wide_event.as_ptr()))
                {
                    let _ = SetEvent(existing_ev);
                    let _ = CloseHandle(existing_ev);
                }
                return None;
            }

            let event = CreateEventW(None, false, false, PCWSTR(wide_event.as_ptr()))
                .unwrap_or_default();

            Some(SingleInstanceGuard {
                mutex: std::sync::Mutex::new(mutex.0 as usize),
                event,
                stop: Arc::new(AtomicBool::new(false)),
            })
        }
    }

    pub fn acquire_or_notify_existing() -> Option<SingleInstanceGuard> {
        if let Some(guard) = try_acquire_named(MUTEX_NAME, EVENT_NAME) {
            let _ = std::fs::write(meta_file_path(), current_instance_signature());
            return Some(guard);
        }

        if should_replace_existing() {
            let wide_replace = to_wide_null(REPLACE_EVENT_NAME);
            unsafe {
                if let Ok(ev) = OpenEventW(EVENT_MODIFY_STATE, false, PCWSTR(wide_replace.as_ptr()))
                {
                    let _ = SetEvent(ev);
                    let _ = CloseHandle(ev);
                }
            }
            for _ in 0..25 {
                std::thread::sleep(std::time::Duration::from_millis(100));
                if let Some(guard) = try_acquire_named(MUTEX_NAME, EVENT_NAME) {
                    let _ = std::fs::write(meta_file_path(), current_instance_signature());
                    return Some(guard);
                }
            }
        }

        None
    }

    pub fn spawn_ipc_listener(app: AppHandle, guard: &SingleInstanceGuard) {
        let (raw_event, stop) = guard.listener_handles();
        if raw_event != 0 {
            let app_activate = app.clone();
            let stop_activate = stop.clone();
            std::thread::spawn(move || {
                let event = HANDLE(raw_event as *mut core::ffi::c_void);
                loop {
                    let wait = unsafe { WaitForSingleObject(event, INFINITE) };
                    if stop_activate.load(Ordering::SeqCst) || wait != WAIT_OBJECT_0 {
                        break;
                    }
                    window_manager::summon_existing_workbench(&app_activate);
                }
            });
        }

        let wide_replace = to_wide_null(REPLACE_EVENT_NAME);
        if let Ok(replace_ev) =
            unsafe { CreateEventW(None, false, false, PCWSTR(wide_replace.as_ptr())) }
        {
            if !replace_ev.is_invalid() {
                let raw_replace = replace_ev.0 as usize;
                std::thread::spawn(move || {
                    let ev = HANDLE(raw_replace as *mut core::ffi::c_void);
                    let wait = unsafe { WaitForSingleObject(ev, INFINITE) };
                    unsafe {
                        let _ = CloseHandle(ev);
                    }
                    if !stop.load(Ordering::SeqCst) && wait == WAIT_OBJECT_0 {
                        app.exit(0);
                    }
                });
            }
        }
    }
}

#[cfg(not(windows))]
mod win_impl {
    use super::AppHandle;
    pub struct SingleInstanceGuard;
    impl SingleInstanceGuard {
        pub fn release_for_relaunch(&self) {}
    }
    pub fn acquire_or_notify_existing() -> Option<SingleInstanceGuard> {
        Some(SingleInstanceGuard)
    }
    pub fn spawn_ipc_listener(_app: AppHandle, _guard: &SingleInstanceGuard) {}
}

pub use win_impl::{acquire_or_notify_existing, spawn_ipc_listener, SingleInstanceGuard};

#[cfg(all(test, windows))]
mod tests {
    use super::win_impl::try_acquire_named;

    #[test]
    fn test_single_instance_mutex_blocks_second_acquire() {
        let pid = std::process::id();
        let mutex_name = format!("Local\\StellarWorkbench_TestMutex_{pid}");
        let event_name = format!("Local\\StellarWorkbench_TestEvent_{pid}");

        let first = try_acquire_named(&mutex_name, &event_name);
        assert!(first.is_some(), "first instance should acquire mutex");

        let second = try_acquire_named(&mutex_name, &event_name);
        assert!(second.is_none(), "second instance should be blocked");

        drop(first);
    }
}
