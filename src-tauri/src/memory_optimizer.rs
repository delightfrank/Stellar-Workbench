use tauri::WebviewWindow;

#[cfg(windows)]
pub fn apply_webview_low_memory(win: &WebviewWindow) {
    let _ = win.with_webview(|wv| {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        };
        use windows_core_wv2::Interface;

        unsafe {
            if let Ok(core) = wv.controller().CoreWebView2() {
                if let Ok(wv19) = core.cast::<ICoreWebView2_19>() {
                    let _ = wv19.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW);
                }
            }
        }
    });
}

#[cfg(not(windows))]
pub fn apply_webview_low_memory(_win: &WebviewWindow) {}

#[cfg(windows)]
pub fn trim_process_tree_working_set() {
    use std::collections::{HashMap, HashSet};
    use std::mem::size_of;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::Memory::{
        SetProcessWorkingSetSizeEx, SETPROCESSWORKINGSETSIZEEX_FLAGS,
    };
    use windows::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, PROCESS_SET_QUOTA,
    };

    let root_pid = std::process::id();

    unsafe {
        let _ = SetProcessWorkingSetSizeEx(
            GetCurrentProcess(),
            usize::MAX,
            usize::MAX,
            SETPROCESSWORKINGSETSIZEEX_FLAGS(0),
        );

        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return;
        };

        let mut parent_map: HashMap<u32, u32> = HashMap::new();
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };

        if Process32FirstW(snap, &mut entry).is_ok() {
            loop {
                parent_map.insert(entry.th32ProcessID, entry.th32ParentProcessID);
                if Process32NextW(snap, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);

        let mut descendants: HashSet<u32> = HashSet::new();
        for (&pid, _) in &parent_map {
            let mut cur = pid;
            let mut depth = 0;
            while let Some(&ppid) = parent_map.get(&cur) {
                if ppid == root_pid {
                    descendants.insert(pid);
                    break;
                }
                if ppid == 0 || ppid == cur || depth > 16 {
                    break;
                }
                cur = ppid;
                depth += 1;
            }
        }

        for pid in descendants {
            if let Ok(proc_handle) = OpenProcess(PROCESS_SET_QUOTA, false, pid) {
                let _ = SetProcessWorkingSetSizeEx(
                    proc_handle,
                    usize::MAX,
                    usize::MAX,
                    SETPROCESSWORKINGSETSIZEEX_FLAGS(0),
                );
                let _ = CloseHandle(proc_handle);
            }
        }
    }
}

#[cfg(not(windows))]
pub fn trim_process_tree_working_set() {}

pub fn schedule_working_set_trim(delay_ms: u64) {
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(delay_ms));
        trim_process_tree_working_set();
    });
}

pub fn start_periodic_memory_trim() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(4));
        trim_process_tree_working_set();
        std::thread::sleep(std::time::Duration::from_secs(8));
        trim_process_tree_working_set();
        loop {
            std::thread::sleep(std::time::Duration::from_secs(25));
            trim_process_tree_working_set();
        }
    });
}
