use serde::Serialize;
use std::collections::HashMap;
use std::process::Command;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortEntry {
    pub protocol: String,
    pub local_addr: String,
    pub port: u16,
    pub state: String,
    pub pid: u32,
    pub process_name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComPortEntry {
    pub port_name: String,
    pub device_name: String,
}

#[cfg(windows)]
fn snapshot_process_names() -> HashMap<u32, String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    let mut map = HashMap::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return map;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snap, &mut entry).is_ok() {
            loop {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
                map.insert(entry.th32ProcessID, name);
                if Process32NextW(snap, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
    map
}

#[cfg(not(windows))]
fn snapshot_process_names() -> HashMap<u32, String> {
    HashMap::new()
}

#[tauri::command]
pub fn list_tcp_ports() -> Vec<PortEntry> {
    let mut cmd = Command::new("netstat");
    cmd.args(["-ano", "-p", "tcp"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let Ok(out) = cmd.output() else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let proc_map = snapshot_process_names();
    let mut entries = Vec::new();

    for line in text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 5 && parts[0].eq_ignore_ascii_case("TCP") {
            let local_addr = parts[1].to_string();
            let state = parts[3].to_string();
            let pid = parts[4].parse::<u32>().unwrap_or(0);
            if pid == 0 {
                continue;
            }
            let port = local_addr
                .rsplit(':')
                .next()
                .and_then(|p| p.parse::<u16>().ok())
                .unwrap_or(0);
            let process_name = proc_map
                .get(&pid)
                .cloned()
                .unwrap_or_else(|| "Unknown".to_string());
            entries.push(PortEntry {
                protocol: "TCP".to_string(),
                local_addr,
                port,
                state,
                pid,
                process_name,
            });
        }
    }

    entries.sort_by(|a, b| a.port.cmp(&b.port).then_with(|| a.pid.cmp(&b.pid)));
    entries
}

#[tauri::command]
pub fn list_com_ports() -> Vec<ComPortEntry> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows::core::{PCWSTR, PWSTR};
        use windows::Win32::System::Registry::{
            RegCloseKey, RegEnumValueW, RegOpenKeyExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
        };

        let subkey: Vec<u16> = std::ffi::OsStr::new("HARDWARE\\DEVICEMAP\\SERIALCOMM")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let mut hkey = HKEY::default();
        let mut out = Vec::new();

        unsafe {
            if RegOpenKeyExW(
                HKEY_LOCAL_MACHINE,
                PCWSTR(subkey.as_ptr()),
                0,
                KEY_READ,
                &mut hkey,
            )
            .is_err()
            {
                return out;
            }

            let mut idx = 0u32;
            loop {
                let mut name_buf = [0u16; 256];
                let mut name_len = name_buf.len() as u32;
                let mut data_buf = [0u16; 256];
                let mut data_bytes = (data_buf.len() * 2) as u32;

                let res = RegEnumValueW(
                    hkey,
                    idx,
                    PWSTR(name_buf.as_mut_ptr()),
                    &mut name_len,
                    None,
                    None,
                    Some(data_buf.as_mut_ptr() as *mut u8),
                    Some(&mut data_bytes),
                );
                if res.is_err() {
                    break;
                }
                let device_name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
                let val_chars = (data_bytes as usize / 2).saturating_sub(1);
                let port_name = String::from_utf16_lossy(&data_buf[..val_chars]);
                out.push(ComPortEntry {
                    port_name,
                    device_name,
                });
                idx += 1;
            }
            let _ = RegCloseKey(hkey);
        }
        out.sort_by(|a, b| a.port_name.cmp(&b.port_name));
        out
    }

    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

#[tauri::command]
pub fn kill_process_by_pid(pid: u32) -> Result<(), String> {
    if pid <= 4 || pid == std::process::id() {
        return Err("出于系统安全保护，禁止结束核心系统进程或工作台自身".to_string());
    }

    #[cfg(windows)]
    {
        use windows::Win32::Foundation::CloseHandle;
        use windows::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};

        unsafe {
            let handle = OpenProcess(PROCESS_TERMINATE, false, pid)
                .map_err(|e| format!("无法打开进程 (PID {pid}): {e}"))?;
            let res = TerminateProcess(handle, 1);
            let _ = CloseHandle(handle);
            res.map_err(|e| format!("结束进程失败: {e}"))?;
        }
        Ok(())
    }

    #[cfg(not(windows))]
    {
        let _ = pid;
        Ok(())
    }
}
