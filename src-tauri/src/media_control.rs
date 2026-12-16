use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaSessionInfo {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub status: String,
    pub source_app: String,
    pub position_sec: f64,
    pub duration_sec: f64,
    pub cover_data_url: Option<String>,
}

#[cfg(windows)]
fn query_media_session_win() -> Option<MediaSessionInfo> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
  $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
})[0]
function Await($WinRtTask, $ResultType) {
  $asTask = $asTaskGeneric.MakeGenericMethod($ResultType)
  $netTask = $asTask.Invoke($null, @($WinRtTask))
  if (-not $netTask.Wait(1500)) { return $null }
  $netTask.Result
}
[void][Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager, Windows.Media.Control, ContentType=WindowsRuntime]
[void][Windows.Storage.Streams.IRandomAccessStreamWithContentType, Windows.Storage.Streams, ContentType=WindowsRuntime]
[void][Windows.Storage.Streams.IInputStream, Windows.Storage.Streams, ContentType=WindowsRuntime]
$mgr = Await ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]::RequestAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager])
if ($null -eq $mgr) { exit 0 }
$session = $mgr.GetCurrentSession()
if ($null -eq $session) { exit 0 }
$pb = $session.GetPlaybackInfo()
$status = if ($pb) { $pb.PlaybackStatus.ToString() } else { 'Stopped' }
$app = $session.SourceAppUserModelId
$tl = $session.GetTimelineProperties()
$posSec = if ($tl) { [Math]::Max(0, $tl.Position.TotalSeconds) } else { 0 }
$durSec = if ($tl) { [Math]::Max(0, $tl.EndTime.TotalSeconds) } else { 0 }
$props = Await ($session.TryGetMediaPropertiesAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties])
if ($null -eq $props -or [string]::IsNullOrWhiteSpace($props.Title)) { exit 0 }
$cover = $null
if ($null -ne $props.Thumbnail) {
  try {
    $ws = Await ($props.Thumbnail.OpenReadAsync()) ([Windows.Storage.Streams.IRandomAccessStreamWithContentType])
    if ($null -ne $ws) {
      $m = [System.IO.WindowsRuntimeStreamExtensions].GetMethod('AsStreamForRead', [Type[]]@([Windows.Storage.Streams.IInputStream]))
      $ns = $m.Invoke($null, @($ws))
      $ms = New-Object System.IO.MemoryStream
      $ns.CopyTo($ms)
      $bytes = $ms.ToArray()
      if ($bytes.Length -gt 8 -and $bytes.Length -le 524288) {
        $mime = if ($bytes[0] -eq 0x89 -and $bytes[1] -eq 0x50) { 'image/png' } else { 'image/jpeg' }
        $cover = "data:$mime;base64," + [Convert]::ToBase64String($bytes)
      }
      $ms.Dispose()
      $ns.Dispose()
    }
  } catch {}
}
@{
  title = $props.Title
  artist = $props.Artist
  album = $props.AlbumTitle
  status = $status
  sourceApp = $app
  positionSec = [Math]::Round($posSec, 1)
  durationSec = [Math]::Round($durSec, 1)
  coverDataUrl = $cover
} | ConvertTo-Json -Compress
"#;

    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() {
        return None;
    }
    let val: serde_json::Value = serde_json::from_str(&text).ok()?;
    let title = val.get("title")?.as_str()?.trim().to_string();
    if title.is_empty() {
        return None;
    }
    Some(MediaSessionInfo {
        title,
        artist: val
            .get("artist")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string(),
        album: val
            .get("album")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string(),
        status: val
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or("Paused")
            .to_string(),
        source_app: val
            .get("sourceApp")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        position_sec: val
            .get("positionSec")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0),
        duration_sec: val
            .get("durationSec")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0),
        cover_data_url: val
            .get("coverDataUrl")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
    })
}

#[tauri::command]
pub async fn get_media_session() -> Option<MediaSessionInfo> {
    #[cfg(windows)]
    {
        tauri::async_runtime::spawn_blocking(query_media_session_win)
            .await
            .ok()
            .flatten()
    }

    #[cfg(not(windows))]
    {
        None
    }
}

#[tauri::command]
pub fn send_media_command(action: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        extern "system" {
            fn keybd_event(b_vk: u8, b_scan: u8, dw_flags: u32, dw_extra_info: usize);
        }

        let vk: u8 = match action.as_str() {
            "play_pause" => 0xB3, // VK_MEDIA_PLAY_PAUSE
            "next" => 0xB0,       // VK_MEDIA_NEXT_TRACK
            "prev" => 0xB1,       // VK_MEDIA_PREV_TRACK
            _ => return Err(format!("不支持的媒体指令: {action}")),
        };
        unsafe {
            keybd_event(vk, 0, 0, 0);
            keybd_event(vk, 0, 2, 0); // KEYEVENTF_KEYUP = 2
        }
        Ok(())
    }

    #[cfg(not(windows))]
    {
        let _ = action;
        Err("媒体控制仅支持 Windows".to_string())
    }
}
