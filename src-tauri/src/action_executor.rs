use crate::config::{
    append_log, get_full_app_config, get_user_menu_config, save_user_menu_config,
};
use serde_json::Value;
use std::path::Path;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use windows::core::{Interface, BSTR, PCWSTR, VARIANT};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HGLOBAL, HWND, RPC_E_CHANGED_MODE};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IDispatch, IServiceProvider,
    CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Memory::{
    GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    keybd_event, MapVirtualKeyW, KEYBD_EVENT_FLAGS, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
    MAPVK_VK_TO_VSC, VK_CONTROL, VK_MENU, VK_SHIFT,
};
use windows::Win32::UI::Shell::{
    IShellBrowser, IShellDispatch2, IShellFolderViewDual, IShellView, IShellWindows,
    ShellExecuteW, ShellWindows, CSIDL_DESKTOP, SID_STopLevelBrowser, SVGIO_BACKGROUND,
    SWC_DESKTOP, SWFO_NEEDDISPATCH,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, ASFW_ANY, SW_SHOWNORMAL,
};

const CF_UNICODETEXT: u32 = 13;
static CURRENT_ACTION: Mutex<Option<Value>> = Mutex::new(None);

pub fn store_selected_action(action: Option<Value>) {
    if let Ok(mut guard) = CURRENT_ACTION.lock() {
        *guard = action;
    }
}

pub fn execute_selected_action(app_handle: Option<AppHandle>) {
    let action = match CURRENT_ACTION.lock() {
        Ok(mut guard) => guard.take(),
        Err(_) => None,
    };

    let Some(action) = action else {
        return;
    };

    let app = app_handle.or_else(crate::native_hook::get_app_handle);

    thread::spawn(move || {
        thread::sleep(Duration::from_millis(40));

        let action_type = action.get("type").and_then(Value::as_str).unwrap_or("");
        let name = action.get("name").and_then(Value::as_str).unwrap_or("");
        append_log(
            "INFO",
            &format!("Executing action: type='{action_type}', name='{name}'"),
        );

        match action_type {
            "CLIPBOARD_SAVE_SELECTION" => {
                if let Some(app) = &app {
                    if let Some(text) = capture_selected_text() {
                        if !text.is_empty() {
                            save_clipboard_slot(app, &action, &text);
                        } else {
                            append_log("WARN", "CLIPBOARD_SAVE_SELECTION: captured text was empty");
                        }
                    } else {
                        append_log("WARN", "CLIPBOARD_SAVE_SELECTION: capture_selected_text returned None");
                    }
                } else {
                    append_log("ERROR", "CLIPBOARD_SAVE_SELECTION: AppHandle not available");
                }
            }
            "CLIPBOARD_SAVE_CLIPBOARD" => {
                if let Some(app) = &app {
                    if let Some(text) = read_clipboard_text() {
                        if !text.is_empty() {
                            save_clipboard_slot(app, &action, &text);
                        } else {
                            append_log("WARN", "CLIPBOARD_SAVE_CLIPBOARD: read_clipboard_text returned empty");
                        }
                    } else {
                        append_log("WARN", "CLIPBOARD_SAVE_CLIPBOARD: read_clipboard_text returned None");
                    }
                } else {
                    append_log("ERROR", "CLIPBOARD_SAVE_CLIPBOARD: AppHandle not available");
                }
            }
            "CLIPBOARD_CLEAR_SLOT" => {
                if let Some(app) = &app {
                    clear_clipboard_slot(app, &action);
                } else {
                    append_log("ERROR", "CLIPBOARD_CLEAR_SLOT: AppHandle not available");
                }
            }
            "PASTE_TEXT" => {
                if let Some(text) = action.get("text").and_then(Value::as_str) {
                    if set_clipboard_text(text) {
                        simulate_paste();
                    }
                } else if !name.is_empty() {
                    execute_named_command(name);
                }
            }
            "COMMAND" => {
                if let Some(shortcut) = action.get("shortcut").and_then(Value::as_array) {
                    simulate_shortcut(shortcut);
                } else if !name.is_empty() {
                    execute_named_command(name);
                }
            }
            "OPEN_PATH" | "OPEN_URL" => {
                let target = action
                    .get("path")
                    .or_else(|| action.get("url"))
                    .or_else(|| action.get("target"))
                    .and_then(Value::as_str)
                    .unwrap_or("");
                if !target.is_empty() {
                    open_target(target);
                }
            }
            "ACTIVATE_OR_LAUNCH" => {
                let process_name = action.get("processName").and_then(Value::as_str).unwrap_or("");
                let shortcut = action.get("shortcut").and_then(Value::as_array);
                let path = action.get("path").and_then(Value::as_str).unwrap_or("");

                // 1. 若配置了进程名且检测到进程正在运行
                if !process_name.is_empty() && is_process_running(process_name) {
                    append_log("INFO", &format!("Process '{process_name}' is running"));
                    if let Some(keys) = shortcut {
                        if !keys.is_empty() {
                            append_log("INFO", &format!("Simulating activation shortcut for '{process_name}'"));
                            simulate_shortcut(keys);
                            return;
                        }
                    }
                }

                // 2. 若未配置进程名但配置了快捷键，直接模拟快捷键
                if process_name.is_empty() {
                    if let Some(keys) = shortcut {
                        if !keys.is_empty() {
                            append_log("INFO", "Simulating activation shortcut");
                            simulate_shortcut(keys);
                            return;
                        }
                    }
                }

                // 3. 进程未运行或无快捷键：直接启动路径
                if !path.is_empty() {
                    append_log("INFO", &format!("Launching application path: {path}"));
                    open_target(path);
                }
            }
            _ => {
                if !name.is_empty() {
                    execute_named_command(name);
                }
            }
        }
    });
}

