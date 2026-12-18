use crate::desktop_scanner::DesktopItem;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

fn default_theme_id() -> String {
    "starlight-mist".to_string()
}

fn default_glass_opacity() -> u32 {
    48
}

fn default_glass_blur() -> u32 {
    18
}

fn default_icon_size() -> String {
    "standard".to_string()
}

fn default_font_scale() -> String {
    "standard".to_string()
}

fn default_orb_style() -> String {
    "orb".to_string()
}

fn default_card_radius() -> u32 {
    18
}

fn default_card_shadow() -> u32 {
    35
}

fn default_dock_shadow() -> u32 {
    35
}

fn default_true() -> bool {
    true
}

fn default_starfield_intensity() -> u32 {
    55
}

fn default_workbench_mode() -> String {
    "glass".to_string()
}

fn default_stellar_wallpaper_id() -> String {
    "milky-way".to_string()
}

fn default_search_dirs() -> Vec<String> {
    let mut out = Vec::new();
    for dir in [dirs::desktop_dir(), dirs::document_dir(), dirs::download_dir()]
        .into_iter()
        .flatten()
    {
        if dir.exists() {
            let s = dir.to_string_lossy().to_string();
            if !out.contains(&s) {
                out.push(s);
            }
        }
    }
    out
}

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
    pub hotkey_enabled: bool,
    pub hotkey: String,
    pub floating_ball_enabled: bool,
    pub auto_start: bool,
    #[serde(default = "default_true")]
    pub hide_native_icons_on_start: bool,
    #[serde(default = "default_true")]
    pub fullscreen_quiet_mode: bool,
    #[serde(default = "default_true")]
    pub daily_auto_snapshot: bool,
    pub restore_native_icons_on_exit: bool,
    pub auto_route_enabled: bool,
    pub auto_route_rules: Vec<AutoRouteRule>,
    #[serde(default = "default_true")]
    pub show_clock: bool,
    #[serde(default = "default_true")]
    pub show_dock: bool,
    #[serde(default = "default_search_dirs")]
    pub search_dirs: Vec<String>,
    #[serde(default = "default_theme_id")]
    pub theme_id: String,
    #[serde(default = "default_glass_opacity")]
    pub glass_opacity: u32,
    #[serde(default = "default_glass_blur")]
    pub glass_blur: u32,
    #[serde(default = "default_icon_size")]
    pub icon_size: String,
    #[serde(default)]
    pub orb_x: Option<i32>,
    #[serde(default)]
    pub orb_y: Option<i32>,
    #[serde(default)]
    pub orb_side: Option<String>,
    #[serde(default)]
    pub wallpaper_dim: u32,
    #[serde(default = "default_card_radius")]
    pub card_radius: u32,
    #[serde(default = "default_card_shadow")]
    pub card_shadow: u32,
    #[serde(default = "default_dock_shadow")]
    pub dock_shadow: u32,
    #[serde(default = "default_font_scale")]
    pub font_scale: String,
    #[serde(default = "default_orb_style")]
    pub orb_style: String,
    #[serde(default = "default_true")]
    pub ai_enabled: bool,
    #[serde(default)]
    pub privacy_pin: Option<String>,
    #[serde(default)]
    pub preferred_monitor_index: Option<usize>,
    #[serde(default)]
    pub onboarding_completed: bool,
    #[serde(default)]
    pub minimal_chrome: bool,
    #[serde(default = "default_true")]
    pub starfield_enabled: bool,
    #[serde(default = "default_starfield_intensity")]
    pub starfield_intensity: u32,
    #[serde(default = "default_workbench_mode")]
    pub workbench_mode: String,
    #[serde(default = "default_stellar_wallpaper_id")]
    pub stellar_wallpaper_id: String,
}

