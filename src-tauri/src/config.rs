use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default)]
    pub launch_at_login: bool,
    #[serde(default)]
    pub start_minimized: bool,
    #[serde(default = "default_true")]
    pub close_to_tray: bool,
    #[serde(default)]
    pub run_as_admin: bool,
    #[serde(default)]
    pub context_menu_integration: bool,
    #[serde(default = "default_backend")]
    pub radial_backend: String,
    #[serde(default = "default_performance_mode")]
    pub performance_mode: String,
    #[serde(default)]
    pub enable_debug_log: bool,
    #[serde(default = "default_one")]
    pub wheel_scale: f64,
    #[serde(default = "default_one")]
    pub active_segment_growth_scale: f64,
    #[serde(default = "default_wheel_open_mode")]
    pub wheel_open_mode: String,
    #[serde(default)]
    pub fixed_wheel_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub physics: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native: Option<serde_json::Value>,
}

fn default_true() -> bool {
    true
}
fn default_backend() -> String {
    "tauri".to_string()
}
fn default_performance_mode() -> String {
    "balanced".to_string()
}
fn default_one() -> f64 {
    1.0
}
fn default_wheel_open_mode() -> String {
    "last".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            launch_at_login: false,
            start_minimized: false,
            close_to_tray: true,
            run_as_admin: false,
            context_menu_integration: false,
            radial_backend: default_backend(),
            performance_mode: default_performance_mode(),
            enable_debug_log: false,
            wheel_scale: 1.0,
            active_segment_growth_scale: 1.0,
            wheel_open_mode: default_wheel_open_mode(),
            fixed_wheel_id: String::new(),
            physics: None,
            native: None,
        }
    }
}

pub fn get_config_dir() -> PathBuf {
    let mut dir = dirs_next::data_dir().unwrap_or_else(|| PathBuf::from("."));
    dir.push("joy-radial");
    if !dir.exists() {
        let _ = fs::create_dir_all(&dir);
    }
    // 若旧目录存在，自动兼容迁移旧配置文件
    let mut old_dir = dirs_next::data_dir().unwrap_or_else(|| PathBuf::from("."));
    old_dir.push("radial-joystick-helper");
    if old_dir.exists() && old_dir.is_dir() {
        if let Ok(entries) = fs::read_dir(&old_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    if let Some(file_name) = path.file_name() {
                        let dest = dir.join(file_name);
                        if !dest.exists() {
                            let _ = fs::copy(&path, &dest);
                        }
                    }
                }
            }
        }
    }
    dir
}

/// 返回图标缓存目录（`<config_dir>/icons`），不存在时自动创建。
pub fn get_icons_dir() -> PathBuf {
    let dir = get_config_dir().join("icons");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn get_log_file_path() -> PathBuf {
    match dirs_next::data_dir() {
        Some(_) => {
            let mut dir = get_config_dir();
            dir.push("app.log");
            dir
        }
        None => PathBuf::from("app.log"),
    }
}

fn ensure_log_size_limit(path: &Path) {
    const MAX_SIZE: u64 = 1024 * 1024; // 1MB 上限
    if let Ok(meta) = fs::metadata(path) {
        if meta.len() >= MAX_SIZE {
            if let Ok(bytes) = fs::read(path) {
                let content = String::from_utf8_lossy(&bytes);
                let lines: Vec<&str> = content.lines().collect();
                // 超过 1MB 时，保留最新的 2000 行
                let keep_count = 2000.min(lines.len());
                let start_idx = lines.len().saturating_sub(keep_count);
                let truncated = lines[start_idx..].join("\n");
                let mut new_content = truncated;
                if !new_content.is_empty() {
                    new_content.push('\n');
                }
                let _ = fs::write(path, new_content);
            }
        }
    }
}

fn write_to_log_file(path: &Path, line: &str) {
    ensure_log_size_limit(path);
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = std::io::Write::write_all(&mut file, line.as_bytes());
    }
}

pub fn append_log(level: &str, msg: &str) {
    let timestamp = chrono_local();
    let line = format!("[{}] [{}] {}\n", timestamp, level, msg);

    // 统一写入 %APPDATA%\joy-radial\app.log（仅无法获取 AppData 时由 get_log_file_path 兜底当前目录）
    let path = get_log_file_path();
    write_to_log_file(&path, &line);
}

fn chrono_local() -> String {
    use std::time::SystemTime;
    if let Ok(duration) = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH) {
        let secs = duration.as_secs();
        let millis = duration.subsec_millis();
        let s = secs % 86400;
        let hours = (s / 3600 + 8) % 24; // UTC+8
        let mins = (s % 3600) / 60;
        let seconds = s % 60;
        format!("{:02}:{:02}:{:02}.{:03}", hours, mins, seconds, millis)
    } else {
        "00:00:00.000".to_string()
    }
}

