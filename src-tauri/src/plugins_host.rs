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

#[cfg(test)]
mod tests {
    use super::validate_plugin_id;

    #[test]
    fn test_validate_plugin_id_blocks_path_traversal() {
        assert!(validate_plugin_id("com.example.hello-star").is_ok());
        assert!(validate_plugin_id("../evil").is_err());
        assert!(validate_plugin_id("a/b").is_err());
        assert!(validate_plugin_id("a\\b").is_err());
        assert!(validate_plugin_id("   ").is_err());
    }
}
