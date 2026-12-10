use crate::storage;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalPluginDefaultSize {
    pub w: u32,
    pub h: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginAgentToolSpec {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_confirm")]
    pub risk: String,
    #[serde(default)]
    pub params_hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalPluginMeta {
    pub id: String,
    pub name: String,
    pub version: String,
    pub sdk_version: String,
    #[serde(rename = "type")]
    pub plugin_type: String,
    #[serde(default = "default_true")]
    pub offline_capable: bool,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_size")]
    pub default_size: ExternalPluginDefaultSize,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub agent_tools: Vec<PluginAgentToolSpec>,
}

fn default_confirm() -> String {
    "confirm".to_string()
}

fn default_true() -> bool {
    true
}

fn default_size() -> ExternalPluginDefaultSize {
    ExternalPluginDefaultSize { w: 4, h: 4 }
}

pub fn validate_plugin_id(plugin_id: &str) -> Result<String, String> {
    let trimmed = plugin_id.trim();
    if trimmed.is_empty()
        || trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
    {
        return Err("Invalid plugin id".to_string());
    }
    Ok(trimmed.to_string())
}

fn plugins_root() -> Result<PathBuf, String> {
    let (root, _) = storage::ensure_data_dirs()?;
    let p = root.join("plugins");
    fs::create_dir_all(&p).map_err(|e| e.to_string())?;
    Ok(p)
}

fn plugin_data_file(plugin_id: &str) -> Result<PathBuf, String> {
    let safe_id = validate_plugin_id(plugin_id)?;
    let (root, _) = storage::ensure_data_dirs()?;
    let dir = root.join("plugins-data");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join(format!("{safe_id}.json")))
}

pub fn ensure_sample_external_plugin() {
    let Ok(root) = plugins_root() else {
        return;
    };
    let sample_dir = root.join("com.example.hello-star");
    let manifest_path = sample_dir.join("manifest.json");
    let script_path = sample_dir.join("index.js");

    if manifest_path.exists() && script_path.exists() {
        return;
    }
    let _ = fs::create_dir_all(&sample_dir);

    let manifest = r#"{
  "id": "com.example.hello-star",
  "name": "星历倒数日（示例插件）",
  "version": "1.0.0",
  "sdkVersion": "1.0",
  "type": "widget",
  "offlineCapable": true,
  "description": "plugins/ 热插拔外部插件示例：支持自定义目标日倒数与本地持久化。",
  "defaultSize": { "w": 4, "h": 3 },
  "permissions": ["storage:local"],
  "agentTools": [
    {
      "name": "set_target",
      "description": "设置星历倒数日目标标题与日期",
      "risk": "safe",
      "paramsHint": "{\"title\":\"新年星历\",\"date\":\"2027-01-01\"}"
    }
  ]
}"#;

    let script = r#"export async function mount(container, sdk) {
  let saved = (await sdk.storage.get('target')) || { title: '新年星历', date: '2027-01-01' };

  const render = () => {
    const diffMs = new Date(saved.date).setHours(0,0,0,0) - new Date().setHours(0,0,0,0);
    const days = Math.ceil(diffMs / 86400000);
    const label = days >= 0 ? `还有 ${days} 天` : `已过去 ${Math.abs(days)} 天`;
    container.innerHTML = `
      <div style="display:flex;flex-direction:column;justify-content:center;align-items:center;height:100%;gap:6px;text-align:center;padding:8px;">
        <div style="font-size:12px;opacity:.75;">✦ ${saved.title}</div>
        <div style="font-size:24px;font-weight:600;color:#8ab4ff;">${label}</div>
        <div style="font-size:11px;opacity:.6;">目标日期：${saved.date}</div>
      </div>
    `;
  };

  sdk.registerAgentTool?.('set_target', async (args) => {
    saved = {
      title: String(args.title || saved.title),
      date: String(args.date || saved.date),
    };
    await sdk.storage.set('target', saved);
    render();
    return `已更新倒数日：${saved.title} (${saved.date})`;
  });

  render();
}
"#;

    let _ = fs::write(manifest_path, manifest);
    let _ = fs::write(script_path, script);
}

