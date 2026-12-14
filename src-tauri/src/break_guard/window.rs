use crate::config::append_log;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

#[cfg(target_os = "windows")]
use windows::Win32::{
    Foundation::{BOOL, HWND, LPARAM, POINT, RECT},
    Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, MonitorFromPoint, HDC, HMONITOR, MONITORINFO,
        MONITOR_DEFAULTTONEAREST,
    },
    UI::WindowsAndMessaging::{
        GetCursorPos, GetSystemMetrics, GetWindowLongW, SetWindowLongW, SetWindowPos, ShowWindow,
        GWL_EXSTYLE, HWND_TOPMOST, MONITORINFOF_PRIMARY, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
        SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SWP_SHOWWINDOW, SW_HIDE, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
        WS_EX_TRANSPARENT,
    },
};

pub const CURTAIN_LABEL: &str = "break_curtain";
pub const ALERT_LABEL: &str = "break_alert";
const CURTAIN_URL: &str = "break-alert.html?view=curtain";
const ALERT_URL: &str = "break-alert.html?view=card";
const ALERT_LOGICAL_WIDTH: f64 = 480.0;
const ALERT_LOGICAL_HEIGHT: f64 = 176.0;
const ALERT_TOP_MARGIN: f64 = 24.0;

static LAST_CURTAIN_LAYOUT: Mutex<Option<Vec<(i32, i32, i32, i32)>>> = Mutex::new(None);

#[cfg(target_os = "windows")]
#[derive(Debug, Clone, Copy)]
struct MonitorBounds {
    rc_monitor: RECT,
    rc_work: RECT,
    is_primary: bool,
}

#[cfg(target_os = "windows")]
fn active_monitor_bounds() -> MonitorBounds {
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
            return MonitorBounds {
                rc_monitor: info.rcMonitor,
                rc_work: info.rcWork,
                is_primary: (info.dwFlags & MONITORINFOF_PRIMARY) != 0,
            };
        }

        let left = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let top = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let fallback = RECT {
            left,
            top,
            right: left + GetSystemMetrics(SM_CXVIRTUALSCREEN),
            bottom: top + GetSystemMetrics(SM_CYVIRTUALSCREEN),
        };
        MonitorBounds {
            rc_monitor: fallback,
            rc_work: fallback,
            is_primary: true,
        }
    }
}

#[cfg(target_os = "windows")]
unsafe extern "system" fn enum_monitor_proc(
    monitor: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    if lparam.0 == 0 {
        return BOOL(0);
    }

    let monitors = &mut *(lparam.0 as *mut Vec<MonitorBounds>);
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        rcMonitor: RECT::default(),
        rcWork: RECT::default(),
        dwFlags: 0,
    };

    if GetMonitorInfoW(monitor, &mut info).as_bool() {
        monitors.push(MonitorBounds {
            rc_monitor: info.rcMonitor,
            rc_work: info.rcWork,
            is_primary: (info.dwFlags & MONITORINFOF_PRIMARY) != 0,
        });
    }

    BOOL(1)
}

#[cfg(target_os = "windows")]
fn all_monitor_bounds() -> Vec<MonitorBounds> {
    let mut monitors: Vec<MonitorBounds> = Vec::new();
    let ok = unsafe {
        EnumDisplayMonitors(
            HDC::default(),
            None,
            Some(enum_monitor_proc),
            LPARAM(&mut monitors as *mut Vec<MonitorBounds> as isize),
        )
        .as_bool()
    };

    if !ok || monitors.is_empty() {
        return vec![active_monitor_bounds()];
    }

    monitors.sort_by_key(|m| {
        (
            !m.is_primary,
            m.rc_monitor.left,
            m.rc_monitor.top,
            m.rc_monitor.right,
            m.rc_monitor.bottom,
        )
    });
    monitors
}

fn curtain_label(index: usize) -> String {
    format!("{CURTAIN_LABEL}_{index}")
}

