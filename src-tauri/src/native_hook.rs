use crate::config::append_log;
use serde_json::{json, Value};
use std::ffi::CStr;
use std::os::raw::c_char;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use tauri::{AppHandle, Emitter, Manager};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, SetWindowPos, ShowWindow, HWND_TOPMOST, SM_CXVIRTUALSCREEN,
    SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SWP_NOACTIVATE,
    SWP_SHOWWINDOW, SW_HIDE,
};
static APP_HANDLE: OnceLock<AppHandle> = OnceLock::new();
static LAST_MONITOR: Mutex<Option<(i32, i32, i32, i32)>> = Mutex::new(None);
static IS_JOYSTICK_MODE: AtomicBool = AtomicBool::new(false);
static JOYSTICK_SESSION_ID: AtomicU64 = AtomicU64::new(0);
static JOYSTICK_EVENT_DISPATCH_LOGGED: AtomicBool = AtomicBool::new(false);
static JOYSTICK_EVENT_DISPATCH_ERROR_LOGGED: AtomicBool = AtomicBool::new(false);
static HOTKEY_VK: u32 = 192; // VK_OEM_3 (` / ~)
static LAST_KEYUP_TICK: AtomicU64 = AtomicU64::new(0);
const DOUBLE_TAP_CYCLE_THRESHOLD_MS: u64 = 350;

type JoystickEventCallback = extern "C" fn(
    type_ptr: *const c_char,
    vk_code: i32,
    dx: i32,
    dy: i32,
    button: i32,
);
type LogCallback = extern "C" fn(level_ptr: *const c_char, msg_ptr: *const c_char);

extern "C" {
    fn set_trigger_vk(vk: u32);
    fn set_joystick_mode(enable: bool);
    fn set_joystick_fps(fps: i32);
    fn set_hook_enabled(enable: bool);
    fn is_hook_enabled() -> bool;
    fn start_native_hook(event_cb: JoystickEventCallback, log_cb: LogCallback);
    #[allow(dead_code)]
    fn stop_native_hook();
}

#[allow(dead_code)]
pub fn set_enabled(enable: bool) {
    unsafe {
        set_hook_enabled(enable);
    }
}

#[allow(dead_code)]
pub fn is_enabled() -> bool {
    unsafe {
        is_hook_enabled()
    }
}

pub fn apply_performance_mode(mode: &str) {
    let fps = match mode.to_lowercase().as_str() {
        "quality" | "high" | "144" | "extreme" => 144,
        "performance" | "low" | "powersave" | "power-saving" | "60" => 60,
        _ => 120, // "balanced", "medium", default
    };
    unsafe {
        set_joystick_fps(fps);
    }
    append_log("INFO", &format!("Applied joystick performance mode: {mode} ({fps}Hz)"));
}

extern "C" fn on_c_log(level_ptr: *const c_char, msg_ptr: *const c_char) {
    if level_ptr.is_null() || msg_ptr.is_null() {
        return;
    }
    let level = unsafe { CStr::from_ptr(level_ptr) }.to_str().unwrap_or("INFO");
    let msg = unsafe { CStr::from_ptr(msg_ptr) }.to_str().unwrap_or("");
    append_log(level, msg);
}
fn dispatch_joystick_event(app: &AppHandle, payload: Value) {
    match app.emit("joystick-event", payload) {
        Ok(()) => {
            if !JOYSTICK_EVENT_DISPATCH_LOGGED.swap(true, Ordering::SeqCst) {
                append_log("INFO", "Tauri dispatched first joystick-event");
            }
        }
        Err(error) => {
            if !JOYSTICK_EVENT_DISPATCH_ERROR_LOGGED.swap(true, Ordering::SeqCst) {
                append_log("ERROR", &format!("Tauri joystick-event dispatch failed: {error}"));
            }
        }
    }
}


