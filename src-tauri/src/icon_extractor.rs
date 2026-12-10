use crate::storage;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IconRequest {
    pub path: String,
    pub modified_ms: u64,
}

fn fnv1a_hex(input: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in input.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{:016x}", hash)
}

fn to_data_url(png_bytes: &[u8]) -> String {
    format!("data:image/png;base64,{}", BASE64_STANDARD.encode(png_bytes))
}

#[cfg(windows)]
struct ComGuard(bool);

#[cfg(windows)]
impl ComGuard {
    fn init() -> Self {
        use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
        unsafe {
            let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            Self(hr.is_ok())
        }
    }
}

#[cfg(windows)]
impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            use windows::Win32::System::Com::CoUninitialize;
            unsafe { CoUninitialize() };
        }
    }
}

#[cfg(windows)]
unsafe fn hbitmap_to_rgba_png(
    color_bmp: windows::Win32::Graphics::Gdi::HBITMAP,
    mask_bmp: Option<windows::Win32::Graphics::Gdi::HBITMAP>,
) -> Option<Vec<u8>> {
    use std::mem::size_of;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, DeleteDC, GetDIBits, GetObjectW, BITMAP, BITMAPINFO, BITMAPINFOHEADER,
        BI_RGB, DIB_RGB_COLORS,
    };

    if color_bmp.is_invalid() {
        return None;
    }

    let mut bmp = BITMAP::default();
    if GetObjectW(
        color_bmp,
        size_of::<BITMAP>() as i32,
        Some(&mut bmp as *mut BITMAP as *mut core::ffi::c_void),
    ) == 0
    {
        return None;
    }

    let width = bmp.bmWidth;
    let height = bmp.bmHeight;
    if width <= 0 || height <= 0 {
        return None;
    }

    let hdc = CreateCompatibleDC(None);
    if hdc.is_invalid() {
        return None;
    }

    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height, // top-down DIB
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let mut pixels = vec![0u8; (width * height * 4) as usize];
    let lines = GetDIBits(
        hdc,
        color_bmp,
        0,
        height as u32,
        Some(pixels.as_mut_ptr() as *mut core::ffi::c_void),
        &mut bmi,
        DIB_RGB_COLORS,
    );

    if lines == 0 {
        let _ = DeleteDC(hdc);
        return None;
    }

    // Legacy 24-bit icons have all-zero alpha; reconstruct from mask bitmap when available
    let has_alpha = pixels.chunks_exact(4).any(|c| c[3] != 0);
    if !has_alpha {
        if let Some(mbmp) = mask_bmp.filter(|m| !m.is_invalid()) {
            let mut mask_pixels = vec![0u8; (width * height * 4) as usize];
            let mask_lines = GetDIBits(
                hdc,
                mbmp,
                0,
                height as u32,
                Some(mask_pixels.as_mut_ptr() as *mut core::ffi::c_void),
                &mut bmi,
                DIB_RGB_COLORS,
            );
            if mask_lines > 0 {
                for (px, mk) in pixels.chunks_exact_mut(4).zip(mask_pixels.chunks_exact(4)) {
                    px[3] = if mk[0] == 0 { 255 } else { 0 };
                }
            }
        } else {
            for px in pixels.chunks_exact_mut(4) {
                px[3] = 255;
            }
        }
    }

    let _ = DeleteDC(hdc);

    // BGRA -> RGBA
    for chunk in pixels.chunks_exact_mut(4) {
        chunk.swap(0, 2);
    }

    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width as u32, height as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(&pixels).ok()?;
    }
    Some(out)
}

#[cfg(windows)]
fn extract_via_shell_image_factory(path: &str, size: i32) -> Option<Vec<u8>> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::Graphics::Gdi::DeleteObject;
    use windows::Win32::UI::Shell::{
        IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
    };

    let wide: Vec<u16> = std::ffi::OsStr::new(path)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let factory: IShellItemImageFactory =
            SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None).ok()?;
        let hbmp = factory
            .GetImage(SIZE { cx: size, cy: size }, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)
            .ok()?;
        let png = hbitmap_to_rgba_png(hbmp, None);
        let _ = DeleteObject(hbmp);
        png
    }
}