fn hide_window(win: &WebviewWindow) {
    #[cfg(target_os = "windows")]
    if let Ok(raw_hwnd) = win.hwnd() {
        let hwnd = HWND(raw_hwnd.0 as _);
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
    let _ = win.hide();
}

#[cfg(target_os = "windows")]
fn hide_extra_curtain_windows(app: &AppHandle, active_count: usize) {
    let prefix = format!("{CURTAIN_LABEL}_");
    for (label, win) in app.webview_windows() {
        if label == CURTAIN_LABEL {
            hide_window(&win);
        } else if let Some(suffix) = label.strip_prefix(&prefix) {
            if suffix.parse::<usize>().is_ok_and(|idx| idx >= active_count) {
                hide_window(&win);
            }
        }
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

fn ensure_curtain_window(app: &AppHandle, index: usize) -> Option<WebviewWindow> {
    let label = curtain_label(index);
    if let Some(win) = app.get_webview_window(&label) {
        return Some(win);
    }

    match WebviewWindowBuilder::new(app, &label, WebviewUrl::App(CURTAIN_URL.into()))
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
            append_log("INFO", &format!("BreakGuard lazily created {label} window"));
            Some(win)
        }
        Err(err) => {
            append_log("ERROR", &format!("Failed to create {label} window: {err}"));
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

#[cfg(target_os = "windows")]
fn layout_from_monitors(monitors: &[MonitorBounds]) -> Vec<(i32, i32, i32, i32)> {
    monitors
        .iter()
        .map(|mon| {
            let mon_w = (mon.rc_monitor.right - mon.rc_monitor.left).max(1);
            let mon_h = (mon.rc_monitor.bottom - mon.rc_monitor.top).max(1);
            (mon.rc_monitor.left, mon.rc_monitor.top, mon_w, mon_h)
        })
        .collect()
}

#[cfg(target_os = "windows")]
fn apply_curtain_layout(app: &AppHandle, layout: &[(i32, i32, i32, i32)]) {
    for (idx, &(left, top, width, height)) in layout.iter().enumerate() {
        if let Some(curtain_win) = ensure_curtain_window(app, idx) {
            apply_curtain_ex_style(&curtain_win);
            if let Ok(raw_hwnd) = curtain_win.hwnd() {
                let hwnd = HWND(raw_hwnd.0 as _);
                unsafe {
                    let _ = SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        left,
                        top,
                        width,
                        height,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                }
            }
        }
    }

    hide_extra_curtain_windows(app, layout.len());
}

pub fn show_break_windows(app: &AppHandle) {
    #[cfg(target_os = "windows")]
    {
        let monitors = all_monitor_bounds();
        let layout = layout_from_monitors(&monitors);

        apply_curtain_layout(app, &layout);

        if let Ok(mut last) = LAST_CURTAIN_LAYOUT.lock() {
            *last = Some(layout);
        }

        // 最后定位并置顶悬浮卡片，确保其 Z-order 始终高于所有屏幕的幕帘窗口
        if let Some(alert_win) = ensure_alert_window(app) {
            let active = active_monitor_bounds();
            let rc_work = active.rc_work;
            apply_alert_ex_style(&alert_win);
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
        if let Some(curtain_win) = ensure_curtain_window(app, 0) {
            let _ = curtain_win.show();
        }
        if let Some(alert_win) = ensure_alert_window(app) {
            let _ = alert_win.show();
        }
    }
}

pub fn sync_curtain_monitor(app: &AppHandle) {
    #[cfg(target_os = "windows")]
    {
        let monitors = all_monitor_bounds();
        let current_layout = layout_from_monitors(&monitors);

        let changed = if let Ok(mut last) = LAST_CURTAIN_LAYOUT.lock() {
            if last.as_deref() != Some(current_layout.as_slice()) {
                *last = Some(current_layout.clone());
                true
            } else {
                false
            }
        } else {
            true
        };

        if !changed {
            return;
        }

        apply_curtain_layout(app, &current_layout);

        // 保证悬浮卡片始终在所有幕布之上且不抢焦点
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
    if let Ok(mut last) = LAST_CURTAIN_LAYOUT.lock() {
        *last = None;
    }

    for (label, win) in app.webview_windows() {
        if label == ALERT_LABEL || label.starts_with(CURTAIN_LABEL) {
            hide_window(&win);
        }
    }
}

pub fn destroy_break_windows(app: &AppHandle) {
    if let Ok(mut last) = LAST_CURTAIN_LAYOUT.lock() {
        *last = None;
    }

    for (label, win) in app.webview_windows() {
        if label == ALERT_LABEL || label.starts_with(CURTAIN_LABEL) {
            let _ = win.destroy();
            append_log("INFO", &format!("BreakGuard destroyed {label} window"));
        }
    }
}
