use serde::Serialize;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgressPayload {
    pub stage: String,
    pub percent: u8,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub source_label: String,
    pub message: String,
}

pub fn validate_update_url(url: &str) -> bool {
    let trimmed = url.trim();
    trimmed.starts_with("https://gitee.com/struggle2025/Stellar-Workbench/")
        || trimmed.starts_with("https://github.com/delightfrank/Stellar-Workbench/")
        || trimmed.starts_with("https://objects.githubusercontent.com/")
}

fn source_label_for(url: &str) -> String {
    if url.contains("gitee.com") {
        "码云国内高速源".to_string()
    } else {
        "GitHub 源".to_string()
    }
}

fn emit_progress(
    app: &AppHandle,
    stage: &str,
    percent: u8,
    downloaded_bytes: u64,
    total_bytes: u64,
    source_label: &str,
    message: &str,
) {
    let _ = app.emit(
        "stellar://update-progress",
        UpdateProgressPayload {
            stage: stage.to_string(),
            percent,
            downloaded_bytes,
            total_bytes,
            source_label: source_label.to_string(),
            message: message.to_string(),
        },
    );
}

#[cfg(windows)]
fn download_file_via_powershell(
    app: &AppHandle,
    url: &str,
    dest: &Path,
    source_label: &str,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let script = r#"
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$url = $env:SW_UPD_URL
$dest = $env:SW_UPD_DEST
$req = [System.Net.HttpWebRequest]::Create($url)
$req.Method = 'GET'
$req.Timeout = 30000
$req.ReadWriteTimeout = 30000
$req.AllowAutoRedirect = $true
$req.UserAgent = 'Stellar-Workbench-Updater'
$resp = $req.GetResponse()
$total = $resp.ContentLength
$inStream = $resp.GetResponseStream()
$outStream = [System.IO.File]::Create($dest)
$buf = New-Object byte[] 65536
$readTotal = [int64]0
$lastPct = -1
try {
  while (($n = $inStream.Read($buf, 0, $buf.Length)) -gt 0) {
    $outStream.Write($buf, 0, $n)
    $readTotal += $n
    if ($total -gt 0) {
      $pct = [int][Math]::Min(99, [Math]::Floor(($readTotal * 100.0) / $total))
    } else {
      $pct = 0
    }
    if ($pct -ne $lastPct) {
      $lastPct = $pct
      [Console]::Out.WriteLine("PROGRESS:$pct`:$readTotal`:$total")
      [Console]::Out.Flush()
    }
  }
  [Console]::Out.WriteLine("PROGRESS:100`:$readTotal`:$total")
} finally {
  $outStream.Dispose()
  $inStream.Dispose()
  $resp.Dispose()
}
"#;

    let mut child = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("SW_UPD_URL", url)
        .env("SW_UPD_DEST", dest)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("无法启动下载进程: {e}"))?;

    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            if let Some(rest) = line.strip_prefix("PROGRESS:") {
                let parts: Vec<&str> = rest.split(':').collect();
                if parts.len() >= 3 {
                    let pct = parts[0].parse::<u8>().unwrap_or(0).min(100);
                    let read = parts[1].parse::<u64>().unwrap_or(0);
                    let total = parts[2].parse::<i64>().unwrap_or(0).max(0) as u64;
                    emit_progress(
                        app,
                        "downloading",
                        pct,
                        read,
                        total,
                        source_label,
                        &format!("正在从{source_label}下载更新…"),
                    );
                }
            }
        }
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("等待下载进程失败: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("下载失败: {}", stderr.trim()));
    }
    Ok(())
}

fn verify_downloaded_magic(path: &Path, is_portable: bool) -> Result<(), String> {
    let meta = fs::metadata(path).map_err(|e| format!("无法读取下载文件: {e}"))?;
    if meta.len() < 100 * 1024 {
        return Err("下载文件过小，可能已损坏或被拦截".to_string());
    }
    let mut f = fs::File::open(path).map_err(|e| format!("无法打开下载文件: {e}"))?;
    let mut magic = [0u8; 2];
    f.read_exact(&mut magic)
        .map_err(|e| format!("读取文件头失败: {e}"))?;
    if is_portable {
        if &magic != b"PK" {
            return Err("便携版压缩包格式无效".to_string());
        }
    } else if &magic != b"MZ" {
        return Err("安装包可执行文件格式无效".to_string());
    }
    Ok(())
}

pub fn verify_sha256_match(actual: &str, expected: &str) -> bool {
    let a = actual.trim().to_ascii_lowercase();
    let e = expected.trim().to_ascii_lowercase();
    a.len() == 64 && e.len() == 64 && a == e && a.chars().all(|c| c.is_ascii_hexdigit())
}

