use crate::config::append_log;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

#[cfg(target_os = "windows")]
use windows::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromPoint, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    },
    UI::WindowsAndMessaging::{
        GetCursorPos, GetSystemMetrics, GetWindowLongW, SetWindowLongW, SetWindowPos, ShowWindow,
        GWL_EXSTYLE, HWND_TOPMOST, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
        SM_YVIRTUALSCREEN, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE,
        WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
    },
};

pub const CURTAIN_LABEL: &str = "break_curtain";
pub const ALERT_LABEL: &str = "break_alert";
const CURTAIN_URL: &str = "break-alert.html?view=curtain";
const ALERT_URL: &str = "break-alert.html?view=card";
const ALERT_LOGICAL_WIDTH: f64 = 480.0;
const ALERT_LOGICAL_HEIGHT: f64 = 176.0;
const ALERT_TOP_MARGIN: f64 = 24.0;

static LAST_CURTAIN_MONITOR: Mutex<Option<(i32, i32, i32, i32)>> = Mutex::new(None);

#[cfg(target_os = "windows")]
fn active_monitor_bounds() -> (RECT, RECT) {
    unsafe {
        let mut cursor = POINT { x: 0, y: 0 };
        let target_pt = if GetCursorPos(&mut cursor).is_ok() {
            cursor
        } else {
            POINT { x: 0, y: 0 }
        };
        let monitor: HMONITOR = MonitorFromPoint(target_pt, MONITOR_DEFAULTTONEAREST);

        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            rcMonitor: RECT::default(),
            rcWork: RECT::default(),
            dwFlags: 0,
        };

        if !monitor.is_invalid() && GetMonitorInfoW(monitor, &mut info).as_bool() {
            return (info.rcMonitor, info.rcWork);
        }

        let left = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let top = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let fallback = RECT {
            left,
            top,
            right: left + GetSystemMetrics(SM_CXVIRTUALSCREEN),
            bottom: top + GetSystemMetrics(SM_CYVIRTUALSCREEN),
        };
        (fallback, fallback)
    }
}

#[cfg(target_os = "windows")]
fn apply_curtain_ex_style(win: &WebviewWindow) {
    if let Ok(raw_hwnd) = win.hwnd() {
        let hwnd = HWND(raw_hwnd.0 as _);
        unsafe {
            let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
            let new_style = ex_style
                | (WS_EX_TRANSPARENT.0 as i32)
                | (WS_EX_NOACTIVATE.0 as i32)
                | (WS_EX_TOOLWINDOW.0 as i32)
                | (WS_EX_LAYERED.0 as i32)
                | (WS_EX_TOPMOST.0 as i32);
            let _ = SetWindowLongW(hwnd, GWL_EXSTYLE, new_style);
        }
    }
}

#[cfg(target_os = "windows")]
fn apply_alert_ex_style(win: &WebviewWindow) {
    if let Ok(raw_hwnd) = win.hwnd() {
        let hwnd = HWND(raw_hwnd.0 as _);
        unsafe {
            let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
            let new_style = (ex_style & !(WS_EX_TRANSPARENT.0 as i32))
                | (WS_EX_TOOLWINDOW.0 as i32)
                | (WS_EX_TOPMOST.0 as i32);
            let _ = SetWindowLongW(hwnd, GWL_EXSTYLE, new_style);
        }
    }
}

fn ensure_curtain_window(app: &AppHandle) -> Option<WebviewWindow> {
    if let Some(win) = app.get_webview_window(CURTAIN_LABEL) {
        return Some(win);
    }

    match WebviewWindowBuilder::new(app, CURTAIN_LABEL, WebviewUrl::App(CURTAIN_URL.into()))
        .title("JoyRadial Break Curtain")
        .transparent(true)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(false)
        .resizable(false)
        .focused(false)
        .visible(false)
        .inner_size(100.0, 100.0)
        .build()
    {
        Ok(win) => {
            #[cfg(target_os = "windows")]
            apply_curtain_ex_style(&win);
            append_log("INFO", "BreakGuard lazily created break_curtain window");
            Some(win)
        }
        Err(err) => {
            append_log("ERROR", &format!("Failed to create break_curtain window: {err}"));
            None
        }
    }
}

fn ensure_alert_window(app: &AppHandle) -> Option<WebviewWindow> {
    if let Some(win) = app.get_webview_window(ALERT_LABEL) {
        return Some(win);
    }

    match WebviewWindowBuilder::new(app, ALERT_LABEL, WebviewUrl::App(ALERT_URL.into()))
        .title("JoyRadial Break Alert")
        .transparent(true)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(false)
        .resizable(false)
        .focused(false)
        .visible(false)
        .inner_size(ALERT_LOGICAL_WIDTH, ALERT_LOGICAL_HEIGHT)
        .build()
    {
        Ok(win) => {
            #[cfg(target_os = "windows")]
            apply_alert_ex_style(&win);
            append_log("INFO", "BreakGuard lazily created break_alert window");
            Some(win)
        }
        Err(err) => {
            append_log("ERROR", &format!("Failed to create break_alert window: {err}"));
            None
        }
    }
}