fn execute_named_command(name: &str) {
    match name {
        "复制" | "Copy" => simulate_key_combo(&[VK_CONTROL.0 as u8, b'C']),
        "粘贴" | "Paste" => simulate_key_combo(&[VK_CONTROL.0 as u8, b'V']),
        "撤销" | "Undo" => simulate_key_combo(&[VK_CONTROL.0 as u8, b'Z']),
        "保存" | "Save" => simulate_key_combo(&[VK_CONTROL.0 as u8, b'S']),
        "全选" | "Select All" => simulate_key_combo(&[VK_CONTROL.0 as u8, b'A']),
        _ => {}
    }
}

pub fn read_clipboard_text() -> Option<String> {
    unsafe {
        let mut opened = false;
        for _ in 0..6 {
            if OpenClipboard(HWND(0 as _)).is_ok() {
                opened = true;
                break;
            }
            thread::sleep(Duration::from_millis(15));
        }
        if !opened {
            append_log("WARN", "read_clipboard_text: OpenClipboard failed after retries");
            return None;
        }

        let mut result = None;
        if let Ok(handle) = GetClipboardData(CF_UNICODETEXT) {
            if !handle.is_invalid() && !handle.0.is_null() {
                let hglobal = HGLOBAL(handle.0);
                let ptr = GlobalLock(hglobal);
                if !ptr.is_null() {
                    let u16_ptr = ptr as *const u16;
                    let size = GlobalSize(hglobal);
                    let max_chars = size / std::mem::size_of::<u16>();
                    let mut len = 0;
                    if max_chars > 0 {
                        while len < max_chars && *u16_ptr.add(len) != 0 {
                            len += 1;
                        }
                    } else {
                        while *u16_ptr.add(len) != 0 {
                            len += 1;
                        }
                    }
                    let slice = std::slice::from_raw_parts(u16_ptr, len);
                    result = Some(String::from_utf16_lossy(slice));
                    let _ = GlobalUnlock(hglobal);
                }
            }
        }
        let _ = CloseClipboard();
        result
    }
}

