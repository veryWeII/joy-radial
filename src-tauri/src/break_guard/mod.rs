pub mod config;
pub mod idle;
pub mod window;

use crate::config::append_log;
use crate::native_hook;
use config::BreakGuardConfig;
use idle::IdleSampler;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

pub const BREAK_GUARD_STATE_EVENT: &str = "break-guard-state";

/// 键鼠停止活动 10 秒内不回撤，仍继续每秒强化
const CURTAIN_IDLE_GRACE_SECS: u64 = 10;
/// 幕帘满载等级（60 秒满载）
const CURTAIN_MAX_LEVEL: u64 = 60;
/// 消退后的低遮挡休息态下限（不完全消失直到自动解除）
const CURTAIN_RETREAT_FLOOR: u64 = 8;
/// 超过空闲容差后每秒消退级数（约 17 秒从满载退到低遮挡态）
const CURTAIN_RETREAT_STEP: u64 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BreakGuardPhase {
    Disabled,
    Working,
    Paused,
    RollingBack,
    Snoozed,
    BreakRequired,
    ManualPaused,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BreakGuardStatus {
    pub enabled: bool,
    pub phase: BreakGuardPhase,
    pub worked_seconds: u32,
    pub work_target_seconds: u32,
    pub idle_seconds: u32,
    pub overtime_seconds: u32,
    pub break_idle_seconds: u32,
    pub break_release_seconds: u32,
    pub snooze_remaining_seconds: u32,
    pub snooze_count: u32,
    pub max_snooze_count: u32,
    pub can_snooze: bool,
    pub curtain_intensity: f64,
    pub curtain_level: u64,
    pub curtain_max_level: u64,
    pub curtain_retreating: bool,
    pub is_preview: bool,
    pub warning_sent_for_cycle: bool,
}

pub struct BreakGuardRuntime {
    pub config: BreakGuardConfig,
    pub phase: BreakGuardPhase,
    pub worked_seconds: u32,
    pub idle_seconds: u32,
    pub overtime_seconds: u32,
    pub break_idle_seconds: u32,
    pub snooze_remaining_seconds: u32,
    pub snooze_count: u32,
    pub curtain_level: u64,
    pub curtain_retreating: bool,
    pub is_preview: bool,
    pub warning_sent_for_cycle: bool,
    pre_preview_phase: Option<BreakGuardPhase>,
}

impl BreakGuardRuntime {
    fn from_config(cfg: BreakGuardConfig) -> Self {
        let phase = if cfg.enabled {
            BreakGuardPhase::Working
        } else {
            BreakGuardPhase::Disabled
        };
        Self {
            config: cfg,
            phase,
            worked_seconds: 0,
            idle_seconds: 0,
            overtime_seconds: 0,
            break_idle_seconds: 0,
            snooze_remaining_seconds: 0,
            snooze_count: 0,
            curtain_level: 0,
            curtain_retreating: false,
            is_preview: false,
            warning_sent_for_cycle: false,
            pre_preview_phase: None,
        }
    }

    fn snapshot(&self) -> BreakGuardStatus {
        let work_target_seconds = self.config.work_minutes.saturating_mul(60);
        let can_snooze = !self.is_preview
            && self.phase == BreakGuardPhase::BreakRequired
            && self.snooze_count < self.config.max_snooze_count;
        BreakGuardStatus {
            enabled: self.config.enabled,
            phase: self.phase,
            worked_seconds: self.worked_seconds,
            work_target_seconds,
            idle_seconds: self.idle_seconds,
            overtime_seconds: self.overtime_seconds,
            break_idle_seconds: self.break_idle_seconds,
            break_release_seconds: self.config.break_release_seconds,
            snooze_remaining_seconds: self.snooze_remaining_seconds,
            snooze_count: self.snooze_count,
            max_snooze_count: self.config.max_snooze_count,
            can_snooze,
            curtain_intensity: self.config.curtain_intensity,
            curtain_level: self.curtain_level,
            curtain_max_level: CURTAIN_MAX_LEVEL,
            curtain_retreating: self.curtain_retreating,
            is_preview: self.is_preview,
            warning_sent_for_cycle: self.warning_sent_for_cycle,
        }
    }

    fn reset_curtain(&mut self) {
        self.curtain_level = 0;
        self.curtain_retreating = false;
    }

    fn step_curtain(&mut self) {
        if u64::from(self.break_idle_seconds) < CURTAIN_IDLE_GRACE_SECS {
            self.curtain_retreating = false;
            self.curtain_level = self.curtain_level.saturating_add(1).min(CURTAIN_MAX_LEVEL);
        } else {
            self.curtain_retreating = true;
            if self.curtain_level > CURTAIN_RETREAT_FLOOR {
                self.curtain_level = self
                    .curtain_level
                    .saturating_sub(CURTAIN_RETREAT_STEP)
                    .max(CURTAIN_RETREAT_FLOOR);
            }
        }
    }

    fn reset_cycle(&mut self, next_phase: BreakGuardPhase) {
        self.phase = next_phase;
        self.worked_seconds = 0;
        self.idle_seconds = 0;
        self.overtime_seconds = 0;
        self.break_idle_seconds = 0;
        self.snooze_remaining_seconds = 0;
        self.snooze_count = 0;
        self.reset_curtain();
        self.warning_sent_for_cycle = false;
    }

    fn should_tick(&self) -> bool {
        self.config.enabled && self.phase != BreakGuardPhase::ManualPaused && !self.is_preview
    }
}

struct SharedState {
    runtime: Mutex<BreakGuardRuntime>,
    wake_cvar: Condvar,
}

static SHARED: OnceLock<Arc<SharedState>> = OnceLock::new();
static WORKER_STARTED: OnceLock<()> = OnceLock::new();

fn shared() -> &'static Arc<SharedState> {
    SHARED.get_or_init(|| {
        let cfg = config::load_config();
        Arc::new(SharedState {
            runtime: Mutex::new(BreakGuardRuntime::from_config(cfg)),
            wake_cvar: Condvar::new(),
        })
    })
}