pub fn show_break_windows(app: &AppHandle) {
    let curtain = ensure_curtain_window(app);
    let alert = ensure_alert_window(app);

    #[cfg(target_os = "windows")]
    {
        let (rc_monitor, rc_work) = active_monitor_bounds();
        let mon_w = (rc_monitor.right - rc_monitor.left).max(1);
        let mon_h = (rc_monitor.bottom - rc_monitor.top).max(1);

        if let Some(curtain_win) = curtain.as_ref() {
            apply_curtain_ex_style(curtain_win);
            if let Ok(raw_hwnd) = curtain_win.hwnd() {
                let hwnd = HWND(raw_hwnd.0 as _);
                unsafe {
                    let _ = SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        rc_monitor.left,
                        rc_monitor.top,
                        mon_w,
                        mon_h,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                }
            }
            if let Ok(mut last) = LAST_CURTAIN_MONITOR.lock() {
                *last = Some((rc_monitor.left, rc_monitor.top, mon_w, mon_h));
            }
        }

        if let Some(alert_win) = alert.as_ref() {
            apply_alert_ex_style(alert_win);
            let scale = alert_win.scale_factor().unwrap_or(1.0).max(1.0);
            let card_w = (ALERT_LOGICAL_WIDTH * scale).round() as i32;
            let card_h = (ALERT_LOGICAL_HEIGHT * scale).round() as i32;
            let margin_top = (ALERT_TOP_MARGIN * scale).round() as i32;
            let pos_x = rc_work.left + ((rc_work.right - rc_work.left) - card_w) / 2;
            let pos_y = rc_work.top + margin_top;

            if let Ok(raw_hwnd) = alert_win.hwnd() {
                let hwnd = HWND(raw_hwnd.0 as _);
                unsafe {
                    let _ = SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        pos_x,
                        pos_y,
                        card_w,
                        card_h,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                }
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        if let Some(curtain_win) = curtain.as_ref() {
            let _ = curtain_win.show();
        }
        if let Some(alert_win) = alert.as_ref() {
            let _ = alert_win.show();
        }
    }
}

pub fn sync_curtain_monitor(app: &AppHandle) {
    #[cfg(target_os = "windows")]
    {
        let Some(curtain_win) = app.get_webview_window(CURTAIN_LABEL) else {
            return;
        };

        let (rc_monitor, _) = active_monitor_bounds();
        let mon_w = (rc_monitor.right - rc_monitor.left).max(1);
        let mon_h = (rc_monitor.bottom - rc_monitor.top).max(1);
        let current_rect = (rc_monitor.left, rc_monitor.top, mon_w, mon_h);

        let changed = {
            let mut last = LAST_CURTAIN_MONITOR.lock().unwrap();
            if *last != Some(current_rect) {
                *last = Some(current_rect);
                true
            } else {
                false
            }
        };

        if !changed {
            return;
        }

        if let Ok(raw_hwnd) = curtain_win.hwnd() {
            let hwnd = HWND(raw_hwnd.0 as _);
            unsafe {
                let _ = SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    current_rect.0,
                    current_rect.1,
                    current_rect.2,
                    current_rect.3,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
        }

        // 保证悬浮卡片始终在幕布之上且不抢焦点
        if let Some(alert_win) = app.get_webview_window(ALERT_LABEL) {
            if let Ok(raw_hwnd) = alert_win.hwnd() {
                let hwnd = HWND(raw_hwnd.0 as _);
                unsafe {
                    let _ = SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = app;
    }
}

pub fn hide_break_windows(app: &AppHandle) {
    if let Ok(mut last) = LAST_CURTAIN_MONITOR.lock() {
        *last = None;
    }

    for label in [ALERT_LABEL, CURTAIN_LABEL] {
        if let Some(win) = app.get_webview_window(label) {
            #[cfg(target_os = "windows")]
            if let Ok(raw_hwnd) = win.hwnd() {
                let hwnd = HWND(raw_hwnd.0 as _);
                unsafe {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
            }
            let _ = win.hide();
        }
    }
}

pub fn destroy_break_windows(app: &AppHandle) {
    if let Ok(mut last) = LAST_CURTAIN_MONITOR.lock() {
        *last = None;
    }

    for label in [ALERT_LABEL, CURTAIN_LABEL] {
        if let Some(win) = app.get_webview_window(label) {
            let _ = win.destroy();
            append_log("INFO", &format!("BreakGuard destroyed {label} window"));
        }
    }
}