pub fn capture_selected_text() -> Option<String> {
    let original_clipboard = read_clipboard_text();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let sentinel = format!("__radial_sentinel_{}_{}__", std::process::id(), timestamp);

    if !set_clipboard_text(&sentinel) {
        append_log("ERROR", "capture_selected_text: failed to set sentinel text");
        return None;
    }

    // 模拟 Ctrl+C
    simulate_key_combo(&[VK_CONTROL.0 as u8, b'C']);

    let start = std::time::Instant::now();
    let mut captured_text = None;
    while start.elapsed() < Duration::from_millis(300) {
        thread::sleep(Duration::from_millis(20));
        if let Some(current) = read_clipboard_text() {
            if current != sentinel {
                captured_text = Some(current);
                break;
            }
        }
    }

    // 恢复原来的剪贴板内容，避免污染用户原剪贴板
    if let Some(orig) = &original_clipboard {
        set_clipboard_text(orig);
    } else {
        unsafe {
            if OpenClipboard(HWND(0 as _)).is_ok() {
                let _ = EmptyClipboard();
                let _ = CloseClipboard();
            }
        }
    }

    captured_text.filter(|s| !s.is_empty())
}

fn set_clipboard_text(text: &str) -> bool {
    unsafe {
        let mut opened = false;
        for _ in 0..6 {
            if OpenClipboard(HWND(0 as _)).is_ok() {
                opened = true;
                break;
            }
            thread::sleep(Duration::from_millis(15));
        }
        if !opened {
            append_log("ERROR", "set_clipboard_text: OpenClipboard failed after retries");
            return false;
        }
        let _ = EmptyClipboard();

        let utf16: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
        let bytes_len = utf16.len() * std::mem::size_of::<u16>();

        let hglobal = match GlobalAlloc(GMEM_MOVEABLE, bytes_len) {
            Ok(h) => h,
            Err(e) => {
                append_log("ERROR", &format!("GlobalAlloc failed: {:?}", e));
                let _ = CloseClipboard();
                return false;
            }
        };

        let ptr = GlobalLock(hglobal);
        if !ptr.is_null() {
            std::ptr::copy_nonoverlapping(utf16.as_ptr() as *const u8, ptr as *mut u8, bytes_len);
            let _ = GlobalUnlock(hglobal);
        }

        let result = SetClipboardData(CF_UNICODETEXT, HANDLE(hglobal.0 as _));
        if result.is_err() {
            // SetClipboardData failed
        }
        let _ = CloseClipboard();
        result.is_ok()
    }
}

fn resolve_target_slot(user_config: &Value, action: &Value) -> Option<(usize, usize)> {
    let wheels = user_config.get("wheels")?.as_array()?;
    if wheels.is_empty() {
        return None;
    }

    let wheel_idx = if let Some(idx) = action.get("wheelIndex").and_then(Value::as_u64).map(|v| v as usize) {
        if idx < wheels.len() {
            idx
        } else {
            wheels.iter().position(|w| {
                w.get("kind").and_then(Value::as_str) == Some("clipboard")
                    || w.get("name").and_then(Value::as_str).map_or(false, |n| n.contains("剪切板") || n.contains("剪贴板"))
            }).unwrap_or(0)
        }
    } else {
        wheels.iter().position(|w| {
            w.get("kind").and_then(Value::as_str) == Some("clipboard")
                || w.get("name").and_then(Value::as_str).map_or(false, |n| n.contains("剪切板") || n.contains("剪贴板"))
        }).unwrap_or(0)
    };

    let segments = wheels.get(wheel_idx)?.get("segments")?.as_array()?;
    let seg_idx = action.get("segmentIndex").and_then(Value::as_u64).map(|v| v as usize)?;
    if seg_idx < segments.len() {
        Some((wheel_idx, seg_idx))
    } else {
        None
    }
}