#[cfg(windows)]
fn extract_via_shgetfileinfo(path: &str) -> Option<Vec<u8>> {
    use std::mem::size_of;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Graphics::Gdi::DeleteObject;
    use windows::Win32::UI::Shell::{SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON};
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO};

    let wide: Vec<u16> = std::ffi::OsStr::new(path)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let mut shfi = SHFILEINFOW::default();
        let ok = SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            Default::default(),
            Some(&mut shfi),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if ok == 0 || shfi.hIcon.is_invalid() {
            return None;
        }

        let hicon = shfi.hIcon;
        let mut icon_info = ICONINFO::default();
        if GetIconInfo(hicon, &mut icon_info).is_err() {
            let _ = DestroyIcon(hicon);
            return None;
        }

        let png = hbitmap_to_rgba_png(icon_info.hbmColor, Some(icon_info.hbmMask));

        if !icon_info.hbmColor.is_invalid() {
            let _ = DeleteObject(icon_info.hbmColor);
        }
        if !icon_info.hbmMask.is_invalid() {
            let _ = DeleteObject(icon_info.hbmMask);
        }
        let _ = DestroyIcon(hicon);
        png
    }
}

#[cfg(windows)]
fn resolve_url_icon_file(path: &str) -> Option<String> {
    if !path.to_ascii_lowercase().ends_with(".url") {
        return None;
    }
    let content = fs::read_to_string(path).ok()?;
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("IconFile=").or_else(|| trimmed.strip_prefix("iconfile=")) {
            let candidate = rest.trim().trim_matches('"');
            if !candidate.is_empty() && Path::new(candidate).exists() {
                return Some(candidate.to_string());
            }
        }
    }
    None
}

#[cfg(windows)]
fn extract_icon_png(path: &str) -> Option<Vec<u8>> {
    if let Some(icon_file) = resolve_url_icon_file(path) {
        if let Some(png) = extract_via_shell_image_factory(&icon_file, 64)
            .or_else(|| extract_via_shgetfileinfo(&icon_file))
        {
            return Some(png);
        }
    }
    extract_via_shell_image_factory(path, 64).or_else(|| extract_via_shgetfileinfo(path))
}

#[cfg(not(windows))]
fn extract_icon_png(_path: &str) -> Option<Vec<u8>> {
    None
}

#[tauri::command]
pub fn get_item_icons(items: Vec<IconRequest>) -> HashMap<String, String> {
    #[cfg(windows)]
    let _com = ComGuard::init();

    let mut map = HashMap::new();
    let Ok(cache_dir) = storage::icon_cache_dir() else {
        return map;
    };

    for req in items {
        if req.path.starts_with("http://") || req.path.starts_with("https://") {
            continue;
        }
        let key = format!("v2_{}_{}.png", fnv1a_hex(&req.path), req.modified_ms);
        let cache_file = cache_dir.join(key);

        if cache_file.exists() {
            if let Ok(bytes) = fs::read(&cache_file) {
                map.insert(req.path, to_data_url(&bytes));
                continue;
            }
        }

        if !Path::new(&req.path).exists() {
            continue;
        }

        if let Some(png_bytes) = extract_icon_png(&req.path) {
            let _ = fs::write(&cache_file, &png_bytes);
            map.insert(req.path, to_data_url(&png_bytes));
        }
    }

    map
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn test_extract_native_windows_icons() {
        let _com = ComGuard::init();

        let notepad = r"C:\Windows\notepad.exe";
        let png = extract_icon_png(notepad).expect("notepad.exe should yield an icon PNG");
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert!(png.len() > 200);

        let win_dir = r"C:\Windows";
        let folder_png = extract_icon_png(win_dir).expect("Windows folder should yield an icon PNG");
        assert!(folder_png.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert!(folder_png.len() > 200);

        if let Ok(entries) = fs::read_dir(r"C:\Users\Public\Desktop") {
            if let Some(lnk) = entries
                .flatten()
                .map(|e| e.path())
                .find(|p| p.extension().and_then(|e| e.to_str()).map(|s| s.eq_ignore_ascii_case("lnk")).unwrap_or(false))
            {
                let lnk_str = lnk.to_string_lossy().to_string();
                let lnk_png = extract_icon_png(&lnk_str).expect("real desktop .lnk should yield an icon PNG");
                assert!(lnk_png.starts_with(b"\x89PNG\r\n\x1a\n"));
                assert!(lnk_png.len() > 200);
            }
        }
    }
}
