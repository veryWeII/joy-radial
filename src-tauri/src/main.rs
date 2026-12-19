// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod action_executor;
mod autostart;
#[cfg(feature = "break-guard")]
mod break_guard;
mod config;
mod icon_manager;
mod native_hook;
mod shell_menu;
mod status;
use config::{
    append_log, get_config_dir, get_log_file_path, write_json_file,
};
use serde_json::{json, Value};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
#[cfg(target_os = "windows")]
use std::os::windows::ffi::OsStrExt;
#[cfg(target_os = "windows")]
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::{
            CloseHandle, GetLastError, SetLastError, BOOL, ERROR_SUCCESS, HANDLE, HWND, LPARAM,
            WAIT_OBJECT_0, WAIT_TIMEOUT,
        },
        System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE},
        UI::{
            Shell::ShellExecuteW,
            WindowsAndMessaging::{
                ChangeWindowMessageFilter, ChangeWindowMessageFilterEx, EnumWindows, FindWindowExW,
                GetWindowThreadProcessId, HWND_MESSAGE, MSGFLT_ADD, MSGFLT_ALLOW, SW_SHOWNORMAL,
                WM_COPYDATA,
            },
        },
    },
};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogResult};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};

struct CloseToTrayState(Arc<AtomicBool>);

fn extract_wait_pid(args: &[String]) -> Option<u32> {
    let mut iter = args.iter().skip(1);
    while let Some(arg) = iter.next() {
        if arg == "--wait-pid" {
            if let Some(pid_str) = iter.next() {
                if let Ok(pid) = pid_str.parse::<u32>() {
                    return Some(pid);
                }
            }
        } else if let Some(pid_str) = arg.strip_prefix("--wait-pid=") {
            if let Ok(pid) = pid_str.parse::<u32>() {
                return Some(pid);
            }
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn wait_for_previous_process(pid: u32) {
    if pid == 0 || pid == std::process::id() {
        return;
    }

    struct HandleGuard(HANDLE);
    impl Drop for HandleGuard {
        fn drop(&mut self) {
            if !self.0.is_invalid() {
                unsafe {
                    let _ = CloseHandle(self.0);
                }
            }
        }
    }

    match unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) } {
        Ok(handle) if !handle.is_invalid() => {
            let _guard = HandleGuard(handle);
            append_log(
                "INFO",
                &format!("Waiting up to 5000ms for previous instance PID {pid} to exit"),
            );
            let wait_res = unsafe { WaitForSingleObject(handle, 5000) };
            if wait_res == WAIT_OBJECT_0 {
                append_log("INFO", &format!("Previous instance PID {pid} exited cleanly"));
            } else if wait_res == WAIT_TIMEOUT {
                append_log(
                    "WARN",
                    &format!("Timed out waiting for previous instance PID {pid} to exit"),
                );
            } else {
                append_log(
                    "WARN",
                    &format!("WaitForSingleObject for PID {pid} returned {}", wait_res.0),
                );
            }
        }
        Ok(_) | Err(_) => {
            append_log(
                "INFO",
                &format!("Previous instance PID {pid} already exited or unavailable"),
            );
        }
    }
}

fn has_add_path_arg(args: &[String]) -> bool {
    args.iter()
        .skip(1)
        .any(|a| a == "--add-path" || a.starts_with("--add-path="))
}

fn has_minimized_arg(args: &[String]) -> bool {
    args.iter()
        .skip(1)
        .any(|a| a == "--minimized" || a == "--start-minimized" || a == "--background")
}

fn has_show_main_arg(args: &[String]) -> bool {
    args.iter().skip(1).any(|a| a == "--show-main")
}

fn resolve_should_start_minimized(start_minimized_setting: bool, args: &[String]) -> bool {
    if has_add_path_arg(args) {
        return true;
    }
    if has_show_main_arg(args) {
        return false;
    }
    start_minimized_setting || has_minimized_arg(args)
}

fn extract_add_paths(args: &[String]) -> Vec<String> {
    let mut paths = Vec::new();
    let mut iter = args.iter().skip(1);
    while let Some(arg) = iter.next() {
        if arg == "--add-path" {
            if let Some(target) = iter.next() {
                paths.push(target.clone());
            }
        } else if let Some(target) = arg.strip_prefix("--add-path=") {
            paths.push(target.to_string());
        }
    }
    paths
}

#[cfg(target_os = "windows")]
fn allow_uipi_copydata_messages() {
    let current_pid = std::process::id();

    unsafe {
        if let Err(err) = ChangeWindowMessageFilter(WM_COPYDATA, MSGFLT_ADD) {
            append_log(
                "WARN",
                &format!("ChangeWindowMessageFilter(WM_COPYDATA) failed: {err}"),
            );
        } else {
            append_log(
                "INFO",
                "UIPI process filter updated: allowed WM_COPYDATA",
            );
        }
    }

    let mut allowed_windows: usize = 0;

    // 放行当前进程所有 message-only 窗口（包含 tauri-plugin-single-instance 隐藏消息窗口）
    let mut prev_hwnd = HWND(std::ptr::null_mut());
    for _ in 0..4096 {
        let next = unsafe { FindWindowExW(HWND_MESSAGE, prev_hwnd, PCWSTR::null(), PCWSTR::null()) };
        let Ok(hwnd) = next else {
            break;
        };
        if hwnd.0.is_null() {
            break;
        }
        let mut win_pid: u32 = 0;
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut win_pid));
        }
        if win_pid == current_pid {
            unsafe {
                if ChangeWindowMessageFilterEx(hwnd, WM_COPYDATA, MSGFLT_ALLOW, None).is_ok() {
                    allowed_windows += 1;
                }
            }
        }
        prev_hwnd = hwnd;
    }

    // 同时放行当前进程所有顶层窗口的 WM_COPYDATA
    struct EnumCtx {
        target_pid: u32,
        allowed: usize,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam.0 as *mut EnumCtx);
        let mut win_pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut win_pid));
        if win_pid == ctx.target_pid
            && ChangeWindowMessageFilterEx(hwnd, WM_COPYDATA, MSGFLT_ALLOW, None).is_ok()
        {
            ctx.allowed += 1;
        }
        BOOL(1)
    }

    let mut ctx = EnumCtx {
        target_pid: current_pid,
        allowed: 0,
    };
    unsafe {
        let _ = EnumWindows(Some(enum_proc), LPARAM((&mut ctx as *mut EnumCtx) as isize));
    }
    allowed_windows += ctx.allowed;

    append_log(
        "INFO",
        &format!("UIPI per-window filter updated: WM_COPYDATA allowed on {allowed_windows} window(s)"),
    );
}