pub fn read_json_file<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    if !path.exists() {
        return None;
    }
    let content = fs::read_to_string(path).ok()?;
    serde_json::from_str(&content).ok()
}

pub fn write_json_file<T: serde::Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let content = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    fs::write(path, content).map_err(|e| e.to_string())
}

pub fn get_user_menu_config() -> serde_json::Value {
    let dir = get_config_dir();
    let appdata_user_path = dir.join("user-config.json");
    let root_user_path = PathBuf::from("user-config.json");

    read_json_file(&appdata_user_path)
        .or_else(|| read_json_file(&root_user_path))
        .unwrap_or_else(|| {
            serde_json::json!({
                "wheels": [
                    {
                        "name": "主轮盘",
                        "themeId": "midnight",
                        "segments": [
                            { "label": "复制", "items": [{ "name": "复制", "type": "PASTE_TEXT", "text": "Copy" }] },
                            { "label": "粘贴", "items": [{ "name": "粘贴", "type": "PASTE_TEXT", "text": "Paste" }] },
                            { "label": "撤销", "items": [{ "name": "撤销", "type": "PASTE_TEXT", "text": "Undo" }] },
                            { "label": "保存", "items": [{ "name": "保存", "type": "PASTE_TEXT", "text": "Save" }] }
                        ]
                    }
                ],
                "activeWheelIndex": 0
            })
        })
}

pub fn save_user_menu_config(user_config: &serde_json::Value) -> Result<(), String> {
    let dir = get_config_dir();
    let appdata_user_path = dir.join("user-config.json");
    write_json_file(&appdata_user_path, user_config)?;

    let root_user_path = PathBuf::from("user-config.json");
    if root_user_path.exists() {
        let _ = write_json_file(&root_user_path, user_config);
    }
    Ok(())
}

pub fn load_app_settings() -> AppSettings {
    let dir = get_config_dir();
    let appdata_settings_path = dir.join("app-settings.json");
    let root_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let root_settings_path = root_dir.join("app-settings.json");

    read_json_file(&appdata_settings_path)
        .or_else(|| read_json_file(&root_settings_path))
        .unwrap_or_default()
}

pub fn get_full_app_config() -> serde_json::Value {
    let dir = get_config_dir();
    let appdata_user_path = dir.join("user-config.json");
    let appdata_theme_path = dir.join("theme-config.json");

    let root_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let root_user_path = root_dir.join("user-config.json");
    let root_theme_path = root_dir.join("theme-config.json");

    let user_config: serde_json::Value = read_json_file(&appdata_user_path)
        .or_else(|| read_json_file(&root_user_path))
        .unwrap_or_else(|| {
            serde_json::json!({
                "wheels": [
                    {
                        "name": "主轮盘",
                        "themeId": "midnight",
                        "segments": [
                            { "label": "复制", "items": [{ "name": "复制", "type": "PASTE_TEXT", "text": "Copy" }] },
                            { "label": "粘贴", "items": [{ "name": "粘贴", "type": "PASTE_TEXT", "text": "Paste" }] },
                            { "label": "撤销", "items": [{ "name": "撤销", "type": "PASTE_TEXT", "text": "Undo" }] },
                            { "label": "保存", "items": [{ "name": "保存", "type": "PASTE_TEXT", "text": "Save" }] }
                        ]
                    }
                ],
                "activeWheelIndex": 0
            })
        });

    let theme_config: serde_json::Value = read_json_file(&appdata_theme_path)
        .or_else(|| read_json_file(&root_theme_path))
        .unwrap_or_else(|| {
            serde_json::json!({
                "defaultPresetId": "midnight",
                "defaultSkinId": "frosted-glass",
                "presets": [],
                "skinPresets": []
            })
        });

    let app_settings = load_app_settings();

    serde_json::json!({
        "menuConfig": user_config,
        "themeConfig": theme_config,
        "appSettings": app_settings
    })
}

pub fn normalize_cli_target_path(raw: &str) -> PathBuf {
    let mut s = raw.trim().to_string();
    if let Some(rest) = s.strip_prefix(r"\\?\") {
        s = rest.to_string();
    }

    // 防御性修正：剥离成对引号或因旧版 "%V" 盘符根目录转义残留的末尾引号（如 `D:"`）
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        s = s[1..s.len() - 1].to_string();
    } else if s.ends_with('"') {
        s.pop();
    }

    // 处理 `%V\.` 展开产生的 `\.` / `/.` 结尾（含盘符根目录 `D:\\.` -> `D:\`，普通目录 `D:\foo\.` -> `D:\foo`）
    if s.ends_with(r"\.") || s.ends_with("/.") {
        s.pop();
        while s.ends_with('\\') || s.ends_with('/') {
            let is_drive_root = s.len() == 3
                && s.as_bytes()[0].is_ascii_alphabetic()
                && s.as_bytes()[1] == b':';
            if is_drive_root {
                break;
            }
            s.pop();
        }
    }

    if s.len() == 2 && s.as_bytes()[0].is_ascii_alphabetic() && s.as_bytes()[1] == b':' {
        s.push('\\');
    } else if s.len() == 3
        && s.as_bytes()[0].is_ascii_alphabetic()
        && s.as_bytes()[1] == b':'
        && s.as_bytes()[2] == b'/'
    {
        s.pop();
        s.push('\\');
    }

    PathBuf::from(s)
}