extern "C" fn on_c_joystick_event(
    type_ptr: *const c_char,
    vk_code: i32,
    dx: i32,
    dy: i32,
    button: i32,
) {
    if type_ptr.is_null() {
        return;
    }
    let event_type = unsafe { CStr::from_ptr(type_ptr) }
        .to_str()
        .unwrap_or("");

    if event_type == "toggle_enabled" {
        let enabled = vk_code != 0;
        if let Some(app) = APP_HANDLE.get() {
            let app = app.clone();
            std::thread::spawn(move || {
                append_log("INFO", &format!("Radial menu hotkey toggled: enabled={}", enabled));

                // 0 毫秒即时自适应定位到当前活动屏幕工作区右下角并无焦点展示
                if let Some(hud_win) = app.get_webview_window("hud_toast") {
                    let work_rect = active_monitor_work_rect();
                    let toast_w = 280;
                    let toast_h = 64;
                    let margin = 24;
                    let pos_x = work_rect.right - toast_w - margin;
                    let pos_y = work_rect.bottom - toast_h - margin;

                    let _ = hud_win.set_position(tauri::Position::Physical(tauri::PhysicalPosition::new(
                        pos_x,
                        pos_y,
                    )));
                    let _ = hud_win.set_size(tauri::Size::Physical(tauri::PhysicalSize::new(
                        toast_w as u32,
                        toast_h as u32,
                    )));

                    #[cfg(target_os = "windows")]
                    if let Ok(raw_hwnd) = hud_win.hwnd() {
                        let hwnd = HWND(raw_hwnd.0 as _);
                        unsafe {
                            let _ = SetWindowPos(
                                hwnd,
                                HWND_TOPMOST,
                                pos_x,
                                pos_y,
                                toast_w,
                                toast_h,
                                SWP_NOACTIVATE | SWP_SHOWWINDOW,
                            );
                        }
                    }
                    let _ = hud_win.show();
                }

                let _ = app.emit("hud-toast", json!({ "enabled": enabled }));
                let _ = app.emit("wheel-enabled-changed", json!({ "enabled": enabled }));
            });
        }
        return;
    }

    let is_hotkey_down = vk_code as u32 == HOTKEY_VK && event_type == "keydown";
    let is_hotkey_up = vk_code as u32 == HOTKEY_VK && event_type == "keyup";
    let is_cancel = event_type == "cancel";

    if is_cancel {
        LAST_KEYUP_TICK.store(0, Ordering::SeqCst);
        IS_JOYSTICK_MODE.store(false, Ordering::SeqCst);
        unsafe { set_joystick_mode(false); }
        if let Some(app) = APP_HANDLE.get() {
            let app = app.clone();
            std::thread::spawn(move || {
                let _ = app.emit(
                    "joystick-reset",
                    json!({ "quickCycle": false, "reason": "cancel" }),
                );
                hide_radial_menu(&app, false);
            });
        }
        return;
    }

    if is_hotkey_up {
        LAST_KEYUP_TICK.store(
            unsafe { windows::Win32::System::SystemInformation::GetTickCount64() },
            Ordering::SeqCst,
        );
        IS_JOYSTICK_MODE.store(false, Ordering::SeqCst);
        unsafe { set_joystick_mode(false); }
        if let Some(app) = APP_HANDLE.get() {
            let app = app.clone();
            std::thread::spawn(move || {
                hide_radial_menu(&app, true);
            });
        }
        return;
    }

    if is_hotkey_down {
        if !IS_JOYSTICK_MODE.load(Ordering::SeqCst) {
            JOYSTICK_EVENT_DISPATCH_LOGGED.store(false, Ordering::SeqCst);
            JOYSTICK_EVENT_DISPATCH_ERROR_LOGGED.store(false, Ordering::SeqCst);
            IS_JOYSTICK_MODE.store(true, Ordering::SeqCst);
            unsafe { set_joystick_mode(true); }
            if let Some(app) = APP_HANDLE.get() {
                let app = app.clone();
                let session_id = JOYSTICK_SESSION_ID.fetch_add(1, Ordering::SeqCst) + 1;
                let now = unsafe { windows::Win32::System::SystemInformation::GetTickCount64() };
                let last_up = LAST_KEYUP_TICK.swap(0, Ordering::SeqCst);
                let quick_cycle = (last_up > 0) && (now >= last_up) && (now - last_up <= DOUBLE_TAP_CYCLE_THRESHOLD_MS);
                std::thread::spawn(move || {
                    show_radial_menu(&app, session_id, quick_cycle);
                });
            }
        }
        return;
    }

    if IS_JOYSTICK_MODE.load(Ordering::SeqCst) {
        if let Some(app) = APP_HANDLE.get() {
            let payload = match event_type {
                "joystickmove" => json!({ "type": "joystickmove", "dx": dx, "dy": dy }),
                "mousedown" | "mouseup" => json!({ "type": event_type, "button": button }),
                "mousewheel" => json!({ "type": "mousewheel", "deltaY": dy }),
                _ => return,
            };
            dispatch_joystick_event(app, payload);
        }
    }
}