#[cfg(target_os = "windows")]
fn quote_windows_command_argument(value: &std::ffi::OsStr) -> String {
    let value = value.to_string_lossy();
    if !value.is_empty() && !value.contains([' ', '\t', '"']) {
        return value.into_owned();
    }

    let mut quoted = String::with_capacity(value.len() + 2);
    quoted.push('"');
    let mut pending_backslashes = 0;

    for character in value.chars() {
        match character {
            '\\' => pending_backslashes += 1,
            '"' => {
                quoted.extend(std::iter::repeat_n('\\', pending_backslashes * 2 + 1));
                quoted.push('"');
                pending_backslashes = 0;
            }
            _ => {
                quoted.extend(std::iter::repeat_n('\\', pending_backslashes));
                quoted.push(character);
                pending_backslashes = 0;
            }
        }
    }

    quoted.extend(std::iter::repeat_n('\\', pending_backslashes * 2));
    quoted.push('"');
    quoted
}

#[cfg(target_os = "windows")]
fn to_wide_null(value: &std::ffi::OsStr) -> Vec<u16> {
    value.encode_wide().chain(Some(0)).collect()
}

#[cfg(target_os = "windows")]
fn build_elevated_args_from<I, S>(
    raw_args: I,
    current_pid: u32,
    preserve_startup_flags: bool,
) -> Vec<std::ffi::OsString>
where
    I: IntoIterator<Item = S>,
    S: Into<std::ffi::OsString>,
{
    let mut filtered = Vec::new();
    let mut iter = raw_args.into_iter().map(Into::into);

    while let Some(arg) = iter.next() {
        let arg_str = arg.to_string_lossy();
        if arg_str == "--add-path" || arg_str == "--wait-pid" {
            let _ = iter.next();
            continue;
        }
        if arg_str.starts_with("--add-path=")
            || arg_str.starts_with("--wait-pid=")
            || arg_str == "--elevate-attempted"
            || arg_str == "--show-main"
        {
            continue;
        }
        if !preserve_startup_flags
            && (arg_str == "--minimized"
                || arg_str == "--start-minimized"
                || arg_str == "--background"
                || arg_str == "--autostart")
        {
            continue;
        }
        filtered.push(arg);
    }

    if !preserve_startup_flags {
        filtered.push(std::ffi::OsString::from("--show-main"));
    }
    filtered.push(std::ffi::OsString::from("--elevate-attempted"));
    filtered.push(std::ffi::OsString::from("--wait-pid"));
    filtered.push(std::ffi::OsString::from(current_pid.to_string()));
    filtered
}

#[cfg(target_os = "windows")]
fn build_elevated_args(preserve_startup_flags: bool) -> Vec<std::ffi::OsString> {
    build_elevated_args_from(
        std::env::args_os().skip(1),
        std::process::id(),
        preserve_startup_flags,
    )
}