#[cfg(windows)]
fn compute_file_sha256_powershell(path: &Path) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x08000000;
    let output = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "(Get-FileHash -LiteralPath $env:SW_HASH_PATH -Algorithm SHA256).Hash",
        ])
        .env("SW_HASH_PATH", path)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("无法启动哈希校验: {e}"))?;

    if !output.status.success() {
        return Err("计算安装包 SHA-256 失败".to_string());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[cfg(windows)]
fn find_exe_recursive(dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            if let Some(found) = find_exe_recursive(&p) {
                return Some(found);
            }
        } else if p
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case("stellar-workbench.exe"))
        {
            return Some(p);
        }
    }
    None
}

#[cfg(windows)]
fn apply_update_blocking(
    app: AppHandle,
    urls: Vec<String>,
    is_portable: bool,
    version: String,
    expected_sha256: Option<String>,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let valid_urls: Vec<String> = urls
        .into_iter()
        .filter(|u| validate_update_url(u))
        .collect();
    if valid_urls.is_empty() {
        return Err("未找到受信任的更新下载地址".to_string());
    }

    let update_dir = std::env::temp_dir().join("stellar-update");
    fs::create_dir_all(&update_dir).map_err(|e| format!("创建临时目录失败: {e}"))?;

    let ext = if is_portable { "zip" } else { "exe" };
    let safe_ver: String = version
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' })
        .collect();
    let download_path = update_dir.join(format!("stellar-workbench-{safe_ver}.{ext}"));

    let mut last_err = String::from("下载失败");
    let mut downloaded_ok = false;
    let mut active_source = String::new();

    for url in &valid_urls {
        let label = source_label_for(url);
        let _ = fs::remove_file(&download_path);
        emit_progress(
            &app,
            "downloading",
            0,
            0,
            0,
            &label,
            &format!("正在连接{label}…"),
        );
        match download_file_via_powershell(&app, url, &download_path, &label) {
            Ok(()) => match verify_downloaded_magic(&download_path, is_portable) {
                Ok(()) => {
                    if let Some(ref exp) = expected_sha256.as_deref().map(str::trim).filter(|s| s.len() == 64) {
                        emit_progress(
                            &app,
                            "verifying",
                            100,
                            0,
                            0,
                            &label,
                            "正在校验安装包 SHA-256 完整性…",
                        );
                        match compute_file_sha256_powershell(&download_path) {
                            Ok(actual) if verify_sha256_match(&actual, exp) => {
                                downloaded_ok = true;
                                active_source = label;
                                break;
                            }
                            Ok(_) => {
                                let _ = fs::remove_file(&download_path);
                                last_err = format!("{label} 安装包 SHA-256 校验失败，已自动拦截");
                            }
                            Err(e) => {
                                let _ = fs::remove_file(&download_path);
                                last_err = e;
                            }
                        }
                    } else {
                        downloaded_ok = true;
                        active_source = label;
                        break;
                    }
                }
                Err(e) => last_err = e,
            },
            Err(e) => last_err = e,
        }
    }

    if !downloaded_ok {
        emit_progress(&app, "error", 0, 0, 0, "", &last_err);
        return Err(last_err);
    }

    let current_exe = std::env::current_exe().map_err(|e| format!("获取当前程序路径失败: {e}"))?;
    let pid = std::process::id();

    if is_portable {
        emit_progress(
            &app,
            "installing",
            100,
            0,
            0,
            &active_source,
            "正在解压便携版并准备静默重启…",
        );
        let extract_dir = update_dir.join(format!("extract-{safe_ver}"));
        let _ = fs::remove_dir_all(&extract_dir);
        fs::create_dir_all(&extract_dir).map_err(|e| format!("创建解压目录失败: {e}"))?;

        let status = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Expand-Archive -LiteralPath $env:SW_ZIP -DestinationPath $env:SW_OUT -Force",
            ])
            .env("SW_ZIP", &download_path)
            .env("SW_OUT", &extract_dir)
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|e| format!("解压更新包失败: {e}"))?;
        if !status.success() {
            return Err("解压便携版更新包失败".to_string());
        }

        let new_exe = find_exe_recursive(&extract_dir)
            .ok_or_else(|| "更新包中未找到 stellar-workbench.exe".to_string())?;

        let cmd_path = update_dir.join("apply-portable.cmd");
        let cur_str = current_exe.to_string_lossy();
        let new_str = new_exe.to_string_lossy();
        let script = format!(
            "@echo off\r\n\
            setlocal\r\n\
            for /L %%i in (1,1,30) do (\r\n\
              tasklist /FI \"PID eq {pid}\" 2>NUL | find \"{pid}\" >NUL\r\n\
              if errorlevel 1 goto :ready\r\n\
              ping -n 1 -w 500 127.0.0.1 >NUL\r\n\
            )\r\n\
            :ready\r\n\
            copy /Y \"{cur_str}\" \"{cur_str}.bak\" >NUL 2>&1\r\n\
            copy /Y \"{new_str}\" \"{cur_str}\" >NUL 2>&1\r\n\
            if errorlevel 1 (\r\n\
              copy /Y \"{cur_str}.bak\" \"{cur_str}\" >NUL 2>&1\r\n\
            ) else (\r\n\
              del /F /Q \"{cur_str}.bak\" >NUL 2>&1\r\n\
            )\r\n\
            start \"\" \"{cur_str}\" --replace\r\n"
        );
        fs::write(&cmd_path, script).map_err(|e| format!("写入更新脚本失败: {e}"))?;
        Command::new("cmd.exe")
            .args(["/C", &cmd_path.to_string_lossy()])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("启动更新脚本失败: {e}"))?;
    } else {
        emit_progress(
            &app,
            "installing",
            100,
            0,
            0,
            &active_source,
            "正在静默安装新版本并自动重启…",
        );
        let cmd_path = update_dir.join("apply-installer.cmd");
        let setup_str = download_path.to_string_lossy();
        let cur_str = current_exe.to_string_lossy();
        let script = format!(
            "@echo off\r\n\
            setlocal\r\n\
            for /L %%i in (1,1,30) do (\r\n\
              tasklist /FI \"PID eq {pid}\" 2>NUL | find \"{pid}\" >NUL\r\n\
              if errorlevel 1 goto :ready\r\n\
              ping -n 1 -w 500 127.0.0.1 >NUL\r\n\
            )\r\n\
            :ready\r\n\
            \"{setup_str}\" /S\r\n\
            if exist \"{cur_str}\" (\r\n\
              start \"\" \"{cur_str}\" --replace\r\n\
            ) else if exist \"%LOCALAPPDATA%\\Stellar Workbench\\stellar-workbench.exe\" (\r\n\
              start \"\" \"%LOCALAPPDATA%\\Stellar Workbench\\stellar-workbench.exe\" --replace\r\n\
            )\r\n"
        );
        fs::write(&cmd_path, script).map_err(|e| format!("写入安装脚本失败: {e}"))?;
        Command::new("cmd.exe")
            .args(["/C", &cmd_path.to_string_lossy()])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("启动静默安装失败: {e}"))?;
    }

    std::thread::sleep(std::time::Duration::from_millis(250));
    app.exit(0);
    Ok(())
}