pub fn save_clipboard_slot(app: &AppHandle, action: &Value, text: &str) {
    let mut user_config = get_user_menu_config();
    let Some((wheel_idx, seg_idx)) = resolve_target_slot(&user_config, action) else {
        append_log(
            "ERROR",
            &format!("save_clipboard_slot: unable to resolve target slot from action: {:?}", action),
        );
        return;
    };

    let preview: String = text.chars().take(15).collect();
    let title = if preview.is_empty() {
        "剪贴板文本".to_string()
    } else {
        format!("文本: {}", preview)
    };

    let mut item = serde_json::json!({
        "name": title,
        "icon": "📝",
        "type": "PASTE_TEXT",
        "text": text,
    });
    if let Some(src) = action.get("clipboardSource").and_then(Value::as_str) {
        item["clipboardSource"] = serde_json::json!(src);
    } else if let Some(src) = action.get("clipboardSource") {
        item["clipboardSource"] = src.clone();
    }

    if let Some(target_seg) = user_config
        .get_mut("wheels")
        .and_then(|w| w.get_mut(wheel_idx))
        .and_then(|w| w.get_mut("segments"))
        .and_then(|s| s.get_mut(seg_idx))
    {
        target_seg["items"] = serde_json::json!([item]);
    } else {
        append_log("ERROR", &format!("save_clipboard_slot: segment not found at wheel {wheel_idx}, segment {seg_idx}"));
        return;
    }

    if let Err(e) = save_user_menu_config(&user_config) {
        append_log("ERROR", &format!("save_clipboard_slot: failed to save user-config.json: {e}"));
        return;
    }

    append_log("INFO", &format!("save_clipboard_slot: successfully saved text to wheel {wheel_idx}, segment {seg_idx}"));

    let full_config = get_full_app_config();
    if let Err(e) = app.emit(
        "config-updated",
        serde_json::json!({
            "config": full_config,
            "wheelIndex": wheel_idx,
            "segmentIndex": seg_idx,
        }),
    ) {
        append_log("ERROR", &format!("save_clipboard_slot: failed to emit config-updated: {e}"));
    } else {
        append_log("INFO", &format!("save_clipboard_slot: emitted config-updated for wheel {wheel_idx}, segment {seg_idx}"));
    }
}

pub fn clear_clipboard_slot(app: &AppHandle, action: &Value) {
    let mut user_config = get_user_menu_config();
    let Some((wheel_idx, seg_idx)) = resolve_target_slot(&user_config, action) else {
        append_log(
            "ERROR",
            &format!("clear_clipboard_slot: unable to resolve target slot from action: {:?}", action),
        );
        return;
    };

    if let Some(target_seg) = user_config
        .get_mut("wheels")
        .and_then(|w| w.get_mut(wheel_idx))
        .and_then(|w| w.get_mut("segments"))
        .and_then(|s| s.get_mut(seg_idx))
    {
        target_seg["items"] = serde_json::json!([]);
    } else {
        append_log("ERROR", &format!("clear_clipboard_slot: segment not found at wheel {wheel_idx}, segment {seg_idx}"));
        return;
    }

    if let Err(e) = save_user_menu_config(&user_config) {
        append_log("ERROR", &format!("clear_clipboard_slot: failed to save user-config.json: {e}"));
        return;
    }

    append_log("INFO", &format!("clear_clipboard_slot: successfully cleared wheel {wheel_idx}, segment {seg_idx}"));

    let full_config = get_full_app_config();
    if let Err(e) = app.emit(
        "config-updated",
        serde_json::json!({
            "config": full_config,
            "wheelIndex": wheel_idx,
            "segmentIndex": seg_idx,
        }),
    ) {
        append_log("ERROR", &format!("clear_clipboard_slot: failed to emit config-updated: {e}"));
    } else {
        append_log("INFO", &format!("clear_clipboard_slot: emitted config-updated for wheel {wheel_idx}, segment {seg_idx}"));
    }
}

fn simulate_paste() {
    simulate_key_combo(&[VK_CONTROL.0 as u8, b'V']);
}

fn simulate_shortcut(shortcut: &[Value]) {
    let mut keys = Vec::new();
    for item in shortcut {
        if let Some(val) = item.as_u64() {
            keys.push(val as u8);
        } else if let Some(s) = item.as_str() {
            match s.to_lowercase().as_str() {
                "ctrl" | "control" => keys.push(VK_CONTROL.0 as u8),
                "shift" => keys.push(VK_SHIFT.0 as u8),
                "alt" => keys.push(VK_MENU.0 as u8),
                s if s.len() == 1 => {
                    let ch = s.chars().next().unwrap().to_ascii_uppercase();
                    keys.push(ch as u8);
                }
                _ => {}
            }
        }
    }
    if !keys.is_empty() {
        simulate_key_combo(&keys);
    }
}

