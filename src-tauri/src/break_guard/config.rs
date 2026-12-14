use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[serde(default)]
pub struct BreakGuardConfig {
    pub enabled: bool,
    pub work_minutes: u32,
    pub warning_seconds: u32,
    pub pause_idle_seconds: u32,
    pub rollback_idle_seconds: u32,
    pub break_release_seconds: u32,
    pub snooze_minutes: u32,
    pub max_snooze_count: u32,
    pub curtain_intensity: f64,
}

impl Default for BreakGuardConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            work_minutes: 30,
            warning_seconds: 60,
            pause_idle_seconds: 60,
            rollback_idle_seconds: 120,
            break_release_seconds: 45,
            snooze_minutes: 2,
            max_snooze_count: 3,
            curtain_intensity: 0.75,
        }
    }
}

impl BreakGuardConfig {
    pub fn sanitize(&mut self) {
        self.work_minutes = self.work_minutes.clamp(1, 480);
        let work_seconds = self.work_minutes.saturating_mul(60);
        self.warning_seconds = self.warning_seconds.min(work_seconds);
        self.pause_idle_seconds = self.pause_idle_seconds.max(1);
        self.rollback_idle_seconds = self.rollback_idle_seconds.max(self.pause_idle_seconds);
        self.break_release_seconds = self.break_release_seconds.max(1);
        self.snooze_minutes = self.snooze_minutes.max(1);
        self.curtain_intensity = if self.curtain_intensity.is_finite() {
            self.curtain_intensity.clamp(0.0, 1.0)
        } else {
            0.75
        };
    }
}

pub fn get_config_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(dirs_next::data_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("joy-radial").join("break-guard.json")
}

pub fn load_config() -> BreakGuardConfig {
    let path = get_config_path();
    if !path.exists() {
        return BreakGuardConfig::default();
    }
    let mut cfg = fs::read_to_string(&path)
        .ok()
        .and_then(|content| serde_json::from_str::<BreakGuardConfig>(&content).ok())
        .unwrap_or_default();
    cfg.sanitize();
    cfg
}

pub fn save_config(cfg: &BreakGuardConfig) -> Result<BreakGuardConfig, String> {
    let mut sanitized = cfg.clone();
    sanitized.sanitize();

    let path = get_config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建配置目录失败: {e}"))?;
    }
    let content =
        serde_json::to_string_pretty(&sanitized).map_err(|e| format!("序列化配置失败: {e}"))?;
    fs::write(&path, content).map_err(|e| format!("写入配置失败: {e}"))?;
    Ok(sanitized)
}