#[tauri::command]
pub fn list_external_plugins() -> Result<Vec<ExternalPluginMeta>, String> {
    let root = plugins_root()?;
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(root) else {
        return Ok(out);
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let manifest_path = path.join("manifest.json");
        let script_path = path.join("index.js");
        if !manifest_path.exists() || !script_path.exists() {
            continue;
        }
        if let Ok(raw) = fs::read_to_string(&manifest_path) {
            if let Ok(meta) = serde_json::from_str::<ExternalPluginMeta>(&raw) {
                out.push(meta);
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

#[tauri::command]
pub fn load_external_plugin_code(plugin_id: String) -> Result<String, String> {
    let safe_id = validate_plugin_id(&plugin_id)?;
    let root = plugins_root()?;
    let script_path = root.join(safe_id).join("index.js");
    if !script_path.exists() {
        return Err("External plugin entry index.js not found".to_string());
    }
    fs::read_to_string(script_path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn plugin_storage_get(
    plugin_id: String,
    key: String,
) -> Result<Option<serde_json::Value>, String> {
    let file = plugin_data_file(&plugin_id)?;
    if !file.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(file).map_err(|e| e.to_string())?;
    let map: HashMap<String, serde_json::Value> =
        serde_json::from_str(&raw).unwrap_or_default();
    Ok(map.get(&key).cloned())
}

#[tauri::command]
pub fn plugin_storage_set(
    plugin_id: String,
    key: String,
    value: serde_json::Value,
) -> Result<(), String> {
    let file = plugin_data_file(&plugin_id)?;
    let mut map: HashMap<String, serde_json::Value> = if file.exists() {
        fs::read_to_string(&file)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    } else {
        HashMap::new()
    };
    map.insert(key, value);
    let json = serde_json::to_string_pretty(&map).map_err(|e| e.to_string())?;
    fs::write(file, json).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_plugins_folder() -> Result<(), String> {
    let root = plugins_root()?;
    #[cfg(windows)]
    {
        std::process::Command::new("explorer.exe")
            .arg(root)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn validate_strict_plugin_id(plugin_id: &str) -> Result<String, String> {
    let safe = validate_plugin_id(plugin_id)?;
    if !safe
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
    {
        return Err("插件 ID 仅支持字母、数字、点(.)、中划线(-)与下划线(_)".to_string());
    }
    Ok(safe)
}

fn copy_dir_recursive(src: &std::path::Path, dst: &std::path::Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    let entries = fs::read_dir(src).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_recursive(&path, &target)?;
        } else {
            fs::copy(&path, &target).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn build_plugin_template_files(
    plugin_id: &str,
    name: &str,
    description: &str,
) -> (String, String) {
    let meta = serde_json::json!({
        "id": plugin_id,
        "name": name,
        "version": "1.0.0",
        "sdkVersion": "1.0",
        "type": "widget",
        "offlineCapable": true,
        "description": description,
        "defaultSize": { "w": 4, "h": 3 },
        "permissions": ["storage:local"],
        "agentTools": [
            {
                "name": "say_hello",
                "description": format!("向「{}」发送问候语并更新卡片显示", name),
                "risk": "safe",
                "paramsHint": "{\"message\":\"你好，星空工作台\"}"
            }
        ]
    });
    let manifest = serde_json::to_string_pretty(&meta).unwrap_or_default();
    let script = format!(
        r#"export async function mount(container, sdk) {{
  let msg = (await sdk.storage.get('message')) || '已就绪，点击下方按钮或通过 AI 助手交互';

  const render = () => {{
    container.innerHTML = `
      <div style="display:flex;flex-direction:column;justify-content:center;align-items:center;height:100%;gap:8px;text-align:center;padding:10px;">
        <div style="font-size:13px;font-weight:600;color:#8ab4ff;">✦ {name}</div>
        <div style="font-size:12px;opacity:.85;word-break:break-all;">${{msg}}</div>
        <button id="stellar-demo-btn" style="padding:4px 10px;border-radius:6px;border:1px solid rgba(138,180,255,.4);background:rgba(138,180,255,.15);color:#eef4ff;cursor:pointer;font-size:11px;">
          记录当前时间
        </button>
      </div>
    `;
    const btn = container.querySelector('#stellar-demo-btn');
    if (btn) {{
      btn.addEventListener('click', async () => {{
        msg = '上次点击：' + new Date().toLocaleTimeString();
        await sdk.storage.set('message', msg);
        render();
      }});
    }}
  }};

  sdk.registerAgentTool?.('say_hello', async (args) => {{
    msg = String(args.message || '你好！');
    await sdk.storage.set('message', msg);
    render();
    return `{name} 已更新显示：${{msg}}`;
  }});

  render();
}}
"#,
        name = name.replace('`', "'").replace('$', "")
    );
    (manifest, script)
}

#[tauri::command]
pub fn create_external_plugin_template(
    plugin_id: String,
    name: String,
    description: String,
) -> Result<ExternalPluginMeta, String> {
    let safe_id = validate_strict_plugin_id(&plugin_id)?;
    let clean_name = name.trim();
    if clean_name.is_empty() {
        return Err("插件名称不能为空".to_string());
    }
    let clean_desc = if description.trim().is_empty() {
        "自定义星空工作台外部插件".to_string()
    } else {
        description.trim().to_string()
    };

    let root = plugins_root()?;
    let target_dir = root.join(&safe_id);
    if target_dir.exists() {
        return Err(format!("插件目录 {} 已存在", safe_id));
    }
    fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;

    let (manifest, script) = build_plugin_template_files(&safe_id, clean_name, &clean_desc);
    fs::write(target_dir.join("manifest.json"), &manifest).map_err(|e| e.to_string())?;
    fs::write(target_dir.join("index.js"), &script).map_err(|e| e.to_string())?;

    serde_json::from_str::<ExternalPluginMeta>(&manifest).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn import_external_plugin_zip(zip_path: String) -> Result<ExternalPluginMeta, String> {
    let src_zip = PathBuf::from(zip_path.trim());
    if !src_zip.exists() || !src_zip.is_file() {
        return Err("所选压缩包文件不存在".to_string());
    }
    if src_zip
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.eq_ignore_ascii_case("zip"))
        != Some(true)
    {
        return Err("仅支持导入 .zip 格式的插件包".to_string());
    }

    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let temp_dir = std::env::temp_dir().join(format!("stellar-plugin-import-{}", ts));
    fs::create_dir_all(&temp_dir).map_err(|e| e.to_string())?;

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let script = format!(
            "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
            src_zip.to_string_lossy().replace('\'', "''"),
            temp_dir.to_string_lossy().replace('\'', "''")
        );
        let output = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-Command", &script])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("解压失败: {e}"))?;
        if !output.status.success() {
            let _ = fs::remove_dir_all(&temp_dir);
            return Err(format!(
                "解压插件包失败: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
    }

    let mut plugin_src = temp_dir.clone();
    if !plugin_src.join("manifest.json").exists() {
        let mut subdirs = Vec::new();
        if let Ok(entries) = fs::read_dir(&temp_dir) {
            for e in entries.flatten() {
                if e.path().is_dir() {
                    subdirs.push(e.path());
                }
            }
        }
        if subdirs.len() == 1 && subdirs[0].join("manifest.json").exists() {
            plugin_src = subdirs[0].clone();
        }
    }

    let manifest_path = plugin_src.join("manifest.json");
    let index_path = plugin_src.join("index.js");
    if !manifest_path.exists() || !index_path.exists() {
        let _ = fs::remove_dir_all(&temp_dir);
        return Err("插件包缺少 manifest.json 或 index.js".to_string());
    }

    let raw_manifest = fs::read_to_string(&manifest_path).map_err(|e| e.to_string())?;
    let meta: ExternalPluginMeta = serde_json::from_str(&raw_manifest).map_err(|e| {
        let _ = fs::remove_dir_all(&temp_dir);
        format!("manifest.json 解析失败: {e}")
    })?;
    let safe_id = validate_strict_plugin_id(&meta.id).inspect_err(|_| {
        let _ = fs::remove_dir_all(&temp_dir);
    })?;

    let root = plugins_root()?;
    let dest_dir = root.join(&safe_id);
    if dest_dir.exists() {
        let _ = fs::remove_dir_all(&dest_dir);
    }
    copy_dir_recursive(&plugin_src, &dest_dir)?;
    let _ = fs::remove_dir_all(&temp_dir);
    Ok(meta)
}

#[tauri::command]
pub fn uninstall_external_plugin(plugin_id: String) -> Result<(), String> {
    let safe_id = validate_strict_plugin_id(&plugin_id)?;
    let root = plugins_root()?;
    let target_dir = root.join(&safe_id);
    if !target_dir.exists() {
        return Err(format!("未找到插件目录 {}", safe_id));
    }
    fs::remove_dir_all(target_dir).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::{build_plugin_template_files, validate_plugin_id, validate_strict_plugin_id, ExternalPluginMeta};

    #[test]
    fn test_validate_plugin_id_blocks_path_traversal() {
        assert!(validate_plugin_id("com.example.hello-star").is_ok());
        assert!(validate_plugin_id("../evil").is_err());
        assert!(validate_plugin_id("a/b").is_err());
        assert!(validate_plugin_id("a\\b").is_err());
        assert!(validate_plugin_id("   ").is_err());
        assert!(validate_strict_plugin_id("com.test.demo_1").is_ok());
        assert!(validate_strict_plugin_id("bad id!").is_err());
    }

    #[test]
    fn test_build_plugin_template_files_produces_valid_manifest() {
        let (manifest, script) =
            build_plugin_template_files("com.test.demo", "测试插件", "这是一个测试插件");
        let parsed: ExternalPluginMeta = serde_json::from_str(&manifest).unwrap();
        assert_eq!(parsed.id, "com.test.demo");
        assert_eq!(parsed.agent_tools.len(), 1);
        assert!(script.contains("registerAgentTool"));
    }
}