/// 判断虚拟键码是否属于 Windows 扩展键（需要 KEYEVENTF_EXTENDEDKEY 标志）。
fn is_extended_vk(vk: u8) -> bool {
    matches!(
        vk,
        0x21..=0x28
            | 0x2C..=0x2E
            | 0x5B..=0x5D
            | 0x6F
            | 0x90
            | 0xA3
            | 0xA5
            | 0xA6..=0xB7
    )
}

fn simulate_key_combo(keys: &[u8]) {
    unsafe {
        for &key in keys {
            let scan = MapVirtualKeyW(key as u32, MAPVK_VK_TO_VSC) as u8;
            let flags = if is_extended_vk(key) {
                KEYEVENTF_EXTENDEDKEY
            } else {
                KEYBD_EVENT_FLAGS(0)
            };
            keybd_event(key, scan, flags, 0);
        }
        thread::sleep(Duration::from_millis(15));
        for &key in keys.iter().rev() {
            let scan = MapVirtualKeyW(key as u32, MAPVK_VK_TO_VSC) as u8;
            let flags = if is_extended_vk(key) {
                KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP
            } else {
                KEYEVENTF_KEYUP
            };
            keybd_event(key, scan, flags, 0);
        }
    }
}

struct ComInitGuard;

impl ComInitGuard {
    fn init_sta() -> Result<Option<Self>, String> {
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        if hr.is_ok() {
            Ok(Some(Self))
        } else if hr == RPC_E_CHANGED_MODE {
            Ok(None)
        } else {
            Err(format!("CoInitializeEx(COINIT_APARTMENTTHREADED) failed: {hr:?}"))
        }
    }
}

impl Drop for ComInitGuard {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}

fn with_sta_com<F, R>(f: F) -> Result<R, String>
where
    F: FnOnce() -> Result<R, String> + Send + 'static,
    R: Send + 'static,
{
    match ComInitGuard::init_sta()? {
        Some(_guard) => f(),
        None => {
            let handle = thread::Builder::new()
                .name("explorer-com-sta".to_string())
                .spawn(move || {
                    let _guard = ComInitGuard::init_sta()?
                        .ok_or_else(|| "STA worker thread unexpectedly reported RPC_E_CHANGED_MODE".to_string())?;
                    f()
                })
                .map_err(|e| format!("failed to spawn STA COM thread: {e}"))?;
            handle
                .join()
                .map_err(|_| "STA COM thread panicked".to_string())?
        }
    }
}

fn normalize_launch_target(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        let inner = &trimmed[1..trimmed.len() - 1];
        if !inner.contains('"') {
            return inner.to_string();
        }
    }
    trimmed.to_string()
}

fn resolve_working_dir(target: &str) -> Option<String> {
    let path = Path::new(target);
    if !path.is_file() {
        return None;
    }
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        if ext.eq_ignore_ascii_case("lnk") || ext.eq_ignore_ascii_case("url") {
            return None;
        }
    }
    let parent = path.parent()?;
    if parent.as_os_str().is_empty() {
        return None;
    }
    Some(parent.to_string_lossy().into_owned())
}

fn acquire_explorer_shell_dispatch() -> Result<IShellDispatch2, String> {
    unsafe {
        let shell_windows: IShellWindows =
            CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)
                .map_err(|e| format!("CoCreateInstance(ShellWindows) failed: {e}"))?;

        let loc = VARIANT::from(CSIDL_DESKTOP as i32);
        let empty = VARIANT::default();
        let mut hwnd: i32 = 0;
        let desktop_disp: IDispatch = shell_windows
            .FindWindowSW(&loc, &empty, SWC_DESKTOP, &mut hwnd, SWFO_NEEDDISPATCH)
            .map_err(|e| format!("IShellWindows::FindWindowSW(CSIDL_DESKTOP) failed: {e}"))?;

        let service_provider: IServiceProvider = desktop_disp
            .cast()
            .map_err(|e| format!("cast desktop IDispatch to IServiceProvider failed: {e}"))?;
        let shell_browser: IShellBrowser = service_provider
            .QueryService(&SID_STopLevelBrowser)
            .map_err(|e| format!("QueryService(SID_STopLevelBrowser) failed: {e}"))?;

        let shell_view: IShellView = shell_browser
            .QueryActiveShellView()
            .map_err(|e| format!("IShellBrowser::QueryActiveShellView failed: {e}"))?;
        let bg_disp: IDispatch = shell_view
            .GetItemObject(SVGIO_BACKGROUND)
            .map_err(|e| format!("IShellView::GetItemObject(SVGIO_BACKGROUND) failed: {e}"))?;

        let folder_view: IShellFolderViewDual = bg_disp
            .cast()
            .map_err(|e| format!("cast background IDispatch to IShellFolderViewDual failed: {e}"))?;
        let app_disp: IDispatch = folder_view
            .Application()
            .map_err(|e| format!("IShellFolderViewDual::Application failed: {e}"))?;

        app_disp
            .cast()
            .map_err(|e| format!("cast Application IDispatch to IShellDispatch2 failed: {e}"))
    }
}

