use crate::desktop_scanner::DesktopItem;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoRouteRule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub extensions: Option<Vec<String>>,
    pub keyword: Option<String>,
    #[serde(default)]
    pub only_dir: Option<bool>,
    pub target_box_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkbenchConfig {
    pub schema_version: u32,
    pub mode: String,
    pub hotkey_enabled: bool,
    pub hotkey: String,
    pub floating_ball_enabled: bool,
    pub auto_start: bool,
    pub restore_native_icons_on_exit: bool,
    pub auto_route_enabled: bool,
    pub auto_route_rules: Vec<AutoRouteRule>,
    pub use_builtin_backdrop: bool,
}

impl Default for WorkbenchConfig {
    fn default() -> Self {
        Self {
            schema_version: 3,
            mode: "desktop-pinned".to_string(),
            hotkey_enabled: true,
            hotkey: "Alt+Space".to_string(),
            floating_ball_enabled: true,
            auto_start: false,
            restore_native_icons_on_exit: true,
            auto_route_enabled: true,
            auto_route_rules: default_auto_route_rules(),
            use_builtin_backdrop: false,
        }
    }
}

fn default_auto_route_rules() -> Vec<AutoRouteRule> {
    vec![
        AutoRouteRule {
            id: "rule-dev".to_string(),
            name: "开发与工程".to_string(),
            enabled: true,
            extensions: None,
            keyword: Some("code|pycharm|git|sourcetree|arduino|keil|ccs|altium|autocad|solidworks|freecad|matlab|proteus|multisim|eda|嘉立创|vmware|mobaxterm|winscp|trae|antigravity|opencode|bambu|creality|串口|xcom|vofa|serial|isp|mcu|aurix|memtool|hmi|guider|sldprt|程序|开发|编程|python|node|docker|zcode|balena|raspberry".to_string()),
            only_dir: None,
            target_box_id: "box-dev".to_string(),
        },
        AutoRouteRule {
            id: "rule-games".to_string(),
            name: "游戏与影音".to_string(),
            enabled: true,
            extensions: None,
            keyword: Some("steam|epic|wegame|5e|完美世界|明日方舟|鹰角|minecraft|plain craft|加速器|watt toolkit|wallpaper|音乐|obs|kook|oopz|game|游戏|网易云|bilibili|potplayer|maa".to_string()),
            only_dir: None,
            target_box_id: "box-games".to_string(),
        },
        AutoRouteRule {
            id: "rule-office".to_string(),
            name: "社交与办公".to_string(),
            enabled: true,
            extensions: None,
            keyword: Some("微信|wechat|qq|edge|chrome|firefox|网盘|翻译|豆包|gemini|deepseek|夸克|学习通|pdf|word|excel|ppt|wps|todesk|向日葵|vnc|大学|文件|笔记|notion|obsidian|飞书|钉钉|腾讯会议|格式工厂".to_string()),
            only_dir: None,
            target_box_id: "box-office".to_string(),
        },
        AutoRouteRule {
            id: "rule-docs".to_string(),
            name: "文档资料".to_string(),
            enabled: true,
            extensions: Some(
                [
                    "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "txt", "md", "csv",
                    "json", "wps", "et", "dps", "sldprt",
                ]
                .into_iter()
                .map(String::from)
                .collect(),
            ),
            keyword: None,
            only_dir: None,
            target_box_id: "box-office".to_string(),
        },
        AutoRouteRule {
            id: "rule-apps".to_string(),
            name: "系统与工具".to_string(),
            enabled: true,
            extensions: Some(
                ["lnk", "exe", "msi", "bat", "cmd", "appref-ms", "url"]
                    .into_iter()
                    .map(String::from)
                    .collect(),
            ),
            keyword: None,
            only_dir: None,
            target_box_id: "box-apps".to_string(),
        },
        AutoRouteRule {
            id: "rule-folders".to_string(),
            name: "桌面文件夹".to_string(),
            enabled: true,
            extensions: None,
            keyword: None,
            only_dir: Some(true),
            target_box_id: "box-office".to_string(),
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GridWidgetPlacement {
    pub id: String,
    pub plugin_id: String,
    pub title: String,
    pub col: u32,
    pub row: u32,
    pub w: u32,
    pub h: u32,
    pub collapsed: Option<bool>,
    pub view_mode: Option<String>,
    pub is_inbox: Option<bool>,
    pub item_paths: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspacePage {
    pub id: String,
    pub name: String,
    pub widgets: Vec<GridWidgetPlacement>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspacesData {
    pub schema_version: u32,
    pub active_workspace_id: String,
    pub workspaces: Vec<WorkspacePage>,
    #[serde(default)]
    pub item_aliases: HashMap<String, String>,
    #[serde(default)]
    pub external_entries: Vec<DesktopItem>,
    #[serde(default)]
    pub seen_paths: Vec<String>,
}

impl Default for WorkspacesData {
    fn default() -> Self {
        Self {
            schema_version: 3,
            active_workspace_id: "ws-main".to_string(),
            item_aliases: HashMap::new(),
            external_entries: Vec::new(),
            seen_paths: Vec::new(),
            workspaces: vec![
                WorkspacePage {
                    id: "ws-main".to_string(),
                    name: "主星域".to_string(),
                    widgets: vec![
                        GridWidgetPlacement {
                            id: "box-dev".to_string(),
                            plugin_id: "com.stellar.icon-box".to_string(),
                            title: "开发与工程".to_string(),
                            col: 1,
                            row: 1,
                            w: 6,
                            h: 5,
                            collapsed: Some(false),
                            view_mode: Some("grid".to_string()),
                            is_inbox: Some(false),
                            item_paths: vec![],
                        },
                        GridWidgetPlacement {
                            id: "box-office".to_string(),
                            plugin_id: "com.stellar.icon-box".to_string(),
                            title: "社交与办公".to_string(),
                            col: 7,
                            row: 1,
                            w: 6,
                            h: 5,
                            collapsed: Some(false),
                            view_mode: Some("grid".to_string()),
                            is_inbox: Some(false),
                            item_paths: vec![],
                        },
                        GridWidgetPlacement {
                            id: "box-games".to_string(),
                            plugin_id: "com.stellar.icon-box".to_string(),
                            title: "游戏与影音".to_string(),
                            col: 1,
                            row: 6,
                            w: 4,
                            h: 4,
                            collapsed: Some(false),
                            view_mode: Some("grid".to_string()),
                            is_inbox: Some(false),
                            item_paths: vec![],
                        },
                        GridWidgetPlacement {
                            id: "box-apps".to_string(),
                            plugin_id: "com.stellar.icon-box".to_string(),
                            title: "系统与工具".to_string(),
                            col: 5,
                            row: 6,
                            w: 5,
                            h: 4,
                            collapsed: Some(false),
                            view_mode: Some("grid".to_string()),
                            is_inbox: Some(false),
                            item_paths: vec![],
                        },
                        GridWidgetPlacement {
                            id: "box-inbox".to_string(),
                            plugin_id: "com.stellar.icon-box".to_string(),
                            title: "星尘收件箱".to_string(),
                            col: 10,
                            row: 6,
                            w: 3,
                            h: 4,
                            collapsed: Some(false),
                            view_mode: Some("grid".to_string()),
                            is_inbox: Some(true),
                            item_paths: vec![],
                        },
                    ],
                },
                WorkspacePage {
                    id: "ws-dev".to_string(),
                    name: "开发星域".to_string(),
                    widgets: vec![GridWidgetPlacement {
                        id: "box-dev-tools".to_string(),
                        plugin_id: "com.stellar.icon-box".to_string(),
                        title: "开发工具".to_string(),
                        col: 1,
                        row: 1,
                        w: 6,
                        h: 6,
                        collapsed: Some(false),
                        view_mode: Some("grid".to_string()),
                        is_inbox: Some(false),
                        item_paths: vec![],
                    }],
                },
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataPathsInfo {
    pub data_dir: String,
    pub is_portable: bool,
}

pub fn resolve_data_dir() -> (PathBuf, bool) {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            if parent.join("portable.flag").exists() {
                return (parent.join("data"), true);
            }
        }
    }
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    (base.join("StellarWorkbench"), false)
}

pub fn ensure_data_dirs() -> Result<(PathBuf, bool), String> {
    let (root, is_portable) = resolve_data_dir();
    for sub in ["icon-cache", "plugins", "backups"] {
        fs::create_dir_all(root.join(sub)).map_err(|e| e.to_string())?;
    }
    Ok((root, is_portable))
}

pub fn icon_cache_dir() -> Result<PathBuf, String> {
    let (root, _) = ensure_data_dirs()?;
    Ok(root.join("icon-cache"))
}

fn atomic_write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())
}

fn read_or_init_json<T: Serialize + for<'de> Deserialize<'de> + Default>(
    path: &Path,
) -> Result<T, String> {
    if path.exists() {
        let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str::<T>(&content).map_err(|e| e.to_string())
    } else {
        let default_val = T::default();
        atomic_write_json(path, &default_val)?;
        Ok(default_val)
    }
}

#[tauri::command]
pub fn get_data_paths() -> Result<DataPathsInfo, String> {
    let (dir, is_portable) = ensure_data_dirs()?;
    Ok(DataPathsInfo {
        data_dir: dir.to_string_lossy().to_string(),
        is_portable,
    })
}

#[tauri::command]
pub fn load_config() -> Result<WorkbenchConfig, String> {
    let (dir, _) = ensure_data_dirs()?;
    let path = dir.join("config.json");
    let mut cfg: WorkbenchConfig = read_or_init_json(&path)?;
    if cfg.schema_version < 3 {
        cfg.schema_version = 3;
        cfg.auto_route_enabled = true;
        let has_smart_rules = cfg
            .auto_route_rules
            .iter()
            .any(|r| matches!(r.id.as_str(), "rule-dev" | "rule-games" | "rule-office"));
        if !has_smart_rules {
            cfg.auto_route_rules = default_auto_route_rules();
        }
        atomic_write_json(&path, &cfg)?;
    }
    Ok(cfg)
}

#[tauri::command]
pub fn save_config(config: WorkbenchConfig) -> Result<(), String> {
    let (dir, _) = ensure_data_dirs()?;
    atomic_write_json(&dir.join("config.json"), &config)
}

#[tauri::command]
pub fn load_workspaces() -> Result<WorkspacesData, String> {
    let (dir, _) = ensure_data_dirs()?;
    let path = dir.join("workspaces.json");
    let mut data: WorkspacesData = read_or_init_json(&path)?;
    if data.schema_version < 3 {
        let all_boxes_empty = data
            .workspaces
            .iter()
            .flat_map(|ws| ws.widgets.iter())
            .filter(|w| !w.is_inbox.unwrap_or(false))
            .all(|w| w.item_paths.is_empty());

        if all_boxes_empty {
            data = WorkspacesData::default();
        } else {
            data.schema_version = 3;
        }
        atomic_write_json(&path, &data)?;
    }
    Ok(data)
}

#[tauri::command]
pub fn save_workspaces(data: WorkspacesData) -> Result<(), String> {
    let (dir, _) = ensure_data_dirs()?;
    atomic_write_json(&dir.join("workspaces.json"), &data)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupBundle {
    pub schema_version: u32,
    pub exported_at_ms: u64,
    pub config: WorkbenchConfig,
    pub workspaces: WorkspacesData,
}

#[tauri::command]
pub fn export_backup_json() -> Result<String, String> {
    let (dir, _) = ensure_data_dirs()?;
    let config = load_config()?;
    let workspaces = load_workspaces()?;
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);

    let bundle = BackupBundle {
        schema_version: 1,
        exported_at_ms: now_ms,
        config,
        workspaces,
    };
    let json = serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())?;
    let backup_file = dir.join("backups").join(format!("backup-{now_ms}.json"));
    fs::write(backup_file, &json).map_err(|e| e.to_string())?;
    Ok(json)
}

#[tauri::command]
pub fn import_backup_json(raw_json: String) -> Result<(), String> {
    let bundle: BackupBundle =
        serde_json::from_str(&raw_json).map_err(|e| format!("Invalid backup JSON: {e}"))?;

    // Save a pre-import safety snapshot before overwriting current files
    let _ = export_backup_json();

    let (dir, _) = ensure_data_dirs()?;
    atomic_write_json(&dir.join("config.json"), &bundle.config)?;
    atomic_write_json(&dir.join("workspaces.json"), &bundle.workspaces)?;
    Ok(())
}
