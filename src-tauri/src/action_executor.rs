use crate::config::{
    append_log, get_full_app_config, get_user_menu_config, save_user_menu_config,
};
use serde_json::Value;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HGLOBAL, HWND};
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
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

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

fn open_target(target: &str) {
    let wide: Vec<u16> = target.encode_utf16().chain(Some(0)).collect();
    unsafe {
        ShellExecuteW(
            HWND(0 as _),
            windows::core::w!("open"),
            PCWSTR(wide.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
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
}
