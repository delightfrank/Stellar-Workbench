#[tauri::command]
pub fn pick_path_dialog(pick_folder: bool) -> Result<Option<String>, String> {
    #[cfg(windows)]
    {
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
        };
        use windows::Win32::UI::Shell::{
            FileOpenDialog, IFileOpenDialog, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM,
            FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, SIGDN_FILESYSPATH,
        };

        struct ComGuard(bool);
        impl ComGuard {
            fn init() -> Self {
                let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
                Self(hr.is_ok())
            }
        }
        impl Drop for ComGuard {
            fn drop(&mut self) {
                if self.0 {
                    unsafe { CoUninitialize() };
                }
            }
        }

        let _com = ComGuard::init();

        unsafe {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
                    .map_err(|e| format!("Failed to create FileOpenDialog: {e}"))?;

            let mut opts = dialog
                .GetOptions()
                .map_err(|e| format!("GetOptions failed: {e}"))?;
            opts |= FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST;
            if pick_folder {
                opts |= FOS_PICKFOLDERS;
            } else {
                opts |= FOS_FILEMUSTEXIST;
            }
            dialog
                .SetOptions(opts)
                .map_err(|e| format!("SetOptions failed: {e}"))?;

            if dialog.Show(None).is_err() {
                return Ok(None);
            }

            let item = match dialog.GetResult() {
                Ok(i) => i,
                Err(_) => return Ok(None),
            };

            let raw_ptr = item
                .GetDisplayName(SIGDN_FILESYSPATH)
                .map_err(|e| format!("GetDisplayName failed: {e}"))?;
            let path_str = raw_ptr.to_string().ok();
            CoTaskMemFree(Some(raw_ptr.0 as *const core::ffi::c_void));
            Ok(path_str)
        }
    }

    #[cfg(not(windows))]
    {
        let _ = pick_folder;
        Ok(None)
    }
}
