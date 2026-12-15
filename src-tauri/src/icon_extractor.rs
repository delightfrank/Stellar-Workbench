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


#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebEntryMeta {
    pub title: String,
    pub icon_data_url: Option<String>,
}

#[tauri::command]
pub fn fetch_web_entry_meta(url: String) -> Result<WebEntryMeta, String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
        return Err("仅支持 http:// 或 https:// 网址".to_string());
    }
    let host = trimmed
        .split("://")
        .nth(1)
        .unwrap_or(trimmed)
        .split('/')
        .next()
        .unwrap_or("web")
        .split(':')
        .next()
        .unwrap_or("web")
        .to_string();

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let safe_url = trimmed.replace('\'', "''");
        let safe_host = host.replace('\'', "''");
        let ps = format!(
            r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8
$ErrorActionPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$ua = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36'
$title = '{safe_host}'
$icon = ''
$favUrls = New-Object System.Collections.Generic.List[string]
try {{
  $req = [System.Net.HttpWebRequest]::Create('{safe_url}')
  $req.UserAgent = $ua
  $req.Accept = 'text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8'
  $req.Headers.Add('Accept-Language', 'zh-CN,zh;q=0.9,en;q=0.8')
  $req.AutomaticDecompression = [System.Net.DecompressionMethods]::GZip -bor [System.Net.DecompressionMethods]::Deflate
  $req.AllowAutoRedirect = $true
  $req.Timeout = 6000
  $resp = $req.GetResponse()
  $ms = New-Object System.IO.MemoryStream
  $resp.GetResponseStream().CopyTo($ms)
  $rawBytes = $ms.ToArray()
  $ctHeader = [string]$resp.Headers['Content-Type']
  $resp.Close()
  $headLen = [Math]::Min(4096, $rawBytes.Length)
  $headAscii = [System.Text.Encoding]::ASCII.GetString($rawBytes, 0, $headLen)
  if (($ctHeader -match 'gbk|gb2312|gb18030') -or ($headAscii -match 'charset\s*=\s*["'']?(gbk|gb2312|gb18030)')) {{
    $html = [System.Text.Encoding]::GetEncoding(936).GetString($rawBytes)
  }} else {{
    $html = [System.Text.Encoding]::UTF8.GetString($rawBytes)
  }}
  $rawTitle = ''
  if ($html -match '<title[^>]*>([\s\S]*?)</title>') {{
    $rawTitle = [System.Net.WebUtility]::HtmlDecode($matches[1]).Trim() -replace '\s+',' '
  }} elseif ($html -match '<meta[^>]+property=[''""]og:title[''""][^>]*content=[''""]([^''""]+)[''""]') {{
    $rawTitle = [System.Net.WebUtility]::HtmlDecode($matches[1]).Trim() -replace '\s+',' '
  }}
  if ($rawTitle -and ($rawTitle -notmatch '浏览器下载推荐|浏览器升级|请升级浏览器|Just a moment|Attention Required')) {{
    $title = $rawTitle
  }}
  if ($html -match '<link[^>]+rel=[''""][^''""]*icon[^''""]*[''""][^>]*href=[''""]([^''""]+)[''""]') {{
    $href = $matches[1].Trim()
    if ($href.StartsWith('//')) {{
      $favUrls.Add('https:' + $href)
    }} elseif ($href.StartsWith('http://') -or $href.StartsWith('https://')) {{
      $favUrls.Add($href)
    }} elseif ($href.StartsWith('/')) {{
      $favUrls.Add('https://{safe_host}' + $href)
    }} else {{
      $favUrls.Add('https://{safe_host}/' + $href)
    }}
  }}
}} catch {{}}
$favUrls.Add('https://{safe_host}/favicon.ico')
$favUrls.Add('https://www.google.com/s2/favicons?sz=64&domain={safe_host}')
foreach ($fu in $favUrls) {{
  try {{
    $wc = New-Object System.Net.WebClient
    $wc.Headers.Add('User-Agent', $ua)
    $bytes = $wc.DownloadData($fu)
    if ($bytes -and $bytes.Length -gt 64 -and $bytes.Length -lt 524288) {{
      $headStr = [System.Text.Encoding]::ASCII.GetString($bytes, 0, [Math]::Min(64, $bytes.Length)).TrimStart().ToLower()
      if ($headStr.StartsWith('<!doctype') -or $headStr.StartsWith('<html')) {{ continue }}
      $mime = 'image/png'
      if ($bytes.Length -ge 4 -and $bytes[0] -eq 0x89 -and $bytes[1] -eq 0x50 -and $bytes[2] -eq 0x4E -and $bytes[3] -eq 0x47) {{
        $mime = 'image/png'
      }} elseif ($bytes.Length -ge 4 -and $bytes[0] -eq 0x00 -and $bytes[1] -eq 0x00 -and $bytes[2] -eq 0x01 -and $bytes[3] -eq 0x00) {{
        $mime = 'image/x-icon'
      }} elseif ($bytes.Length -ge 2 -and $bytes[0] -eq 0xFF -and $bytes[1] -eq 0xD8) {{
        $mime = 'image/jpeg'
      }} elseif ($bytes.Length -ge 3 -and $bytes[0] -eq 0x47 -and $bytes[1] -eq 0x49 -and $bytes[2] -eq 0x46) {{
        $mime = 'image/gif'
      }} elseif ($bytes.Length -ge 4 -and $bytes[0] -eq 0x52 -and $bytes[1] -eq 0x49 -and $bytes[2] -eq 0x46 -and $bytes[3] -eq 0x46) {{
        $mime = 'image/webp'
      }} elseif ($headStr.Contains('<svg')) {{
        $mime = 'image/svg+xml'
      }}
      $b64 = [Convert]::ToBase64String($bytes)
      $icon = 'data:' + $mime + ';base64,' + $b64
      break
    }}
  }} catch {{}}
}}
@{{ title = $title; iconDataUrl = $(if ($icon) {{ $icon }} else {{ $null }}) }} | ConvertTo-Json -Compress
"#
        );
        if let Ok(out) = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout);
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(s.trim()) {
                    let title = v
                        .get("title")
                        .and_then(|x| x.as_str())
                        .unwrap_or(&host)
                        .to_string();
                    let icon_data_url = v
                        .get("iconDataUrl")
                        .and_then(|x| x.as_str())
                        .map(|x| x.to_string());
                    return Ok(WebEntryMeta {
                        title,
                        icon_data_url,
                    });
                }
            }
        }
    }

    Ok(WebEntryMeta {
        title: host,
        icon_data_url: None,
    })
}

#[tauri::command]
pub fn read_local_image_data_url(path: String) -> Result<String, String> {
    let p = std::path::PathBuf::from(path.trim());
    if !p.exists() || !p.is_file() {
        return Err("图片文件不存在".to_string());
    }
    let meta = std::fs::metadata(&p).map_err(|e| e.to_string())?;
    if meta.len() > 15 * 1024 * 1024 {
        return Err("图片文件过大（最大支持 15 MB）".to_string());
    }
    let ext = p
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("png")
        .to_ascii_lowercase();
    let mime = match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "svg" => "image/svg+xml",
        _ => "image/png",
    };
    let bytes = std::fs::read(&p).map_err(|e| e.to_string())?;
    use base64::Engine as _;
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:{mime};base64,{b64}"))
}
