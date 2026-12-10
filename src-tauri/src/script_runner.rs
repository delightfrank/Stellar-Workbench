use serde::Serialize;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptRunOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub duration_ms: u64,
}

#[tauri::command]
pub fn run_custom_script(
    command: String,
    cwd: Option<String>,
    detach_terminal: bool,
) -> Result<ScriptRunOutput, String> {
    let trimmed = command.trim();
    if trimmed.is_empty() {
        return Err("命令不能为空".to_string());
    }

    let work_dir = cwd
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && Path::new(s).is_dir());

    if detach_terminal {
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", "start", "powershell.exe", "-NoExit", "-Command", trimmed]);
        if let Some(dir) = work_dir {
            cmd.current_dir(dir);
        }
        cmd.spawn().map_err(|e| e.to_string())?;
        return Ok(ScriptRunOutput {
            stdout: "已在独立终端窗口中启动".to_string(),
            stderr: String::new(),
            exit_code: 0,
            duration_ms: 0,
        });
    }

    let started = Instant::now();
    let mut cmd = Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", trimmed]);
    if let Some(dir) = work_dir {
        cmd.current_dir(dir);
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let out = cmd.output().map_err(|e| e.to_string())?;
    let duration_ms = started.elapsed().as_millis() as u64;
    Ok(ScriptRunOutput {
        stdout: String::from_utf8_lossy(&out.stdout).to_string(),
        stderr: String::from_utf8_lossy(&out.stderr).to_string(),
        exit_code: out.status.code().unwrap_or(-1),
        duration_ms,
    })
}
