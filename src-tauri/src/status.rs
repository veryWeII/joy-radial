use crate::config::{get_config_dir, read_json_file, AppSettings};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppRuntimeStatus {
    pub launch_at_login_enabled: bool,
    pub is_elevated: bool,
    pub config_directory: String,
    pub is_packaged: bool,
    pub active_radial_backend: String,
}

pub fn get_current_process_status() -> AppRuntimeStatus {
    let config_dir = get_config_dir();
    let appdata_settings_path = config_dir.join("app-settings.json");
    let root_settings_path = std::env::current_dir()
        .unwrap_or_else(|_| std::path::PathBuf::from("."))
        .join("app-settings.json");
    let app_settings: AppSettings = read_json_file(&appdata_settings_path)
        .or_else(|| read_json_file(&root_settings_path))
        .unwrap_or_default();

    AppRuntimeStatus {
        launch_at_login_enabled: app_settings.launch_at_login,
        is_elevated: is_process_elevated(),
        config_directory: config_dir.to_string_lossy().to_string(),
        is_packaged: !cfg!(debug_assertions),
        active_radial_backend: "vue".to_string(),
    }
}
fn is_process_elevated() -> bool {
    #[cfg(target_os = "windows")]
    {
        unsafe { windows::Win32::UI::Shell::IsUserAnAdmin().as_bool() }
    }

    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}
