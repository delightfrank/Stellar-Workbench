#[cfg(windows)]
const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
#[cfg(windows)]
const VALUE_NAME: &str = "StellarWorkbench";

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

#[tauri::command]
pub fn get_autostart() -> Result<bool, String> {
    #[cfg(windows)]
    {
        use windows::core::PCWSTR;
        use windows::Win32::System::Registry::{
            RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
        };

        let subkey = to_wide_null(RUN_SUBKEY);
        let val_name = to_wide_null(VALUE_NAME);
        let mut hkey = HKEY::default();

        unsafe {
            if RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(subkey.as_ptr()),
                Some(0),
                KEY_READ,
                &mut hkey,
            )
            .is_err()
            {
                return Ok(false);
            }
            let exists = RegQueryValueExW(
                hkey,
                PCWSTR(val_name.as_ptr()),
                None,
                None,
                None,
                None,
            )
            .is_ok();
            let _ = RegCloseKey(hkey);
            Ok(exists)
        }
    }

    #[cfg(not(windows))]
    {
        Ok(false)
    }
}

#[tauri::command]
pub fn set_autostart(enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows::core::PCWSTR;
        use windows::Win32::System::Registry::{
            RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
            KEY_WRITE, REG_SZ,
        };

        let subkey = to_wide_null(RUN_SUBKEY);
        let val_name = to_wide_null(VALUE_NAME);
        let mut hkey = HKEY::default();

        unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(subkey.as_ptr()),
                Some(0),
                KEY_WRITE,
                &mut hkey,
            )
            .ok()
            .map_err(|e| format!("RegOpenKeyExW failed: {e}"))?;

            let res = if enabled {
                let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
                let cmd = format!("\"{}\"", exe_path.to_string_lossy());
                let wide_cmd = to_wide_null(&cmd);
                let byte_slice = std::slice::from_raw_parts(
                    wide_cmd.as_ptr() as *const u8,
                    wide_cmd.len() * 2,
                );
                RegSetValueExW(
                    hkey,
                    PCWSTR(val_name.as_ptr()),
                    Some(0),
                    REG_SZ,
                    Some(byte_slice),
                )
            } else {
                RegDeleteValueW(hkey, PCWSTR(val_name.as_ptr()))
            };

            let _ = RegCloseKey(hkey);
            if enabled && res.is_err() {
                return Err(format!("RegSetValueExW failed: {:?}", res));
            }
            Ok(())
        }
    }

    #[cfg(not(windows))]
    {
        let _ = enabled;
        Ok(())
    }
}