#[cfg(target_os = "windows")]
fn classify_elevate_error(status: isize, last_err: u32) -> String {
    // Windows 取消 UAC 时 ShellExecuteW 通常返回 SE_ERR_ACCESSDENIED (5)，GetLastError 为 ERROR_CANCELLED (1223)
    if last_err == 1223 || status == 1223 || status == 5 {
        return "已取消管理员授权（UAC）".to_string();
    }
    format!("Windows 拒绝管理员重启请求（ShellExecuteW={status}, Win32Error={last_err}）")
}

#[cfg(target_os = "windows")]
fn launch_elevated_copy(args: &[std::ffi::OsString]) -> Result<(), String> {
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let working_directory = std::env::current_dir().unwrap_or_else(|_| {
        executable
            .parent()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
    });
    let arguments = args
        .iter()
        .map(|argument| quote_windows_command_argument(argument))
        .collect::<Vec<_>>()
        .join(" ");

    let executable_wide = to_wide_null(executable.as_os_str());
    let arguments_wide = to_wide_null(std::ffi::OsStr::new(&arguments));
    let working_directory_wide = to_wide_null(working_directory.as_os_str());
    let parameter_pointer = if arguments.is_empty() {
        PCWSTR::null()
    } else {
        PCWSTR(arguments_wide.as_ptr())
    };

    unsafe {
        SetLastError(ERROR_SUCCESS);
    }
    let result = unsafe {
        ShellExecuteW(
            HWND(std::ptr::null_mut()),
            w!("runas"),
            PCWSTR(executable_wide.as_ptr()),
            parameter_pointer,
            PCWSTR(working_directory_wide.as_ptr()),
            SW_SHOWNORMAL,
        )
    };
    let status = result.0 as isize;
    if status <= 32 {
        let last_err = unsafe { GetLastError().0 };
        return Err(classify_elevate_error(status, last_err));
    }

    Ok(())
}

#[tauri::command]
async fn get_config() -> Result<Value, String> {
    append_log("INFO", "get_config invoked");
    let full_config = config::get_full_app_config();
    append_log("INFO", "get_config successfully returned AppConfig payload");
    Ok(full_config)
}

#[tauri::command]
async fn save_config(
    app: AppHandle,
    close_to_tray_state: tauri::State<'_, CloseToTrayState>,
    config: Value,
    _options: Option<Value>,
) -> Result<Value, String> {
    append_log("INFO", "save_config invoked");
    let dir = get_config_dir();
    let user_config_path = dir.join("user-config.json");
    let theme_config_path = dir.join("theme-config.json");
    let app_settings_path = dir.join("app-settings.json");

    if let Some(menu_part) = config.get("menuConfig") {
        let _ = write_json_file(&user_config_path, menu_part);
    } else if let Some(wheels_part) = config.get("wheels") {
        let payload = json!({
            "wheels": wheels_part,
            "activeWheelIndex": config.get("activeWheelIndex").unwrap_or(&json!(0))
        });
        let _ = write_json_file(&user_config_path, &payload);
    }

    if let Some(theme_part) = config.get("themeConfig") {
        let _ = write_json_file(&theme_config_path, theme_part);
    } else if let Some(theme_part) = config.get("theme") {
        let _ = write_json_file(&theme_config_path, theme_part);
    }

    if let Some(settings_part) = config.get("appSettings").or_else(|| config.get("settings")) {
        let prev_settings = config::load_app_settings();
        let mut launch_at_login_changed = false;

        if let Some(val) = settings_part
            .get("launchAtLogin")
            .or_else(|| settings_part.get("launch_at_login"))
        {
            let enable = val.as_bool().unwrap_or(false);
            if let Err(err) = autostart::set_launch_at_login(enable) {
                let err_msg = format!("设置开机自启动失败: {err}");
                append_log("ERROR", &err_msg);
                return Ok(json!({ "success": false, "error": err_msg }));
            }
            launch_at_login_changed = enable != prev_settings.launch_at_login;
            append_log(
                "INFO",
                &format!("开机自启动状态更新成功: launchAtLogin = {enable}"),
            );
        }

        if let Some(val) = settings_part
            .get("contextMenuIntegration")
            .or_else(|| settings_part.get("context_menu_integration"))
        {
            let enable = val.as_bool().unwrap_or(false);
            let menu_res = if enable {
                shell_menu::register_shell_menu()
            } else {
                shell_menu::unregister_shell_menu()
            };
            if let Err(err) = menu_res {
                let err_msg = if enable {
                    format!("启用右键菜单集成失败: {err}")
                } else {
                    format!("注销右键菜单集成失败: {err}")
                };
                append_log("ERROR", &err_msg);
                if launch_at_login_changed {
                    let _ = autostart::set_launch_at_login(prev_settings.launch_at_login);
                }
                return Ok(json!({ "success": false, "error": err_msg }));
            }
            append_log(
                "INFO",
                &format!("右键菜单集成状态更新成功: contextMenuIntegration = {enable}"),
            );
        }

        if let Err(err) = write_json_file(&app_settings_path, settings_part) {
            let err_msg = format!("保存应用设置文件失败: {err}");
            append_log("ERROR", &err_msg);
            return Ok(json!({ "success": false, "error": err_msg }));
        }

        if let Some(perf_mode) = settings_part.get("performanceMode").and_then(|v| v.as_str()) {
            native_hook::apply_performance_mode(perf_mode);
        }

        if let Some(close_to_tray_val) = settings_part
            .get("closeToTray")
            .or_else(|| settings_part.get("close_to_tray"))
            .and_then(|v| v.as_bool())
        {
            close_to_tray_state
                .0
                .store(close_to_tray_val, Ordering::Relaxed);
            append_log(
                "INFO",
                &format!("closeToTray 运行时状态已同步: {close_to_tray_val}"),
            );
        }
    }
    let _ = app.emit(
        "config-updated",
        json!({
            "config": config,
            "wheelIndex": config.get("activeWheelIndex")
        }),
    );

    append_log("INFO", "save_config completed successfully");
    Ok(json!({ "success": true }))
}