pub fn append_path_to_user_config(path: &Path) -> Result<(String, String), String> {
    let normalized = normalize_cli_target_path(&path.to_string_lossy());
    let path = normalized.as_path();
    let clean_path_str = path.to_string_lossy().to_string();

    let (item_name, item) = if path.is_dir() {
        let dir_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(&clean_path_str)
            .to_string();
        let item = serde_json::json!({
            "name": dir_name,
            "icon": "📁",
            "type": "OPEN_PATH",
            "path": clean_path_str
        });
        (dir_name, item)
    } else {
        let is_exe = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("exe"))
            .unwrap_or(false);

        if is_exe {
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("应用程序")
                .to_string();
            let file_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("program.exe")
                .to_string();
            let item = serde_json::json!({
                "name": stem,
                "icon": "🚀",
                "type": "ACTIVATE_OR_LAUNCH",
                "processName": file_name,
                "path": clean_path_str
            });
            (stem, item)
        } else {
            let file_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .filter(|s| !s.is_empty())
                .unwrap_or(&clean_path_str)
                .to_string();
            let item = serde_json::json!({
                "name": file_name,
                "icon": "📄",
                "type": "OPEN_PATH",
                "path": clean_path_str
            });
            (file_name, item)
        }
    };

    let mut user_config = get_user_menu_config();
    let wheels = user_config
        .get_mut("wheels")
        .and_then(|w| w.as_array_mut())
        .ok_or_else(|| "user-config.json 中未找到有效的 wheels 数组".to_string())?;

    if wheels.is_empty() {
        wheels.push(serde_json::json!({
            "name": "主轮盘",
            "themeId": "midnight",
            "segments": [
                { "label": item_name, "items": [item] }
            ]
        }));
    } else {
        let first_wheel = &mut wheels[0];
        let segments = first_wheel
            .get_mut("segments")
            .and_then(|s| s.as_array_mut())
            .ok_or_else(|| "第一轮盘中未找到有效的 segments 数组".to_string())?;

        let mut inserted = false;
        // 寻找首个 items 为空的槽位
        for segment in segments.iter_mut() {
            let is_empty = segment
                .get("items")
                .and_then(|it| it.as_array())
                .map_or(true, |arr| arr.is_empty());
            if is_empty {
                segment["label"] = serde_json::json!(item_name);
                segment["items"] = serde_json::json!([item.clone()]);
                inserted = true;
                break;
            }
        }

        // 若全满则追加到扇区 0
        if !inserted {
            if !segments.is_empty() {
                if let Some(items) = segments[0].get_mut("items").and_then(|it| it.as_array_mut()) {
                    items.push(item);
                } else {
                    segments[0]["items"] = serde_json::json!([item]);
                }
                if segments[0].get("label").and_then(|l| l.as_str()) == Some("空") {
                    segments[0]["label"] = serde_json::json!(item_name);
                }
            } else {
                segments.push(serde_json::json!({
                    "label": item_name,
                    "items": [item]
                }));
            }
        }
    }

    save_user_menu_config(&user_config)?;
    Ok((item_name, clean_path_str))
}

#[cfg(test)]
mod tests {
    use super::normalize_cli_target_path;
    use std::path::PathBuf;

    #[test]
    fn normalize_cli_target_path_handles_drive_roots_and_dots() {
        assert_eq!(normalize_cli_target_path(r"D:\."), PathBuf::from(r"D:\"));
        assert_eq!(normalize_cli_target_path(r"D:\\."), PathBuf::from(r"D:\"));
        assert_eq!(normalize_cli_target_path(r"D:\"), PathBuf::from(r"D:\"));
        assert_eq!(normalize_cli_target_path(r#"D:""#), PathBuf::from(r"D:\"));
        assert_eq!(normalize_cli_target_path(r"D:/."), PathBuf::from(r"D:\"));
    }

    #[test]
    fn normalize_cli_target_path_handles_nested_and_spaced_dirs() {
        assert_eq!(
            normalize_cli_target_path(r"C:\Users\demo\."),
            PathBuf::from(r"C:\Users\demo")
        );
        assert_eq!(
            normalize_cli_target_path(r"C:\My Folder\."),
            PathBuf::from(r"C:\My Folder")
        );
        assert_eq!(
            normalize_cli_target_path(r#""C:\My Folder\.""#),
            PathBuf::from(r"C:\My Folder")
        );
        assert_eq!(
            normalize_cli_target_path(r"\\?\D:\."),
            PathBuf::from(r"D:\")
        );
    }
}