impl Default for WorkbenchConfig {
    fn default() -> Self {
        Self {
            schema_version: 5,
            hotkey_enabled: true,
            hotkey: "Alt+Space".to_string(),
            floating_ball_enabled: true,
            auto_start: false,
            hide_native_icons_on_start: true,
            fullscreen_quiet_mode: true,
            daily_auto_snapshot: true,
            restore_native_icons_on_exit: true,
            auto_route_enabled: true,
            auto_route_rules: default_auto_route_rules(),
            show_clock: true,
            show_dock: true,
            search_dirs: default_search_dirs(),
            theme_id: default_theme_id(),
            glass_opacity: default_glass_opacity(),
            glass_blur: default_glass_blur(),
            icon_size: default_icon_size(),
            orb_x: None,
            orb_y: None,
            orb_side: None,
            wallpaper_dim: 0,
            card_radius: default_card_radius(),
            card_shadow: default_card_shadow(),
            dock_shadow: default_dock_shadow(),
            font_scale: default_font_scale(),
            orb_style: default_orb_style(),
            ai_enabled: true,
            privacy_pin: None,
            preferred_monitor_index: None,
            onboarding_completed: false,
            minimal_chrome: false,
            starfield_enabled: true,
            starfield_intensity: 55,
            workbench_mode: "glass".to_string(),
            stellar_wallpaper_id: "milky-way".to_string(),
        }
    }
}