#[tauri::command]
async fn preview_config(app: AppHandle, config: Value) -> Result<(), String> {
    if let Some(settings_part) = config.get("appSettings").or_else(|| config.get("settings")) {
        if let Some(perf_mode) = settings_part.get("performanceMode").and_then(|v| v.as_str()) {
            native_hook::apply_performance_mode(perf_mode);
        }
    }
    let _ = app.emit(
        "config-updated",
        json!({
            "config": config
        }),
    );
    Ok(())
}

#[tauri::command]
async fn get_runtime_status() -> Result<Value, String> {
    let st = status::get_current_process_status();
    Ok(json!(st))
}

#[tauri::command]
async fn open_config_directory() -> Result<Value, String> {
    let dir = get_config_dir();
    std::process::Command::new("explorer")
        .arg(&dir)
        .spawn()
        .map_err(|error| error.to_string())?;
    Ok(json!({ "success": true }))
}

#[tauri::command]
async fn restart_as_admin(app: AppHandle) -> Result<Value, String> {
    #[cfg(target_os = "windows")]
    {
        if status::is_current_process_elevated() {
            append_log("INFO", "restart_as_admin called while already elevated");
            return Ok(json!({ "success": true }));
        }

        // 不透传 --minimized / --add-path 等标记，确保提权重启后主窗口正常显示
        let elevated_args = build_elevated_args(false);
        launch_elevated_copy(&elevated_args)?;
        append_log("INFO", "Administrator restart accepted; exiting current instance");
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(50));
            app.exit(0);
        });
        Ok(json!({ "success": true }))
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = app;
        Err("当前平台不支持自动提权重启。".to_string())
    }
}

#[tauri::command]
async fn selection_changed(_app: AppHandle, action: Option<Value>) -> Result<(), String> {
    action_executor::store_selected_action(action);
    Ok(())
}

#[tauri::command]
async fn write_debug_log(entry: Value) -> Result<(), String> {
    let mut dir = get_config_dir();
    dir.push("radial-drag-debug.jsonl");
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&dir) {
        if let Ok(line) = serde_json::to_string(&entry) {
            let _ = writeln!(file, "{}", line);
        }
    }
    Ok(())
}

#[tauri::command]
async fn get_debug_log_path() -> Result<String, String> {
    let mut dir = get_config_dir();
    dir.push("radial-drag-debug.jsonl");
    Ok(dir.to_string_lossy().to_string())
}

#[tauri::command]
async fn log_message(level: String, message: String) -> Result<(), String> {
    append_log(&level.to_uppercase(), &message);
    Ok(())
}

#[tauri::command]
async fn get_logs() -> Result<String, String> {
    let log_path = get_log_file_path();
    if !log_path.exists() {
        return Ok("Log file empty".to_string());
    }

    let mut file = fs::File::open(&log_path).map_err(|e| e.to_string())?;
    let file_len = file.metadata().map_err(|e| e.to_string())?.len();
    if file_len == 0 {
        return Ok("Log file empty".to_string());
    }

    const MAX_TAIL_BYTES: u64 = 64 * 1024;
    let (seek_offset, is_truncated) = if file_len > MAX_TAIL_BYTES {
        (file_len - MAX_TAIL_BYTES, true)
    } else {
        (0, false)
    };

    use std::io::{Read, Seek, SeekFrom};
    file.seek(SeekFrom::Start(seek_offset)).map_err(|e| e.to_string())?;

    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer).map_err(|e| e.to_string())?;

    let text = String::from_utf8_lossy(&buffer);
    let mut lines: Vec<&str> = text.lines().collect();

    // 如果从截断处读取，第一行大概率是残缺行，予以剔除
    if is_truncated && lines.len() > 1 {
        lines.remove(0);
    }

    // 仅向前端返回最新的 200 行日志
    let start_idx = lines.len().saturating_sub(200);
    let selected = &lines[start_idx..];
    let result = selected.join("\n");

    if result.is_empty() {
        Ok("Log file empty".to_string())
    } else {
        Ok(result)
    }
}

