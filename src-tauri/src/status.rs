use crate::config::get_config_dir;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppRuntimeStatus {
    pub launch_at_login_enabled: bool,
    pub context_menu_registered: bool,
    pub is_elevated: bool,
    pub config_directory: String,
    pub is_packaged: bool,
    pub active_radial_backend: String,
}

pub fn get_current_process_status() -> AppRuntimeStatus {
    let config_dir = get_config_dir();

    AppRuntimeStatus {
        launch_at_login_enabled: crate::autostart::is_launch_at_login_enabled(),
        context_menu_registered: crate::shell_menu::is_shell_menu_registered(),
        is_elevated: is_current_process_elevated(),
        config_directory: config_dir.to_string_lossy().to_string(),
        is_packaged: !cfg!(debug_assertions),
        active_radial_backend: "vue".to_string(),
    }
}

pub fn is_current_process_elevated() -> bool {
    #[cfg(target_os = "windows")]
    {
        unsafe { windows::Win32::UI::Shell::IsUserAnAdmin().as_bool() }
    }

    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}