pub fn active_monitor_rect() -> RECT {
    unsafe {
        let mut cursor = POINT { x: 0, y: 0 };
        let cursor_ok = windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut cursor).is_ok();
        let monitor: HMONITOR = if cursor_ok {
            MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST)
        } else {
            MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTONEAREST)
        };

        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            rcMonitor: RECT::default(),
            rcWork: RECT::default(),
            dwFlags: 0,
        };

        if !monitor.is_invalid() && GetMonitorInfoW(monitor, &mut info).as_bool() {
            return info.rcMonitor;
        }

        let left = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let top = GetSystemMetrics(SM_YVIRTUALSCREEN);
        RECT {
            left,
            top,
            right: left + GetSystemMetrics(SM_CXVIRTUALSCREEN),
            bottom: top + GetSystemMetrics(SM_CYVIRTUALSCREEN),
        }
    }
}

pub fn active_monitor_work_rect() -> RECT {
    unsafe {
        let mut cursor = POINT { x: 0, y: 0 };
        let cursor_ok = windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut cursor).is_ok();
        let monitor: HMONITOR = if cursor_ok {
            MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST)
        } else {
            MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTONEAREST)
        };

        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            rcMonitor: RECT::default(),
            rcWork: RECT::default(),
            dwFlags: 0,
        };

        if !monitor.is_invalid() && GetMonitorInfoW(monitor, &mut info).as_bool() {
            return info.rcWork;
        }

        let left = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let top = GetSystemMetrics(SM_YVIRTUALSCREEN);
        RECT {
            left,
            top,
            right: left + GetSystemMetrics(SM_CXVIRTUALSCREEN),
            bottom: top + GetSystemMetrics(SM_CYVIRTUALSCREEN),
        }
    }
}

pub fn init_monitor_cache() -> (i32, i32, i32, i32) {
    let monitor = active_monitor_rect();
    let width = (monitor.right - monitor.left).max(1);
    let height = (monitor.bottom - monitor.top).max(1);
    let current_rect = (monitor.left, monitor.top, width, height);
    let mut last = LAST_MONITOR.lock().unwrap();
    *last = Some(current_rect);
    current_rect
}