#[tauri::command]
async fn clear_logs() -> Result<(), String> {
    let log_path = get_log_file_path();
    let _ = fs::remove_file(&log_path);
    append_log("INFO", "Logs cleared");
    Ok(())
}

#[tauri::command]
async fn select_path(app: AppHandle, mode: Option<String>) -> Result<Option<String>, String> {
    let selection = match mode.as_deref() {
        Some("directory") => app
            .dialog()
            .file()
            .set_title("选择文件夹")
            .blocking_pick_folder(),
        Some("both") => match app
            .dialog()
            .message("请选择要添加的文件或文件夹。")
            .title("选择路径类型")
            .buttons(MessageDialogButtons::YesNoCancelCustom(
                "选择文件".to_string(),
                "选择文件夹".to_string(),
                "取消".to_string(),
            ))
            .blocking_show_with_result()
        {
            MessageDialogResult::Yes => app
                .dialog()
                .file()
                .set_title("选择文件")
                .blocking_pick_file(),
            MessageDialogResult::No => app
                .dialog()
                .file()
                .set_title("选择文件夹")
                .blocking_pick_folder(),
            MessageDialogResult::Custom(choice) if choice == "选择文件" => app
                .dialog()
                .file()
                .set_title("选择文件")
                .blocking_pick_file(),
            MessageDialogResult::Custom(choice) if choice == "选择文件夹" => app
                .dialog()
                .file()
                .set_title("选择文件夹")
                .blocking_pick_folder(),
            _ => None,
        },
        _ => app
            .dialog()
            .file()
            .set_title("选择文件")
            .blocking_pick_file(),
    };

    selection
        .map(|path| {
            path.into_path()
                .map(|path| path.to_string_lossy().into_owned())
                .map_err(|error| error.to_string())
        })
        .transpose()
}

#[tauri::command]
async fn toggle_radial_menu(app: AppHandle, show: Option<bool>) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("radial_menu") {
        let should_show = show.unwrap_or_else(|| !window.is_visible().unwrap_or(false));
        if should_show {
            let _ = window.show();
            let _ = window.set_focus();
        } else {
            let _ = window.hide();
        }
    }
    Ok(())
}

#[tauri::command]
async fn hide_hud_toast(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("hud_toast") {
        #[cfg(target_os = "windows")]
        if let Ok(raw_hwnd) = window.hwnd() {
            let hwnd = windows::Win32::Foundation::HWND(raw_hwnd.0 as _);
            unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::ShowWindow(
                    hwnd,
                    windows::Win32::UI::WindowsAndMessaging::SW_HIDE,
                );
            }
        }
        let _ = window.hide();
    }
    Ok(())
}

#[tauri::command]
async fn register_context_menu() -> Result<(), String> {
    shell_menu::register_shell_menu()
}

#[tauri::command]
async fn unregister_context_menu() -> Result<(), String> {
    shell_menu::unregister_shell_menu()
}

#[tauri::command]
async fn is_context_menu_registered() -> Result<bool, String> {
    Ok(shell_menu::is_shell_menu_registered())
}

fn handle_add_path(app: &AppHandle, target_path: &str, defer_hud: bool) {
    let normalized = config::normalize_cli_target_path(target_path);
    let normalized_str = normalized.to_string_lossy().to_string();
    append_log(
        "INFO",
        &format!("Handling --add-path: raw='{target_path}', normalized='{normalized_str}'"),
    );

    let (title, hint, full_config_opt) = match config::append_path_to_user_config(&normalized) {
        Ok((name, _)) => {
            append_log("INFO", &format!("Successfully added to wheel: {name}"));
            (
                "已添加到轮盘".to_string(),
                format!("已加入 [{name}]"),
                Some(config::get_full_app_config()),
            )
        }
        Err(err) => {
            append_log("ERROR", &format!("Failed to append path to user config: {err}"));
            ("添加失败".to_string(), format!("无法加入: {err}"), None)
        }
    };

    if defer_hud {
        let app_handle = app.clone();
        std::thread::spawn(move || {
            // 等待冷启动时 hud_toast / main WebView2 完成事件监听注册，避免丢失提示或卡住隐藏窗口
            std::thread::sleep(std::time::Duration::from_millis(1200));
            if let Some(full_config) = full_config_opt {
                let _ = app_handle.emit(
                    "config-updated",
                    json!({
                        "config": full_config,
                        "wheelIndex": 0
                    }),
                );
            }
            native_hook::show_hud_message(&app_handle, &title, &hint);
        });
    } else {
        if let Some(full_config) = full_config_opt {
            let _ = app.emit(
                "config-updated",
                json!({
                    "config": full_config,
                    "wheelIndex": 0
                }),
            );
        }
        native_hook::show_hud_message(app, &title, &hint);
    }
}
fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();

        #[cfg(target_os = "windows")]
        if let Ok(raw_hwnd) = window.hwnd() {
            use windows::Win32::UI::WindowsAndMessaging::{
                ShowWindow, SetForegroundWindow, BringWindowToTop, IsIconic, IsWindowVisible,
                SW_RESTORE, SW_SHOW, SW_SHOWNORMAL
            };
            use windows::Win32::Foundation::HWND;
            let hwnd = HWND(raw_hwnd.0 as _);
            unsafe {
                if IsIconic(hwnd).as_bool() {
                    let _ = ShowWindow(hwnd, SW_RESTORE);
                } else if !IsWindowVisible(hwnd).as_bool() {
                    let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
                } else {
                    let _ = ShowWindow(hwnd, SW_SHOW);
                }
                let _ = BringWindowToTop(hwnd);
                let _ = SetForegroundWindow(hwnd);
            }
        }
        append_log("INFO", "show_main_window: Main window successfully displayed and brought to foreground");
    } else {
        append_log("ERROR", "show_main_window: Main window not found");
    }
}