fn launch_via_explorer(target: &str, working_dir: Option<&str>) -> Result<(), String> {
    let target_owned = target.to_string();
    let working_dir_owned = working_dir.map(str::to_string);

    with_sta_com(move || {
        let shell_dispatch = acquire_explorer_shell_dispatch()?;
        let v_dir = match working_dir_owned.as_deref() {
            Some(dir) => VARIANT::from(dir),
            None => VARIANT::default(),
        };
        unsafe {
            let _ = AllowSetForegroundWindow(ASFW_ANY);
            shell_dispatch
                .ShellExecute(
                    &BSTR::from(target_owned.as_str()),
                    &VARIANT::default(),
                    &v_dir,
                    &VARIANT::from("open"),
                    &VARIANT::from(SW_SHOWNORMAL.0),
                )
                .map_err(|e| format!("IShellDispatch2::ShellExecute failed: {e}"))
        }
    })
}

fn launch_via_shell_execute(target: &str, working_dir: Option<&str>) -> Result<(), String> {
    let target_wide: Vec<u16> = target.encode_utf16().chain(Some(0)).collect();
    let dir_wide: Option<Vec<u16>> = working_dir.map(|d| d.encode_utf16().chain(Some(0)).collect());
    let dir_pcwstr = match &dir_wide {
        Some(buf) => PCWSTR(buf.as_ptr()),
        None => PCWSTR::null(),
    };
    let ret = unsafe {
        ShellExecuteW(
            HWND(0 as _),
            windows::core::w!("open"),
            PCWSTR(target_wide.as_ptr()),
            PCWSTR::null(),
            dir_pcwstr,
            SW_SHOWNORMAL,
        )
    };
    let code = ret.0 as isize;
    if code <= 32 {
        Err(format!("ShellExecuteW failed with code {code}"))
    } else {
        Ok(())
    }
}

fn open_target(target: &str) {
    let normalized = normalize_launch_target(target);
    if normalized.is_empty() {
        return;
    }

    let working_dir = resolve_working_dir(&normalized);
    match launch_via_explorer(&normalized, working_dir.as_deref()) {
        Ok(()) => {
            append_log(
                "INFO",
                &format!(
                    "Launched via Explorer COM: target='{normalized}', working_dir={working_dir:?}"
                ),
            );
        }
        Err(err) => {
            append_log(
                "WARN",
                &format!(
                    "Explorer COM launch failed for '{normalized}': {err}; falling back to ShellExecuteW"
                ),
            );
            if let Err(fallback_err) = launch_via_shell_execute(&normalized, working_dir.as_deref())
            {
                append_log(
                    "ERROR",
                    &format!(
                        "ShellExecuteW fallback also failed for '{normalized}': {fallback_err}"
                    ),
                );
            } else {
                append_log(
                    "INFO",
                    &format!("Launched via ShellExecuteW fallback: target='{normalized}'"),
                );
            }
        }
    }
}