enum WindowAction {
    None,
    Show,
    Hide,
    Destroy,
    SyncMonitor,
}

struct TickEffects {
    window_action: WindowAction,
    hud_message: Option<(&'static str, String)>,
    status: BreakGuardStatus,
    reset_break_filter: bool,
}

fn emit_state(app: &AppHandle, status: &BreakGuardStatus) {
    let _ = app.emit(BREAK_GUARD_STATE_EVENT, status);
}

fn execute_window_action(app: &AppHandle, action: WindowAction) {
    match action {
        WindowAction::None => {}
        WindowAction::Show => window::show_break_windows(app),
        WindowAction::Hide => window::hide_break_windows(app),
        WindowAction::Destroy => window::destroy_break_windows(app),
        WindowAction::SyncMonitor => window::sync_curtain_monitor(app),
    }
}

fn advance_working_second(
    rt: &mut BreakGuardRuntime,
    work_target_secs: u32,
) -> (WindowAction, Option<(&'static str, String)>, bool) {
    rt.worked_seconds = rt.worked_seconds.saturating_add(1);
    let remaining = work_target_secs.saturating_sub(rt.worked_seconds);
    let mut hud = None;

    if !rt.warning_sent_for_cycle
        && rt.config.warning_seconds > 0
        && remaining > 0
        && remaining <= rt.config.warning_seconds
    {
        rt.warning_sent_for_cycle = true;
        hud = Some((
            "即将进入休息提醒",
            format!("还有 {remaining} 秒达到专注上限，请准备收尾"),
        ));
    }

    if rt.worked_seconds >= work_target_secs {
        rt.phase = BreakGuardPhase::BreakRequired;
        rt.overtime_seconds = 0;
        rt.break_idle_seconds = 0;
        rt.reset_curtain();
        return (WindowAction::Show, hud, true);
    }

    (WindowAction::None, hud, false)
}

fn step_state_machine(rt: &mut BreakGuardRuntime, snap: idle::IdleSnapshot) -> TickEffects {
    rt.idle_seconds = snap.idle_seconds;
    let work_target_secs = rt.config.work_minutes.saturating_mul(60);
    let mut window_action = WindowAction::None;
    let mut hud_message = None;
    let mut reset_break_filter = false;

    match rt.phase {
        BreakGuardPhase::Disabled | BreakGuardPhase::ManualPaused => {}
        BreakGuardPhase::Working => {
            if snap.idle_seconds >= rt.config.rollback_idle_seconds {
                rt.phase = BreakGuardPhase::RollingBack;
                rt.worked_seconds = rt.worked_seconds.saturating_sub(1);
                if rt.worked_seconds == 0 {
                    rt.snooze_count = 0;
                    rt.warning_sent_for_cycle = false;
                }
            } else if snap.idle_seconds >= rt.config.pause_idle_seconds {
                rt.phase = BreakGuardPhase::Paused;
            } else if snap.idle_ms < 1500 || snap.idle_seconds < rt.config.pause_idle_seconds {
                (window_action, hud_message, reset_break_filter) =
                    advance_working_second(rt, work_target_secs);
            }
        }
        BreakGuardPhase::Paused => {
            if snap.idle_seconds >= rt.config.rollback_idle_seconds {
                rt.phase = BreakGuardPhase::RollingBack;
                rt.worked_seconds = rt.worked_seconds.saturating_sub(1);
                if rt.worked_seconds == 0 {
                    rt.snooze_count = 0;
                    rt.warning_sent_for_cycle = false;
                }
            } else if snap.idle_ms < 1500 || snap.idle_seconds < rt.config.pause_idle_seconds {
                rt.phase = BreakGuardPhase::Working;
                (window_action, hud_message, reset_break_filter) =
                    advance_working_second(rt, work_target_secs);
            }
        }
        BreakGuardPhase::RollingBack => {
            if snap.idle_ms < 1500 || snap.idle_seconds < rt.config.pause_idle_seconds {
                rt.phase = BreakGuardPhase::Working;
                if work_target_secs.saturating_sub(rt.worked_seconds) > rt.config.warning_seconds {
                    rt.warning_sent_for_cycle = false;
                }
                (window_action, hud_message, reset_break_filter) =
                    advance_working_second(rt, work_target_secs);
            } else {
                rt.worked_seconds = rt.worked_seconds.saturating_sub(1);
                if rt.worked_seconds == 0 {
                    rt.snooze_count = 0;
                    rt.warning_sent_for_cycle = false;
                }
            }
        }
        BreakGuardPhase::Snoozed => {
            rt.snooze_remaining_seconds = rt.snooze_remaining_seconds.saturating_sub(1);
            if rt.snooze_remaining_seconds == 0 {
                rt.phase = BreakGuardPhase::BreakRequired;
                rt.overtime_seconds = 0;
                rt.break_idle_seconds = 0;
                rt.reset_curtain();
                window_action = WindowAction::Show;
                reset_break_filter = true;
            }
        }
        BreakGuardPhase::BreakRequired => {
            if snap.break_active {
                rt.break_idle_seconds = 0;
                rt.overtime_seconds = rt.overtime_seconds.saturating_add(1);
                rt.step_curtain();
                window_action = WindowAction::SyncMonitor;
            } else {
                rt.break_idle_seconds = rt.break_idle_seconds.saturating_add(1);
                if rt.break_idle_seconds >= rt.config.break_release_seconds {
                    rt.reset_cycle(BreakGuardPhase::Working);
                    window_action = WindowAction::Hide;
                    hud_message = Some(("休息完成", "休息完成，已开启新一轮计时".to_string()));
                } else {
                    rt.step_curtain();
                    window_action = WindowAction::SyncMonitor;
                }
            }
        }
    }

    TickEffects {
        window_action,
        hud_message,
        status: rt.snapshot(),
        reset_break_filter,
    }
}

pub fn init(app: &AppHandle) {
    let state = shared().clone();
    let app_handle = app.clone();

    WORKER_STARTED.get_or_init(|| {
        append_log("INFO", "BreakGuard background monitor initialized");
        std::thread::spawn(move || {
            let mut sampler = IdleSampler::new();
            let mut next_tick = Instant::now() + Duration::from_secs(1);

            loop {
                let effects = {
                    let mut guard = state.runtime.lock().unwrap();
                    while !guard.should_tick() {
                        guard = state.wake_cvar.wait(guard).unwrap();
                        next_tick = Instant::now() + Duration::from_secs(1);
                        sampler.reset_break_filter();
                    }

                    let now = Instant::now();
                    if now < next_tick {
                        let wait_dur = next_tick.saturating_duration_since(now);
                        let (new_guard, _) = state.wake_cvar.wait_timeout(guard, wait_dur).unwrap();
                        guard = new_guard;
                        if !guard.should_tick() || Instant::now() < next_tick {
                            continue;
                        }
                    }

                    next_tick = Instant::now() + Duration::from_secs(1);
                    let snap = sampler.sample();
                    step_state_machine(&mut guard, snap)
                };

                if effects.reset_break_filter {
                    sampler.reset_break_filter();
                }

                execute_window_action(&app_handle, effects.window_action);
                if let Some((title, hint)) = effects.hud_message {
                    native_hook::show_hud_message(&app_handle, title, &hint);
                }
                emit_state(&app_handle, &effects.status);
            }
        });
    });
}

#[tauri::command]
pub async fn get_break_guard_status() -> Result<BreakGuardStatus, String> {
    let guard = shared().runtime.lock().unwrap();
    Ok(guard.snapshot())
}

#[tauri::command]
pub async fn get_break_guard_config() -> Result<BreakGuardConfig, String> {
    let guard = shared().runtime.lock().unwrap();
    Ok(guard.config.clone())
}

#[tauri::command]
pub async fn save_break_guard_config(
    app: AppHandle,
    config: BreakGuardConfig,
) -> Result<BreakGuardStatus, String> {
    let saved = config::save_config(&config)?;
    let state = shared();

    let (status, win_action) = {
        let mut rt = state.runtime.lock().unwrap();
        let was_enabled = rt.config.enabled;
        rt.config = saved;

        let win_action = if !rt.config.enabled {
            rt.reset_cycle(BreakGuardPhase::Disabled);
            if rt.is_preview {
                rt.pre_preview_phase = Some(BreakGuardPhase::Disabled);
                WindowAction::None
            } else {
                WindowAction::Destroy
            }
        } else {
            if !was_enabled || rt.phase == BreakGuardPhase::Disabled {
                rt.phase = BreakGuardPhase::Working;
            }
            if rt.is_preview && rt.pre_preview_phase == Some(BreakGuardPhase::Disabled) {
                rt.pre_preview_phase = Some(BreakGuardPhase::Working);
            }
            let work_target_secs = rt.config.work_minutes.saturating_mul(60);
            if work_target_secs.saturating_sub(rt.worked_seconds) > rt.config.warning_seconds {
                rt.warning_sent_for_cycle = false;
            }
            WindowAction::None
        };

        (rt.snapshot(), win_action)
    };

    execute_window_action(&app, win_action);
    state.wake_cvar.notify_all();
    emit_state(&app, &status);
    Ok(status)
}

fn exit_preview(rt: &mut BreakGuardRuntime) -> WindowAction {
    rt.is_preview = false;
    rt.reset_curtain();
    let restored = rt.pre_preview_phase.take().unwrap_or(if rt.config.enabled {
        BreakGuardPhase::Working
    } else {
        BreakGuardPhase::Disabled
    });
    rt.phase = if !rt.config.enabled {
        BreakGuardPhase::Disabled
    } else {
        restored
    };
    if rt.phase == BreakGuardPhase::BreakRequired {
        WindowAction::Show
    } else if !rt.config.enabled {
        WindowAction::Destroy
    } else {
        WindowAction::Hide
    }
}

#[tauri::command]
pub async fn snooze_break_guard(app: AppHandle) -> Result<BreakGuardStatus, String> {
    let state = shared();

    let (status, win_action) = {
        let mut rt = state.runtime.lock().unwrap();

        if rt.is_preview {
            let action = exit_preview(&mut rt);
            (rt.snapshot(), action)
        } else {
            if rt.phase != BreakGuardPhase::BreakRequired {
                return Err("当前不在休息提醒状态，无法延后".to_string());
            }
            if rt.snooze_count >= rt.config.max_snooze_count {
                return Err(format!(
                    "已达到最大延后次数上限（{} 次）",
                    rt.config.max_snooze_count
                ));
            }
            rt.snooze_count = rt.snooze_count.saturating_add(1);
            rt.snooze_remaining_seconds = rt.config.snooze_minutes.saturating_mul(60);
            rt.overtime_seconds = 0;
            rt.break_idle_seconds = 0;
            rt.reset_curtain();
            rt.phase = BreakGuardPhase::Snoozed;
            (rt.snapshot(), WindowAction::Hide)
        }
    };

    execute_window_action(&app, win_action);
    state.wake_cvar.notify_all();
    emit_state(&app, &status);
    Ok(status)
}

#[tauri::command]
pub async fn reset_break_guard(app: AppHandle) -> Result<BreakGuardStatus, String> {
    let state = shared();

    let (status, win_action, hud_message) = {
        let mut rt = state.runtime.lock().unwrap();

        if rt.is_preview {
            let action = exit_preview(&mut rt);
            (rt.snapshot(), action, None)
        } else {
            let was_break_required = rt.phase == BreakGuardPhase::BreakRequired;
            let next_phase = if !rt.config.enabled {
                BreakGuardPhase::Disabled
            } else if rt.phase == BreakGuardPhase::ManualPaused {
                BreakGuardPhase::ManualPaused
            } else {
                BreakGuardPhase::Working
            };
            rt.reset_cycle(next_phase);

            let action = if !rt.config.enabled {
                WindowAction::Destroy
            } else {
                WindowAction::Hide
            };
            let hud = if was_break_required {
                Some(("休息完成", "休息完成，已开启新一轮计时"))
            } else {
                None
            };
            (rt.snapshot(), action, hud)
        }
    };

    execute_window_action(&app, win_action);
    if let Some((title, hint)) = hud_message {
        native_hook::show_hud_message(&app, title, hint);
    }
    state.wake_cvar.notify_all();
    emit_state(&app, &status);
    Ok(status)
}

#[tauri::command]
pub async fn toggle_pause_break_guard(app: AppHandle) -> Result<BreakGuardStatus, String> {
    let state = shared();

    let (status, win_action) = {
        let mut rt = state.runtime.lock().unwrap();
        if !rt.config.enabled {
            return Err("久坐提醒尚未开启".to_string());
        }

        let win_action = if rt.phase == BreakGuardPhase::ManualPaused {
            rt.phase = BreakGuardPhase::Working;
            rt.idle_seconds = 0;
            rt.reset_curtain();
            WindowAction::None
        } else {
            let was_break = rt.phase == BreakGuardPhase::BreakRequired;
            rt.phase = BreakGuardPhase::ManualPaused;
            rt.overtime_seconds = 0;
            rt.break_idle_seconds = 0;
            rt.snooze_remaining_seconds = 0;
            rt.reset_curtain();
            if was_break && !rt.is_preview {
                WindowAction::Hide
            } else {
                WindowAction::None
            }
        };

        (rt.snapshot(), win_action)
    };

    execute_window_action(&app, win_action);
    state.wake_cvar.notify_all();
    emit_state(&app, &status);
    Ok(status)
}

#[tauri::command]
pub async fn preview_break_guard_alert(app: AppHandle) -> Result<BreakGuardStatus, String> {
    let state = shared();

    let status = {
        let mut rt = state.runtime.lock().unwrap();
        if !rt.is_preview {
            rt.pre_preview_phase = Some(rt.phase);
            rt.is_preview = true;
        }
        rt.reset_curtain();
        rt.snapshot()
    };

    window::show_break_windows(&app);
    state.wake_cvar.notify_all();
    emit_state(&app, &status);
    Ok(status)
}