fn main() {
    let startup_args: Vec<String> = std::env::args().collect();

    // 若由旧进程提权重启拉起，先等待旧进程彻底释放单实例锁与 WebView2 资源
    #[cfg(target_os = "windows")]
    if let Some(wait_pid) = extract_wait_pid(&startup_args) {
        wait_for_previous_process(wait_pid);
    }

    std::env::set_var(
        "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
        "--disable-background-timer-throttling --disable-backgrounding-occluded-windows --disable-renderer-backgrounding",
    );
    append_log("INFO", "Application starting up in Tauri mode");

    let initial_app_settings = config::load_app_settings();

    // 启动早期自动提权：跳过 debug 模式、已尝试提权（防循环）及 --add-path 副进程
    #[cfg(target_os = "windows")]
    {
        let has_elevate_attempted = startup_args.iter().skip(1).any(|a| a == "--elevate-attempted");
        let has_add_path = has_add_path_arg(&startup_args);
        let should_try_auto_elevate =
            !cfg!(debug_assertions) && !has_elevate_attempted && !has_add_path;
        if should_try_auto_elevate
            && initial_app_settings.run_as_admin
            && !status::is_current_process_elevated()
        {
            append_log("INFO", "runAsAdmin is enabled; attempting early elevated relaunch");
            let elevated_args = build_elevated_args(true);
            match launch_elevated_copy(&elevated_args) {
                Ok(()) => {
                    append_log(
                        "INFO",
                        "Early elevated relaunch succeeded; exiting standard instance",
                    );
                    std::process::exit(0);
                }
                Err(err) => {
                    append_log(
                        "WARN",
                        &format!(
                            "Early elevated relaunch failed or cancelled ({err}); continuing with standard privileges"
                        ),
                    );
                }
            }
        }
    }

    let close_to_tray = Arc::new(AtomicBool::new(initial_app_settings.close_to_tray));
    let close_to_tray_for_event = Arc::clone(&close_to_tray);

    let builder = tauri::Builder::default()
        .manage(CloseToTrayState(close_to_tray))
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            append_log("INFO", &format!("Single instance secondary launch with args: {:?}", args));
            let add_paths = extract_add_paths(&args);
            if !add_paths.is_empty() {
                for target_path in add_paths {
                    handle_add_path(app, &target_path, false);
                }
            } else if has_minimized_arg(&args) {
                append_log(
                    "INFO",
                    "Secondary launch requested minimized/background mode; keeping window state",
                );
            } else {
                show_main_window(app);
            }
        }))
        .on_window_event(move |window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    if close_to_tray_for_event.load(Ordering::Relaxed) {
                        api.prevent_close();
                        let _ = window.hide();
                        append_log("INFO", "Main window close intercepted; hidden to system tray");
                    } else {
                        append_log(
                            "INFO",
                            "Main window close requested with closeToTray=false; exiting application",
                        );
                        window.app_handle().exit(0);
                    }
                }
            }
        });

    #[cfg(feature = "break-guard")]
    let builder = builder.invoke_handler(tauri::generate_handler![
        get_config,
        save_config,
        preview_config,
        get_runtime_status,
        open_config_directory,
        restart_as_admin,
        selection_changed,
        write_debug_log,
        get_debug_log_path,
        log_message,
        get_logs,
        clear_logs,
        select_path,
        toggle_radial_menu,
        hide_hud_toast,
        register_context_menu,
        unregister_context_menu,
        is_context_menu_registered,
        icon_manager::import_icon_file,
        icon_manager::extract_app_icon,
        icon_manager::preview_app_icon,
        icon_manager::load_icon_data_url,
        icon_manager::list_cached_icons,
        icon_manager::scan_start_menu_apps,
        break_guard::get_break_guard_status,
        break_guard::get_break_guard_config,
        break_guard::save_break_guard_config,
        break_guard::snooze_break_guard,
        break_guard::reset_break_guard,
        break_guard::toggle_pause_break_guard,
        break_guard::preview_break_guard_alert,
    ]);

    #[cfg(not(feature = "break-guard"))]
    let builder = builder.invoke_handler(tauri::generate_handler![
        get_config,
        save_config,
        preview_config,
        get_runtime_status,
        open_config_directory,
        restart_as_admin,
        selection_changed,
        write_debug_log,
        get_debug_log_path,
        log_message,
        get_logs,
        clear_logs,
        select_path,
        toggle_radial_menu,
        hide_hud_toast,
        register_context_menu,
        unregister_context_menu,
        is_context_menu_registered,
        icon_manager::import_icon_file,
        icon_manager::extract_app_icon,
        icon_manager::preview_app_icon,
        icon_manager::load_icon_data_url,
        icon_manager::list_cached_icons,
        icon_manager::scan_start_menu_apps,
    ]);

    builder
        .setup(|app| {
            append_log(
                "INFO",
                "Tauri setup completed; Rust input hook enabled for Vue radial menu",
            );

            // 放行低权限进程向当前进程发送 WM_COPYDATA，避免管理员模式下单实例通信/右键菜单被 UIPI 静默拦截
            #[cfg(target_os = "windows")]
            allow_uipi_copydata_messages();

            // 读取 app-settings.json 自愈注册表开机自启动与右键菜单项
            let app_settings = config::load_app_settings();

            if app_settings.launch_at_login {
                let is_dev_or_target_exe = cfg!(debug_assertions)
                    || std::env::current_exe()
                        .ok()
                        .map(|p| {
                            let lower = p.to_string_lossy().to_lowercase();
                            lower.contains(r"\target\debug\") || lower.contains(r"\target\release\")
                        })
                        .unwrap_or(false);

                if is_dev_or_target_exe && autostart::has_existing_valid_entry() {
                    append_log(
                        "INFO",
                        "启动自愈: 当前为开发/构建目录二进制且注册表已有有效安装路径，跳过覆盖开机自启动项",
                    );
                } else if let Err(err) = autostart::set_launch_at_login(true) {
                    append_log("WARN", &format!("启动自愈注册表自启动项失败: {err}"));
                } else {
                    append_log("INFO", "启动自愈: 已同步注册表开机自启动路径");
                }
            }

            if app_settings.context_menu_integration {
                if let Err(err) = shell_menu::register_shell_menu() {
                    append_log("WARN", &format!("启动自愈注册表右键菜单集成失败: {err}"));
                } else {
                    append_log("INFO", "启动自愈: 已同步 Windows 资源管理器右键菜单注册表");
                }
            }

            // 预对齐隐藏的 radial_menu 窗口尺寸与位置并预填充 LAST_MONITOR 缓存
            if let Some(radial_win) = app.get_webview_window("radial_menu") {
                let (left, top, width, height) = native_hook::init_monitor_cache();
                let _ = radial_win.set_position(tauri::Position::Physical(tauri::PhysicalPosition::new(
                    left,
                    top,
                )));
                let _ = radial_win.set_size(tauri::Size::Physical(tauri::PhysicalSize::new(
                    width as u32,
                    height as u32,
                )));

                #[cfg(target_os = "windows")]
                if let Ok(raw_hwnd) = radial_win.hwnd() {
                    use windows::Win32::UI::WindowsAndMessaging::{SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE};
                    let hwnd = HWND(raw_hwnd.0 as _);
                    unsafe {
                        let _ = SetWindowPos(
                            hwnd,
                            HWND_TOPMOST,
                            left,
                            top,
                            width,
                            height,
                            SWP_NOACTIVATE,
                        );
                    }
                }
            }

            // 设置 hud_toast 窗口 100% 鼠标穿透、无焦点且不在任务栏/Alt+Tab显示
            if let Some(hud_win) = app.get_webview_window("hud_toast") {
                #[cfg(target_os = "windows")]
                if let Ok(raw_hwnd) = hud_win.hwnd() {
                    use windows::Win32::UI::WindowsAndMessaging::{
                        GetWindowLongW, SetWindowLongW, GWL_EXSTYLE,
                        WS_EX_TRANSPARENT, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_LAYERED, WS_EX_TOPMOST
                    };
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

            let args: Vec<String> = std::env::args().collect();
            let add_paths = extract_add_paths(&args);
            let should_start_minimized =
                resolve_should_start_minimized(app_settings.start_minimized, &args);

            if !should_start_minimized {
                show_main_window(app.handle());
            } else {
                append_log(
                    "INFO",
                    "Main window kept hidden on startup to system tray per config/args",
                );
            }

            for target_path in add_paths {
                handle_add_path(app.handle(), &target_path, true);
            }

            native_hook::start_global_hook(app.handle().clone());
            #[cfg(feature = "break-guard")]
            break_guard::init(app.handle());
            let toggle = MenuItem::with_id(app, "toggle", "显示控制台", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle, &quit])?;

            let tray_icon = app
                .default_window_icon()
                .cloned()
                .unwrap_or_else(|| tauri::include_image!("icons/icon.png"));

            let _tray = TrayIconBuilder::with_id("main-tray")
                .icon(tray_icon)
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "toggle" => {
                        show_main_window(app);
                    }
                    "quit" => {
                        append_log("INFO", "Quit requested from system tray");
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        append_log("INFO", "Tray icon left click (Up) event triggered");
                        show_main_window(tray.app_handle());
                    }
                })
                .build(app)?;

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_, _| {});
}