#[tauri::command]
pub async fn download_and_apply_update(
    app: AppHandle,
    urls: Vec<String>,
    is_portable: bool,
    version: String,
    expected_sha256: Option<String>,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        tauri::async_runtime::spawn_blocking(move || {
            apply_update_blocking(app, urls, is_portable, version, expected_sha256)
        })
        .await
        .map_err(|e| format!("更新任务异常: {e}"))?
    }

    #[cfg(not(windows))]
    {
        let _ = (app, urls, is_portable, version, expected_sha256);
        Err("一键静默更新仅支持 Windows".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::{validate_update_url, verify_sha256_match};

    #[test]
    fn test_validate_update_url_allowlist() {
        assert!(validate_update_url(
            "https://gitee.com/struggle2025/Stellar-Workbench/releases/download/v1.6.0/setup.exe"
        ));
        assert!(validate_update_url(
            "https://github.com/delightfrank/Stellar-Workbench/releases/download/v1.6.0/setup.exe"
        ));
        assert!(validate_update_url(
            "https://objects.githubusercontent.com/github-production-release-asset/123"
        ));
        assert!(!validate_update_url("http://gitee.com/struggle2025/Stellar-Workbench/a.exe"));
        assert!(!validate_update_url("https://evil.example.com/setup.exe"));
    }

    #[test]
    fn test_verify_sha256_match() {
        let a = "2E08971B88FC1B95F69427D618B5E13850E9C09B0C8D5D725E1722DF7CDC6F97";
        let b = "2e08971b88fc1b95f69427d618b5e13850e9c09b0c8d5d725e1722df7cdc6f97\r\n";
        assert!(verify_sha256_match(a, b));
        assert!(!verify_sha256_match(a, "deadbeef"));
        assert!(!verify_sha256_match(a, "2E08971B88FC1B95F69427D618B5E13850E9C09B0C8D5D725E1722DF7CDC6F98"));
    }
}