fn is_process_running(process_name: &str) -> bool {
    if process_name.trim().is_empty() {
        return false;
    }
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return false;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };

        let target_name = process_name.to_lowercase();
        let mut found = false;

        if Process32FirstW(snapshot, &mut entry).is_ok() {
            loop {
                let exe_name = String::from_utf16_lossy(&entry.szExeFile)
                    .trim_matches('\0')
                    .to_lowercase();
                if exe_name == target_name {
                    found = true;
                    break;
                }
                if Process32NextW(snapshot, &mut entry).is_err() {
                    break;
                }
            }
        }

        let _ = CloseHandle(snapshot);
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_clipboard_read_write() {
        let test_str = "hello_radial_clipboard_test_12345";
        assert!(set_clipboard_text(test_str));
        let read = read_clipboard_text();
        assert_eq!(read.as_deref(), Some(test_str));
    }

    #[test]
    fn test_resolve_target_slot_explicit() {
        let config = json!({
            "wheels": [
                {
                    "name": "主轮盘",
                    "segments": [
                        { "label": "1", "items": [] },
                        { "label": "2", "items": [] }
                    ]
                },
                {
                    "name": "剪切板",
                    "kind": "clipboard",
                    "segments": [
                        { "label": "槽位1", "items": [] },
                        { "label": "槽位2", "items": [] }
                    ]
                }
            ]
        });

        let action = json!({
            "wheelIndex": 1,
            "segmentIndex": 0
        });

        let slot = resolve_target_slot(&config, &action);
        assert_eq!(slot, Some((1, 0)));
    }

    #[test]
    fn test_resolve_target_slot_implicit_fallback() {
        let config = json!({
            "wheels": [
                {
                    "name": "主轮盘",
                    "segments": [
                        { "label": "1", "items": [] }
                    ]
                },
                {
                    "name": "剪切板",
                    "kind": "clipboard",
                    "segments": [
                        { "label": "槽位1", "items": [] },
                        { "label": "槽位2", "items": [] }
                    ]
                }
            ]
        });

        let action = json!({
            "segmentIndex": 1
        });

        let slot = resolve_target_slot(&config, &action);
        assert_eq!(slot, Some((1, 1)));
    }

    #[test]
    fn test_is_extended_vk() {
        // 方向键、导航键、Win 键、右修饰键、多媒体/NumLock/小键盘除号等扩展键
        for vk in [
            0x21, 0x24, 0x25, 0x28, 0x2C, 0x2D, 0x2E, 0x5B, 0x5C, 0x5D, 0x6F, 0x90, 0xA3, 0xA5,
            0xA6, 0xB7,
        ] {
            assert!(is_extended_vk(vk), "expected 0x{vk:02X} to be extended");
        }
        // 普通字母与左修饰键不是扩展键
        for vk in [b'A', b'C', b'V', 0x0D, 0x10, 0x11, 0x12, 0x20, 0xA2, 0xA4] {
            assert!(!is_extended_vk(vk), "expected 0x{vk:02X} not to be extended");
        }
    }

    #[test]
    fn test_normalize_launch_target() {
        assert_eq!(normalize_launch_target("   "), "");
        assert_eq!(
            normalize_launch_target(r#"  "C:\Program Files\App\app.exe"  "#),
            r#"C:\Program Files\App\app.exe"#
        );
        assert_eq!(
            normalize_launch_target(r#"C:\Windows\notepad.exe"#),
            r#"C:\Windows\notepad.exe"#
        );
        assert_eq!(
            normalize_launch_target("  https://example.com/path?a=1  "),
            "https://example.com/path?a=1"
        );
        // 内部存在额外双引号时不剥离外层双引号
        assert_eq!(
            normalize_launch_target(r#""C:\App\tool.exe" --arg "foo""#),
            r#""C:\App\tool.exe" --arg "foo""#
        );
    }

    #[test]
    fn test_resolve_working_dir() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let temp_dir = std::env::temp_dir().join(format!(
            "joy_radial_wd_test_{}_{}",
            std::process::id(),
            unique
        ));
        std::fs::create_dir_all(&temp_dir).expect("create temp dir");

        let exe_path = temp_dir.join("sample.exe");
        let lnk_path = temp_dir.join("shortcut.LNK");
        let url_path = temp_dir.join("bookmark.url");
        std::fs::write(&exe_path, b"").expect("create temp exe");
        std::fs::write(&lnk_path, b"").expect("create temp lnk");
        std::fs::write(&url_path, b"").expect("create temp url");

        let expected_parent = temp_dir.to_string_lossy().into_owned();
        assert_eq!(
            resolve_working_dir(&exe_path.to_string_lossy()),
            Some(expected_parent)
        );
        assert_eq!(resolve_working_dir(&lnk_path.to_string_lossy()), None);
        assert_eq!(resolve_working_dir(&url_path.to_string_lossy()), None);
        assert_eq!(resolve_working_dir(&temp_dir.to_string_lossy()), None);
        assert_eq!(resolve_working_dir("https://example.com"), None);
        assert_eq!(resolve_working_dir("explorer.exe"), None);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn explorer_com_shell_dispatch_is_reachable() {
        let res = with_sta_com(|| acquire_explorer_shell_dispatch().map(|_| ()));
        assert!(
            res.is_ok(),
            "expected Explorer COM IShellDispatch2 to be reachable, got: {res:?}"
        );
    }

    #[test]
    #[ignore = "spawns a real winver.exe window via Explorer COM to verify PPID == explorer.exe"]
    fn verify_explorer_com_spawns_under_explorer() {
        use std::collections::{HashMap, HashSet};
        use std::time::Instant;
        use windows::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};

        fn snapshot_processes() -> HashMap<u32, (u32, String)> {
            let mut procs = HashMap::new();
            unsafe {
                let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
                    .expect("CreateToolhelp32Snapshot failed");
                let mut entry = PROCESSENTRY32W {
                    dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                    ..Default::default()
                };
                if Process32FirstW(snapshot, &mut entry).is_ok() {
                    loop {
                        let nul_pos = entry
                            .szExeFile
                            .iter()
                            .position(|&c| c == 0)
                            .unwrap_or(entry.szExeFile.len());
                        let exe_name = String::from_utf16_lossy(&entry.szExeFile[..nul_pos]);
                        procs.insert(
                            entry.th32ProcessID,
                            (entry.th32ParentProcessID, exe_name),
                        );
                        if Process32NextW(snapshot, &mut entry).is_err() {
                            break;
                        }
                    }
                }
                let _ = CloseHandle(snapshot);
            }
            procs
        }

        let before_pids: HashSet<u32> = snapshot_processes()
            .into_iter()
            .filter(|(_, (_, name))| name.eq_ignore_ascii_case("winver.exe"))
            .map(|(pid, _)| pid)
            .collect();

        launch_via_explorer(r"C:\Windows\System32\winver.exe", None)
            .expect("launch_via_explorer(winver.exe) failed");

        let deadline = Instant::now() + Duration::from_secs(3);
        let mut found: Option<(u32, u32, Option<String>)> = None;

        while Instant::now() < deadline {
            let procs = snapshot_processes();
            if let Some((&pid, &(ppid, _))) = procs.iter().find(|(&pid, (_, name))| {
                name.eq_ignore_ascii_case("winver.exe") && !before_pids.contains(&pid)
            }) {
                let parent_name = procs.get(&ppid).map(|(_, name)| name.clone());
                found = Some((pid, ppid, parent_name));
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }

        let (winver_pid, winver_ppid, parent_name) =
            found.expect("timed out waiting for new winver.exe process within 3s");

        // 立即关闭本次新建的 winver.exe，避免残留窗口
        unsafe {
            if let Ok(handle) = OpenProcess(PROCESS_TERMINATE, false, winver_pid) {
                let _ = TerminateProcess(handle, 0);
                let _ = CloseHandle(handle);
            }
        }

        let current_pid = std::process::id();
        println!(
            "[PPID VERIFY] test_pid={current_pid}, winver_pid={winver_pid}, winver_ppid={winver_ppid}, parent_name={parent_name:?}"
        );

        assert_ne!(
            winver_ppid, current_pid,
            "winver.exe PPID should not be the test process PID ({current_pid})"
        );
        assert!(
            parent_name
                .as_deref()
                .map(|n| n.eq_ignore_ascii_case("explorer.exe"))
                .unwrap_or(false),
            "expected winver.exe parent process to be explorer.exe, got: {parent_name:?} (ppid={winver_ppid})"
        );
    }
}