#[cfg(test)]
mod tests {
    use super::{
        extract_add_paths, extract_wait_pid, has_add_path_arg, has_minimized_arg,
        has_show_main_arg, resolve_should_start_minimized,
    };

    #[cfg(target_os = "windows")]
    use super::{build_elevated_args_from, classify_elevate_error};

    #[cfg(target_os = "windows")]
    #[test]
    fn build_elevated_args_strips_transient_and_startup_flags_when_not_preserved() {
        let args = [
            "--add-path",
            r"C:\My Folder\test.txt",
            r"--add-path=D:\.",
            "--minimized",
            "--start-minimized",
            "--background",
            "--autostart",
            "--wait-pid",
            "1111",
            "--wait-pid=2222",
            "--elevate-attempted",
            "--show-main",
            "--custom-flag",
        ];

        let result: Vec<String> = build_elevated_args_from(args, 9876, false)
            .into_iter()
            .map(|s| s.to_string_lossy().into_owned())
            .collect();

        assert_eq!(
            result,
            vec![
                "--custom-flag",
                "--show-main",
                "--elevate-attempted",
                "--wait-pid",
                "9876"
            ]
        );
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn build_elevated_args_preserves_startup_flags_when_requested() {
        let args = [
            "--autostart",
            "--minimized",
            "--show-main",
            "--add-path",
            r"D:\.",
            "--wait-pid",
            "4321",
        ];

        let result: Vec<String> = build_elevated_args_from(args, 5555, true)
            .into_iter()
            .map(|s| s.to_string_lossy().into_owned())
            .collect();

        assert_eq!(
            result,
            vec![
                "--autostart",
                "--minimized",
                "--elevate-attempted",
                "--wait-pid",
                "5555"
            ]
        );
    }

    #[test]
    fn resolve_should_start_minimized_respects_show_main_and_add_path_precedence() {
        let show_main_args: Vec<String> = ["joy-radial.exe", "--show-main"]
            .into_iter()
            .map(String::from)
            .collect();
        assert!(has_show_main_arg(&show_main_args));
        assert!(!resolve_should_start_minimized(true, &show_main_args));

        let show_main_with_add_path: Vec<String> =
            ["joy-radial.exe", "--show-main", "--add-path", r"D:\."]
                .into_iter()
                .map(String::from)
                .collect();
        assert!(resolve_should_start_minimized(
            true,
            &show_main_with_add_path
        ));
        assert!(resolve_should_start_minimized(
            false,
            &show_main_with_add_path
        ));

        let plain_args = vec!["joy-radial.exe".to_string()];
        assert!(resolve_should_start_minimized(true, &plain_args));
        assert!(!resolve_should_start_minimized(false, &plain_args));

        let min_args = vec!["joy-radial.exe".to_string(), "--minimized".to_string()];
        assert!(resolve_should_start_minimized(false, &min_args));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn classify_elevate_error_recognizes_uac_cancellation() {
        assert_eq!(classify_elevate_error(5, 0), "已取消管理员授权（UAC）");
        assert_eq!(classify_elevate_error(5, 1223), "已取消管理员授权（UAC）");
        assert_eq!(classify_elevate_error(0, 1223), "已取消管理员授权（UAC）");
        assert!(classify_elevate_error(2, 2).contains("ShellExecuteW=2"));
    }

    #[test]
    fn cli_arg_extractors_parse_wait_pid_and_add_paths() {
        let args: Vec<String> = [
            "joy-radial.exe",
            "--wait-pid",
            "4242",
            "--add-path",
            r"C:\Users\demo\.",
            r"--add-path=D:\.",
            "--minimized",
        ]
        .into_iter()
        .map(String::from)
        .collect();

        assert_eq!(extract_wait_pid(&args), Some(4242));
        assert!(has_add_path_arg(&args));
        assert!(has_minimized_arg(&args));
        assert_eq!(
            extract_add_paths(&args),
            vec![r"C:\Users\demo\.".to_string(), r"D:\.".to_string()]
        );
    }
}