fn default_auto_route_rules() -> Vec<AutoRouteRule> {
    vec![
        AutoRouteRule {
            id: "rule-folders".to_string(),
            name: "桌面文件夹".to_string(),
            enabled: true,
            extensions: None,
            keyword: None,
            only_dir: Some(true),
            target_box_id: "box-quick-files".to_string(),
        },
        AutoRouteRule {
            id: "rule-cad3d".to_string(),
            name: "3D 建模与打印".to_string(),
            enabled: true,
            extensions: None,
            keyword: Some("solidworks|autocad|freecad|bambu|bambu studio|creality|blender|maya|rhino|sketchup|fusion 360|cura|prusaslicer|zbrush|cinema 4d|c4d|3ds max".to_string()),
            only_dir: None,
            target_box_id: "box-cad3d".to_string(),
        },
        AutoRouteRule {
            id: "rule-embedded".to_string(),
            name: "嵌入式与硬件 EDA".to_string(),
            enabled: true,
            extensions: None,
            keyword: Some("keil|altium|嘉立创|lceda|proteus|multisim|arduino|aurix|memtool|stm32|cubeide|cubemx|esp-idf|j-link|st-link|串口|xcom|vofa|sscom|hmi|guider|逐飞|上位机|raspberry|balena|matlab|labview|kicad".to_string()),
            only_dir: None,
            target_box_id: "box-embedded".to_string(),
        },
        AutoRouteRule {
            id: "rule-coding".to_string(),
            name: "编程与 AI 开发".to_string(),
            enabled: true,
            extensions: None,
            keyword: Some("visual studio|vs code|vscode|android studio|pycharm|git|github|sourcetree|trae|antigravity|opencode|zcode|python|nodejs|docker|intellij|idea|webstorm|cursor|windsurf|clion|goland|datagrip|postman|apifox|navicat|dbeaver|finalshell|xshell|mobaxterm".to_string()),
            only_dir: None,
            target_box_id: "box-coding".to_string(),
        },
        AutoRouteRule {
            id: "rule-games".to_string(),
            name: "游戏与启动器".to_string(),
            enabled: true,
            extensions: None,
            keyword: Some("steam|steam://|epic games|wegame|5e|完美世界|明日方舟|鹰角|hmcl|minecraft|plain craft|pcl|maa|genshin|原神|崩坏|星穹铁道|绝区零|鸣潮|英雄联盟|lol|valorant|无畏契约|battle.net|战网|ubisoft|ea app|xbox".to_string()),
            only_dir: None,
            target_box_id: "box-games".to_string(),
        },
        AutoRouteRule {
            id: "rule-media".to_string(),
            name: "影音与辅助".to_string(),
            enabled: true,
            extensions: None,
            keyword: Some("加速器|uu加速器|雷神|watt toolkit|wallpaper|音乐|obs|obs studio|kook|oopz|discord|网易云|qq音乐|酷狗|酷我|bilibili|哔哩哔哩|potplayer|spotify|vlc|格式工厂|剪映|premiere|photoshop|lightroom|after effects|davinci|sunshine|moonlight".to_string()),
            only_dir: None,
            target_box_id: "box-media".to_string(),
        },
        AutoRouteRule {
            id: "rule-daily".to_string(),
            name: "日常通讯与 AI".to_string(),
            enabled: true,
            extensions: None,
            keyword: Some("微信|wechat|qq|tim|edge|chrome|firefox|arc|brave|豆包|gemini|deepseek|chatgpt|claude|kimi|夸克|学习通|网盘|百度网盘|阿里云盘|夸克网盘|翻译|deepl|飞书|钉钉|企业微信|腾讯会议|notion|obsidian|typora|wps|office|word|excel|powerpoint".to_string()),
            only_dir: None,
            target_box_id: "box-daily".to_string(),
        },
        AutoRouteRule {
            id: "rule-docs".to_string(),
            name: "文档与压缩包".to_string(),
            enabled: true,
            extensions: Some(
                [
                    "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "txt", "md", "csv",
                    "json", "wps", "et", "dps", "zip", "rar", "7z", "tar", "gz",
                ]
                .into_iter()
                .map(String::from)
                .collect(),
            ),
            keyword: None,
            only_dir: None,
            target_box_id: "box-docs".to_string(),
        },
        AutoRouteRule {
            id: "rule-sys".to_string(),
            name: "系统与工具".to_string(),
            enabled: true,
            extensions: None,
            keyword: Some("向日葵|todesk|rustdesk|teamviewer|anydesk|everything|listary|7-zip|winrar|bandizip|clash|v2ray|mihomo|flclash|utools|powertoys|snipaste|pixpin|sharex|geek|dism|rufus|cpu-z|gpu-z|hwinfo|aida64|图吧工具箱|火绒|卡巴斯基|任务管理器|控制面板|terminal|powershell|wt".to_string()),
            only_dir: None,
            target_box_id: "box-sys".to_string(),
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
    #[serde(default)]
    pub auto_rollup: Option<bool>,
    pub view_mode: Option<String>,
    pub is_inbox: Option<bool>,
    #[serde(default)]
    pub accent_color: Option<String>,
    #[serde(default)]
    pub locked: Option<bool>,
    #[serde(default)]
    pub mapped_folder_path: Option<String>,
    #[serde(default)]
    pub tab_group_id: Option<String>,
    #[serde(default)]
    pub custom_opacity: Option<u32>,
    #[serde(default)]
    pub box_icon: Option<String>,
    pub item_paths: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowScene {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub targets: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceBackground {
    pub mode: String,
    #[serde(default)]
    pub gradient_id: Option<String>,
    #[serde(default)]
    pub image_path: Option<String>,
    #[serde(default)]
    pub dim: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WidgetBoundsSnapshot {
    pub col: u32,
    pub row: u32,
    pub w: u32,
    pub h: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspacePage {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub accent_color: Option<String>,
    #[serde(default)]
    pub background: Option<WorkspaceBackground>,
    #[serde(default)]
    pub topology_layouts: HashMap<String, HashMap<String, WidgetBoundsSnapshot>>,
    pub widgets: Vec<GridWidgetPlacement>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspacesData {
    pub schema_version: u32,
    pub active_workspace_id: String,
    pub workspaces: Vec<WorkspacePage>,
    #[serde(default)]
    pub workflows: Vec<WorkflowScene>,
    #[serde(default)]
    pub item_aliases: HashMap<String, String>,
    #[serde(default)]
    pub external_entries: Vec<DesktopItem>,
    #[serde(default)]
    pub seen_paths: Vec<String>,
    #[serde(default)]
    pub pinned_paths: Vec<String>,
    #[serde(default)]
    pub launch_counts: HashMap<String, u32>,
    #[serde(default)]
    pub hidden_paths: Vec<String>,
    #[serde(default)]
    pub custom_icons: HashMap<String, String>,
}

fn make_box(
    id: &str,
    title: &str,
    col: u32,
    row: u32,
    w: u32,
    h: u32,
    is_inbox: bool,
) -> GridWidgetPlacement {
    GridWidgetPlacement {
        id: id.to_string(),
        plugin_id: "com.stellar.icon-box".to_string(),
        title: title.to_string(),
        col,
        row,
        w,
        h,
        collapsed: Some(false),
        auto_rollup: Some(false),
        view_mode: Some("grid".to_string()),
        is_inbox: Some(is_inbox),
        accent_color: None,
        locked: Some(false),
        mapped_folder_path: None,
        tab_group_id: None,
        custom_opacity: None,
        box_icon: None,
        item_paths: vec![],
    }
}

impl Default for WorkspacesData {
    fn default() -> Self {
        Self {
            schema_version: 4,
            active_workspace_id: "ws-home".to_string(),
            item_aliases: HashMap::new(),
            external_entries: Vec::new(),
            seen_paths: Vec::new(),
            pinned_paths: Vec::new(),
            launch_counts: HashMap::new(),
            hidden_paths: Vec::new(),
            custom_icons: HashMap::new(),
            workflows: Vec::new(),
            workspaces: vec![
                WorkspacePage {
                    id: "ws-home".to_string(),
                    name: "星穹首页".to_string(),
                    accent_color: None,
                    background: None,
                    topology_layouts: HashMap::new(),
                    widgets: vec![
                        make_box("box-daily", "日常与 AI", 1, 1, 6, 4, false),
                        make_box("box-quick-files", "常用目录与文件", 7, 1, 6, 4, false),
                        make_box("box-inbox", "星尘收件箱", 9, 5, 4, 3, true),
                    ],
                },
                WorkspacePage {
                    id: "ws-engineering".to_string(),
                    name: "工程星域".to_string(),
                    accent_color: None,
                    background: None,
                    topology_layouts: HashMap::new(),
                    widgets: vec![
                        make_box("box-coding", "编程与 AI 开发", 1, 1, 6, 4, false),
                        make_box("box-embedded", "嵌入式与硬件 EDA", 7, 1, 6, 4, false),
                        make_box("box-cad3d", "3D 建模与打印", 1, 5, 6, 4, false),
                        make_box("box-sys", "系统与远程工具", 7, 5, 6, 4, false),
                    ],
                },
                WorkspacePage {
                    id: "ws-fun".to_string(),
                    name: "娱乐星域".to_string(),
                    accent_color: None,
                    background: None,
                    topology_layouts: HashMap::new(),
                    widgets: vec![
                        make_box("box-games", "游戏与启动器", 1, 1, 7, 5, false),
                        make_box("box-media", "影音与辅助", 8, 1, 5, 5, false),
                    ],
                },
                WorkspacePage {
                    id: "ws-files".to_string(),
                    name: "资料星域".to_string(),
                    accent_color: None,
                    background: None,
                    topology_layouts: HashMap::new(),
                    widgets: vec![
                        make_box("box-folders", "文件夹直达", 1, 1, 6, 5, false),
                        make_box("box-docs", "文档与工程文件", 7, 1, 6, 5, false),
                    ],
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
    if path.exists() {
        if let Ok(meta) = fs::metadata(path) {
            if meta.len() > 0 {
                let bak = path.with_extension("json.bak");
                let _ = fs::copy(path, bak);
            }
        }
    }
    fs::rename(&tmp, path).map_err(|e| e.to_string())
}

fn read_or_init_json<T: Serialize + for<'de> Deserialize<'de> + Default>(
    path: &Path,
) -> Result<T, String> {
    if path.exists() {
        if let Ok(content) = fs::read_to_string(path) {
            if let Ok(parsed) = serde_json::from_str::<T>(content.trim_start_matches('\u{feff}')) {
                return Ok(parsed);
            }
        }

        let bak = path.with_extension("json.bak");
        if bak.exists() {
            if let Ok(bak_content) = fs::read_to_string(&bak) {
                if let Ok(parsed) =
                    serde_json::from_str::<T>(bak_content.trim_start_matches('\u{feff}'))
                {
                    let _ = atomic_write_json(path, &parsed);
                    return Ok(parsed);
                }
            }
        }

        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("config");
        let corrupt_path = path.with_file_name(format!("{stem}.corrupt.{ts}.json"));
        let _ = fs::rename(path, corrupt_path);
        if let Some(parent) = path.parent() {
            let backups_dir = parent.join("backups");
            let _ = fs::create_dir_all(&backups_dir);
            let _ = fs::write(backups_dir.join("recovery-needed.flag"), b"1");
        }
    }

    let default_val = T::default();
    atomic_write_json(path, &default_val)?;
    Ok(default_val)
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
    if cfg.schema_version < 4 {
        cfg.schema_version = 4;
        cfg.auto_route_enabled = true;
        cfg.show_clock = true;
        if cfg.search_dirs.is_empty() {
            cfg.search_dirs = default_search_dirs();
        }
        cfg.auto_route_rules = default_auto_route_rules();
        atomic_write_json(&path, &cfg)?;
    }
    Ok(cfg)
}

pub fn save_config_to_disk(config: &WorkbenchConfig) -> Result<(), String> {
    let (dir, _) = ensure_data_dirs()?;
    atomic_write_json(&dir.join("config.json"), config)
}

#[tauri::command]
pub fn save_config(app: tauri::AppHandle, config: WorkbenchConfig) -> Result<(), String> {
    use tauri::Emitter;
    save_config_to_disk(&config)?;
    let _ = app.emit("stellar://config-updated", &config);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_or_init_json_handles_bom_backup_and_corrupt_recovery() {
        let base = std::env::temp_dir().join(format!("stellar_storage_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();

        let cfg_path = base.join("config.json");
        let mut cfg = WorkbenchConfig::default();
        cfg.hotkey = "Ctrl+Alt+Space".to_string();
        atomic_write_json(&cfg_path, &cfg).unwrap();

        // 1. UTF-8 BOM tolerance
        let raw = fs::read_to_string(&cfg_path).unwrap();
        fs::write(&cfg_path, format!("\u{feff}{raw}")).unwrap();
        let loaded: WorkbenchConfig = read_or_init_json(&cfg_path).unwrap();
        assert_eq!(loaded.hotkey, "Ctrl+Alt+Space");

        // 2. Write a second time so .json.bak exists, then corrupt primary -> recovers from .bak
        cfg.hotkey = "Alt+Q".to_string();
        atomic_write_json(&cfg_path, &cfg).unwrap();
        fs::write(&cfg_path, "{broken json").unwrap();
        let recovered: WorkbenchConfig = read_or_init_json(&cfg_path).unwrap();
        assert_eq!(recovered.hotkey, "Ctrl+Alt+Space");

        // 3. Corrupt both primary and backup -> quarantines primary and falls back to default
        fs::write(&cfg_path, "{broken json").unwrap();
        fs::write(cfg_path.with_extension("json.bak"), "{also broken").unwrap();
        let fallback: WorkbenchConfig = read_or_init_json(&cfg_path).unwrap();
        assert_eq!(fallback.hotkey, "Alt+Space");
        let has_corrupt = fs::read_dir(&base)
            .unwrap()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().contains(".corrupt."));
        assert!(has_corrupt);

        let _ = fs::remove_dir_all(&base);
    }
}

#[tauri::command]
pub fn load_workspaces() -> Result<WorkspacesData, String> {
    let (dir, _) = ensure_data_dirs()?;
    let path = dir.join("workspaces.json");
    let mut data: WorkspacesData = read_or_init_json(&path)?;
    if data.schema_version < 4 {
        let mut upgraded = WorkspacesData::default();
        upgraded.item_aliases = data.item_aliases;
        upgraded.external_entries = data.external_entries;
        upgraded.pinned_paths = data.pinned_paths;
        upgraded.launch_counts = data.launch_counts;
        upgraded.hidden_paths = data.hidden_paths;
        upgraded.custom_icons = data.custom_icons;
        data = upgraded;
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
        schema_version: 4,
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
        serde_json::from_str(raw_json.trim_start_matches('\u{feff}'))
            .map_err(|e| format!("Invalid backup JSON: {e}"))?;

    let _ = export_backup_json();

    let (dir, _) = ensure_data_dirs()?;
    atomic_write_json(&dir.join("config.json"), &bundle.config)?;
    atomic_write_json(&dir.join("workspaces.json"), &bundle.workspaces)?;
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheStats {
    pub icon_cache_bytes: u64,
    pub clipboard_cache_bytes: u64,
    pub total_files: usize,
}

fn dir_size_and_count(dir: &Path) -> (u64, usize) {
    let Ok(rd) = fs::read_dir(dir) else {
        return (0, 0);
    };
    let mut bytes = 0u64;
    let mut count = 0usize;
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_file() {
            if let Ok(meta) = entry.metadata() {
                bytes += meta.len();
                count += 1;
            }
        }
    }
    (bytes, count)
}

pub fn prune_cache_dir(dir: &Path, max_age_days: u64, max_bytes: u64) -> (usize, u64) {
    let Ok(rd) = fs::read_dir(dir) else {
        return (0, 0);
    };
    let now = std::time::SystemTime::now();
    let max_age = std::time::Duration::from_secs(max_age_days.saturating_mul(86400));
    let mut kept: Vec<(PathBuf, u64, std::time::SystemTime)> = Vec::new();
    let mut deleted = 0usize;
    let mut freed = 0u64;

    for entry in rd.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let len = meta.len();
        let mtime = meta.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH);
        let expired = now
            .duration_since(mtime)
            .map(|age| age > max_age)
            .unwrap_or(false);
        if expired {
            if fs::remove_file(&p).is_ok() {
                deleted += 1;
                freed += len;
            }
        } else {
            kept.push((p, len, mtime));
        }
    }

    let mut total_bytes: u64 = kept.iter().map(|(_, l, _)| *l).sum();
    if total_bytes > max_bytes {
        kept.sort_by_key(|(_, _, mtime)| *mtime);
        for (p, len, _) in kept {
            if total_bytes <= max_bytes {
                break;
            }
            if fs::remove_file(&p).is_ok() {
                deleted += 1;
                freed += len;
                total_bytes = total_bytes.saturating_sub(len);
            }
        }
    }
    (deleted, freed)
}

#[tauri::command]
pub fn get_cache_stats() -> Result<CacheStats, String> {
    let (dir, _) = ensure_data_dirs()?;
    let (icon_bytes, icon_count) = dir_size_and_count(&dir.join("icon-cache"));
    let (clip_bytes, clip_count) = dir_size_and_count(&dir.join("clipboard-cache"));
    Ok(CacheStats {
        icon_cache_bytes: icon_bytes,
        clipboard_cache_bytes: clip_bytes,
        total_files: icon_count + clip_count,
    })
}

#[tauri::command]
pub fn clear_app_caches() -> Result<u64, String> {
    let (dir, _) = ensure_data_dirs()?;
    let (_, freed_icons) = prune_cache_dir(&dir.join("icon-cache"), 0, 0);
    let (_, freed_clip) = prune_cache_dir(&dir.join("clipboard-cache"), 0, 0);
    Ok(freed_icons + freed_clip)
}

#[cfg(test)]
mod cache_tests {
    use super::prune_cache_dir;
    use std::fs;

    #[test]
    fn test_prune_cache_dir_respects_max_bytes() {
        let base = std::env::temp_dir().join(format!("sw_cache_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();

        let f1 = base.join("old.bin");
        fs::write(&f1, vec![1u8; 60]).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(30));
        let f2 = base.join("new.bin");
        fs::write(&f2, vec![2u8; 60]).unwrap();

        let (deleted, freed) = prune_cache_dir(&base, 30, 80);
        assert_eq!(deleted, 1);
        assert_eq!(freed, 60);
        assert!(!f1.exists());
        assert!(f2.exists());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn test_validate_snapshot_filename_blocks_traversal() {
        assert!(super::validate_snapshot_filename("backup-1700000000000.json"));
        assert!(!super::validate_snapshot_filename("../config.json"));
        assert!(!super::validate_snapshot_filename("backup-123/evil.json"));
        assert!(!super::validate_snapshot_filename("other.json"));
    }

    #[test]
    fn test_build_migration_bundle_strips_local_paths_and_keeps_web_entries() {
        let mut cfg = super::WorkbenchConfig::default();
        cfg.privacy_pin = Some("9999".to_string());
        cfg.search_dirs = vec!["D:\\Secret".to_string()];

        let mut ws = super::WorkspacesData::default();
        ws.external_entries.push(crate::desktop_scanner::DesktopItem {
            path: "https://github.com".to_string(),
            name: "GitHub".to_string(),
            extension: "url".to_string(),
            source: "external_ref".to_string(),
            is_dir: false,
            modified_ms: 0,
            target_path: None,
            icon_data_url: None,
        });
        ws.external_entries.push(crate::desktop_scanner::DesktopItem {
            path: "C:\\Local\\app.exe".to_string(),
            name: "LocalApp".to_string(),
            extension: "exe".to_string(),
            source: "external_ref".to_string(),
            is_dir: false,
            modified_ms: 0,
            target_path: None,
            icon_data_url: None,
        });
        ws.workspaces[0].widgets[0].item_paths = vec![
            "https://github.com".to_string(),
            "C:\\Local\\app.exe".to_string(),
        ];

        let bundle = super::build_migration_bundle(&cfg, &ws);
        assert!(bundle.config.privacy_pin.is_none());
        assert!(bundle.config.search_dirs.is_empty());
        assert_eq!(bundle.workspaces.external_entries.len(), 1);
        assert_eq!(bundle.workspaces.external_entries[0].path, "https://github.com");
        assert_eq!(
            bundle.workspaces.workspaces[0].widgets[0].item_paths,
            vec!["https://github.com".to_string()]
        );
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotInfo {
    pub filename: String,
    pub created_at_ms: u64,
    pub size_bytes: u64,
}

pub(crate) fn validate_snapshot_filename(filename: &str) -> bool {
    !filename.is_empty()
        && !filename.contains('/')
        && !filename.contains('\\')
        && !filename.contains("..")
        && filename.starts_with("backup-")
        && filename.ends_with(".json")
}

#[tauri::command]
pub fn list_snapshot_backups() -> Result<Vec<SnapshotInfo>, String> {
    let (dir, _) = ensure_data_dirs()?;
    let backups_dir = dir.join("backups");
    let Ok(rd) = fs::read_dir(&backups_dir) else {
        return Ok(Vec::new());
    };
    let mut items = Vec::new();
    for entry in rd.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if !validate_snapshot_filename(&name) {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let ts_from_name = name
            .strip_prefix("backup-")
            .and_then(|s| s.strip_suffix(".json"))
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or_else(|| {
                meta.modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0)
            });
        items.push(SnapshotInfo {
            filename: name,
            created_at_ms: ts_from_name,
            size_bytes: meta.len(),
        });
    }
    items.sort_by(|a, b| b.created_at_ms.cmp(&a.created_at_ms));
    items.truncate(10);
    Ok(items)
}

#[tauri::command]
pub fn create_snapshot_backup() -> Result<SnapshotInfo, String> {
    let _ = export_backup_json()?;
    let (dir, _) = ensure_data_dirs()?;
    let backups_dir = dir.join("backups");
    let mut all = list_snapshot_backups_all(&backups_dir);
    if all.len() > 10 {
        for old in all.drain(10..) {
            let _ = fs::remove_file(backups_dir.join(&old.filename));
        }
    }
    all.into_iter()
        .next()
        .ok_or_else(|| "创建快照失败".to_string())
}

fn list_snapshot_backups_all(backups_dir: &Path) -> Vec<SnapshotInfo> {
    let Ok(rd) = fs::read_dir(backups_dir) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for entry in rd.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if !validate_snapshot_filename(&name) {
            continue;
        }
        if let Ok(meta) = entry.metadata() {
            let ts = name
                .strip_prefix("backup-")
                .and_then(|s| s.strip_suffix(".json"))
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            items.push(SnapshotInfo {
                filename: name,
                created_at_ms: ts,
                size_bytes: meta.len(),
            });
        }
    }
    items.sort_by(|a, b| b.created_at_ms.cmp(&a.created_at_ms));
    items
}

#[tauri::command]
pub fn restore_snapshot_backup(filename: String) -> Result<(), String> {
    if !validate_snapshot_filename(&filename) {
        return Err("非法快照文件名".to_string());
    }
    let (dir, _) = ensure_data_dirs()?;
    let target = dir.join("backups").join(&filename);
    if !target.exists() {
        return Err("快照文件不存在".to_string());
    }
    let raw = fs::read_to_string(&target).map_err(|e| format!("读取快照失败: {e}"))?;
    import_backup_json(raw)
}

#[tauri::command]
pub fn delete_snapshot_backup(filename: String) -> Result<(), String> {
    if !validate_snapshot_filename(&filename) {
        return Err("非法快照文件名".to_string());
    }
    let (dir, _) = ensure_data_dirs()?;
    let target = dir.join("backups").join(&filename);
    if target.exists() {
        fs::remove_file(&target).map_err(|e| format!("删除快照失败: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn check_recovery_prompt() -> Result<Option<SnapshotInfo>, String> {
    let (dir, _) = ensure_data_dirs()?;
    let flag = dir.join("backups").join("recovery-needed.flag");
    if !flag.exists() {
        return Ok(None);
    }
    let list = list_snapshot_backups()?;
    Ok(list.into_iter().next())
}

#[tauri::command]
pub fn dismiss_recovery_prompt() -> Result<(), String> {
    let (dir, _) = ensure_data_dirs()?;
    let flag = dir.join("backups").join("recovery-needed.flag");
    if flag.exists() {
        let _ = fs::remove_file(flag);
    }
    Ok(())
}

pub fn maybe_create_daily_snapshot() {
    let Ok(cfg) = load_config() else {
        return;
    };
    if !cfg.daily_auto_snapshot {
        return;
    }
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let twenty_hours_ms = 20 * 3600 * 1000;
    let should_create = match list_snapshot_backups() {
        Ok(list) => list
            .first()
            .map(|latest| now_ms.saturating_sub(latest.created_at_ms) >= twenty_hours_ms)
            .unwrap_or(true),
        Err(_) => true,
    };
    if should_create {
        let _ = create_snapshot_backup();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationBundle {
    pub schema_version: u32,
    pub app_version: String,
    pub exported_at_ms: u64,
    pub config: WorkbenchConfig,
    pub workspaces: WorkspacesData,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationImportReport {
    pub workspaces_count: usize,
    pub kept_web_entries: usize,
    pub filtered_local_paths: usize,
}

fn is_web_url(path: &str) -> bool {
    let lower = path.trim().to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

pub(crate) fn build_migration_bundle(cfg: &WorkbenchConfig, ws: &WorkspacesData) -> MigrationBundle {
    let mut next_cfg = cfg.clone();
    next_cfg.privacy_pin = None;
    next_cfg.search_dirs = Vec::new();
    next_cfg.orb_x = None;
    next_cfg.orb_y = None;
    next_cfg.preferred_monitor_index = None;

    let mut next_ws = ws.clone();
    next_ws.external_entries.retain(|e| is_web_url(&e.path));
    next_ws.seen_paths.clear();
    next_ws.hidden_paths.clear();
    next_ws.launch_counts.clear();
    next_ws.custom_icons.clear();
    next_ws.item_aliases.clear();
    for page in &mut next_ws.workspaces {
        page.topology_layouts.clear();
        for w in &mut page.widgets {
            w.mapped_folder_path = None;
            w.item_paths.retain(|p| is_web_url(p));
        }
    }

    let exported_at_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);

    MigrationBundle {
        schema_version: 1,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        exported_at_ms,
        config: next_cfg,
        workspaces: next_ws,
    }
}

#[tauri::command]
pub fn export_migration_bundle() -> Result<String, String> {
    let (dir, _) = ensure_data_dirs()?;
    let cfg = load_config()?;
    let ws = load_workspaces()?;
    let bundle = build_migration_bundle(&cfg, &ws);
    let out_path = dir.join("backups").join(format!(
        "migration-v{}-{}.json",
        bundle.app_version, bundle.exported_at_ms
    ));
    let json = serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())?;
    fs::write(&out_path, json).map_err(|e| format!("写入迁移包失败: {e}"))?;
    let out_str = out_path.to_string_lossy().to_string();
    let _ = crate::launcher::reveal_in_explorer(out_str.clone());
    Ok(out_str)
}

#[tauri::command]
pub fn import_migration_bundle(raw_json: String) -> Result<MigrationImportReport, String> {
    let mut bundle: MigrationBundle =
        serde_json::from_str(raw_json.trim_start_matches('\u{feff}'))
            .map_err(|e| format!("无效的迁移包 JSON: {e}"))?;

    let _ = export_backup_json();

    let current_cfg = load_config().unwrap_or_default();
    bundle.config.search_dirs = current_cfg.search_dirs;

    let mut filtered_local_paths = 0usize;
    let mut kept_web_entries = 0usize;
    bundle.workspaces.external_entries.retain(|e| {
        if is_web_url(&e.path) || Path::new(&e.path).exists() {
            if is_web_url(&e.path) {
                kept_web_entries += 1;
            }
            true
        } else {
            filtered_local_paths += 1;
            false
        }
    });
    for page in &mut bundle.workspaces.workspaces {
        for w in &mut page.widgets {
            w.item_paths.retain(|p| {
                if is_web_url(p) || Path::new(p).exists() {
                    true
                } else {
                    filtered_local_paths += 1;
                    false
                }
            });
        }
    }

    let (dir, _) = ensure_data_dirs()?;
    atomic_write_json(&dir.join("config.json"), &bundle.config)?;
    atomic_write_json(&dir.join("workspaces.json"), &bundle.workspaces)?;

    Ok(MigrationImportReport {
        workspaces_count: bundle.workspaces.workspaces.len(),
        kept_web_entries,
        filtered_local_paths,
    })
}