fn show_radial_menu(app: &AppHandle, session_id: u64, quick_cycle: bool) {
    let monitor = active_monitor_rect();
    let width = (monitor.right - monitor.left).max(1);
    let height = (monitor.bottom - monitor.top).max(1);
    let current_rect = (monitor.left, monitor.top, width, height);

    if let Some(window) = app.get_webview_window("radial_menu") {
        let monitor_changed = {
            let mut last = LAST_MONITOR.lock().unwrap();
            if *last != Some(current_rect) {
                *last = Some(current_rect);
                true
            } else {
                false
            }
        };

        if monitor_changed {
            let _ = window.set_position(tauri::Position::Physical(tauri::PhysicalPosition::new(
                monitor.left,
                monitor.top,
            )));
            let _ = window.set_size(tauri::Size::Physical(tauri::PhysicalSize::new(
                width as u32,
                height as u32,
            )));

            #[cfg(target_os = "windows")]
            if let Ok(raw_hwnd) = window.hwnd() {
                let hwnd = HWND(raw_hwnd.0 as _);
                unsafe {
                    let _ = SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        monitor.left,
                        monitor.top,
                        width,
                        height,
                        SWP_NOACTIVATE,
                    );
                }
            }
        }

        // 关键竞态防御：呼出前校验 session_id 与摇杆模式
        if !IS_JOYSTICK_MODE.load(Ordering::SeqCst)
            || JOYSTICK_SESSION_ID.load(Ordering::SeqCst) != session_id
        {
            return;
        }

        let _ = app.emit(
            "joystick-reset",
            json!({ "quickCycle": quick_cycle, "reason": "show" }),
        );
        let _ = window.show();

        // 呼出后再次校验 session_id 与摇杆模式（防止 show 期间被释放）
        if !IS_JOYSTICK_MODE.load(Ordering::SeqCst)
            || JOYSTICK_SESSION_ID.load(Ordering::SeqCst) != session_id
        {
            hide_radial_menu(app, false);
            return;
        }

        append_log("INFO", &format!("Tauri show_radial_menu executed: quickCycle={quick_cycle}"));
    }
}

fn hide_radial_menu(app: &AppHandle, trigger_action: bool) {
    JOYSTICK_SESSION_ID.fetch_add(1, Ordering::SeqCst);
    if let Some(window) = app.get_webview_window("radial_menu") {
        #[cfg(target_os = "windows")]
        if let Ok(raw_hwnd) = window.hwnd() {
            let hwnd = HWND(raw_hwnd.0 as _);
            unsafe {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
        let _ = window.hide();
    }
    if trigger_action {
        let _ = app.emit("trigger-action", ());
        crate::action_executor::execute_selected_action(Some(app.clone()));
    }
}

pub fn start_global_hook(app: AppHandle) {
    let _ = APP_HANDLE.set(app);
    let full_config = crate::config::get_full_app_config();
    let initial_perf = full_config
        .get("appSettings")
        .and_then(|s| s.get("performanceMode"))
        .and_then(|m| m.as_str())
        .unwrap_or("balanced");
    apply_performance_mode(initial_perf);

    unsafe {
        set_trigger_vk(HOTKEY_VK);
        start_native_hook(on_c_joystick_event, on_c_log);
    }
    append_log("INFO", "C++ Native Hook initialized with Electron event routing");
}

#[allow(dead_code)]
pub fn stop_global_hook() {
    unsafe {
        stop_native_hook();
    }
}

pub fn get_app_handle() -> Option<AppHandle> {
    APP_HANDLE.get().cloned()
}

pub fn show_hud_message(app: &AppHandle, title: &str, hint: &str) {
    append_log("INFO", &format!("show_hud_message: title='{}', hint='{}'", title, hint));
    if let Some(hud_win) = app.get_webview_window("hud_toast") {
        let work_rect = active_monitor_work_rect();
        let toast_w = 280;
        let toast_h = 64;
        let margin = 24;
        let pos_x = work_rect.right - toast_w - margin;
        let pos_y = work_rect.bottom - toast_h - margin;

        let _ = hud_win.set_position(tauri::Position::Physical(tauri::PhysicalPosition::new(
            pos_x,
            pos_y,
        )));
        let _ = hud_win.set_size(tauri::Size::Physical(tauri::PhysicalSize::new(
            toast_w as u32,
            toast_h as u32,
        )));

        #[cfg(target_os = "windows")]
        if let Ok(raw_hwnd) = hud_win.hwnd() {
            let hwnd = HWND(raw_hwnd.0 as _);
            unsafe {
                let _ = SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    pos_x,
                    pos_y,
                    toast_w,
                    toast_h,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
        }
        let _ = hud_win.show();
    }

    let _ = app.emit(
        "hud-toast",
        serde_json::json!({
            "enabled": true,
            "title": title,
            "hint": hint,
        }),
    );
}
