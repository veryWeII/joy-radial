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
#[cfg(target_os = "windows")]
use std::os::windows::ffi::OsStrExt;
#[cfg(target_os = "windows")]
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::HWND,
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    },
};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogResult};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};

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
fn launch_elevated_copy() -> Result<(), String> {
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let working_directory = std::env::current_dir().map_err(|error| error.to_string())?;
    let arguments = std::env::args_os()
        .skip(1)
        .map(|argument| quote_windows_command_argument(&argument))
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
        return Err(format!("Windows 拒绝管理员重启请求（ShellExecuteW={status}）"));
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
        if let Some(perf_mode) = settings_part.get("performanceMode").and_then(|v| v.as_str()) {
            native_hook::apply_performance_mode(perf_mode);
        }
        if let Some(val) = settings_part
            .get("launchAtLogin")
            .or_else(|| settings_part.get("launch_at_login"))
        {
            let enable = val.as_bool().unwrap_or(false);
            if let Err(err) = autostart::set_launch_at_login(enable) {
                append_log("WARN", &format!("设置开机自启动失败: {err}"));
            } else {
                append_log(
                    "INFO",
                    &format!("开机自启动状态更新成功: launchAtLogin = {enable}"),
                );
            }
        }
        if let Some(val) = settings_part
            .get("contextMenuIntegration")
            .or_else(|| settings_part.get("context_menu_integration"))
        {
            let enable = val.as_bool().unwrap_or(false);
            if enable {
                if let Err(err) = shell_menu::register_shell_menu() {
                    append_log("WARN", &format!("设置右键菜单集成失败: {err}"));
                } else {
                    append_log(
                        "INFO",
                        "右键菜单集成状态更新成功: contextMenuIntegration = true",
                    );
                }
            } else {
                if let Err(err) = shell_menu::unregister_shell_menu() {
                    append_log("WARN", &format!("注销右键菜单集成失败: {err}"));
                } else {
                    append_log(
                        "INFO",
                        "右键菜单集成状态更新成功: contextMenuIntegration = false",
                    );
                }
            }
        }
        let _ = write_json_file(&app_settings_path, settings_part);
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
        launch_elevated_copy()?;
        append_log("INFO", "Administrator restart accepted; exiting current instance");
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(250));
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
    let local_path = PathBuf::from("app.log");
    let _ = fs::remove_file(&local_path);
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

fn handle_add_path(app: &AppHandle, target_path: &str) {
    append_log("INFO", &format!("Handling --add-path: {target_path}"));
    let path = std::path::Path::new(target_path);
    match config::append_path_to_user_config(path) {
        Ok((name, _)) => {
            append_log("INFO", &format!("Successfully added to wheel: {name}"));
            let full_config = config::get_full_app_config();
            let _ = app.emit(
                "config-updated",
                json!({
                    "config": full_config,
                    "wheelIndex": 0
                }),
            );
            native_hook::show_hud_message(app, "已添加到轮盘", &format!("已加入 [{name}]"));
        }
        Err(err) => {
            append_log("ERROR", &format!("Failed to append path to user config: {err}"));
            native_hook::show_hud_message(app, "添加失败", &format!("无法加入: {err}"));
        }
    }
}

fn handle_cli_args(app: &AppHandle, args: &[String]) {
    let mut handled_add_path = false;
    let mut iter = args.iter().peekable();
    while let Some(arg) = iter.next() {
        if arg == "--add-path" {
            if let Some(target) = iter.next() {
                handle_add_path(app, target);
                handled_add_path = true;
            }
        } else if let Some(target) = arg.strip_prefix("--add-path=") {
            handle_add_path(app, target);
            handled_add_path = true;
        }
    }

    if !handled_add_path && args.len() > 1 && !args.iter().any(|a| a == "--minimized" || a == "--start-minimized" || a == "--background") {
        show_main_window(app);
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
    std::env::set_var(
        "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
        "--disable-background-timer-throttling --disable-backgrounding-occluded-windows --disable-renderer-backgrounding",
    );
    append_log("INFO", "Application starting up in Tauri mode");
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            append_log("INFO", &format!("Single instance secondary launch with args: {:?}", args));
            let has_add_path = args.iter().any(|a| a == "--add-path" || a.starts_with("--add-path="));
            handle_cli_args(app, &args);
            if !has_add_path {
                show_main_window(app);
            }
        }))
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    api.prevent_close();
                    let _ = window.hide();
                    append_log("INFO", "Main window close intercepted; hidden to system tray");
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
            // 读取 app-settings.json 自愈注册表开机自启动项
            let config_dir = get_config_dir();
            let appdata_settings_path = config_dir.join("app-settings.json");
            let root_settings_path = std::env::current_dir()
                .unwrap_or_else(|_| std::path::PathBuf::from("."))
                .join("app-settings.json");
            let app_settings: config::AppSettings = config::read_json_file(&appdata_settings_path)
                .or_else(|| config::read_json_file(&root_settings_path))
                .unwrap_or_default();

            if app_settings.launch_at_login {
                if let Err(err) = autostart::set_launch_at_login(true) {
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

            let args: Vec<String> = std::env::args().collect();
            handle_cli_args(app.handle(), &args);
            let should_start_minimized = app_settings.start_minimized
                || args.iter().any(|arg| arg == "--minimized" || arg == "--start-minimized" || arg == "--background");

            if should_start_minimized {
                if let Some(main_win) = app.get_webview_window("main") {
                    let _ = main_win.hide();
                    append_log("INFO", "Main window started minimized to system tray per config/args");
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
                    match event {
                        TrayIconEvent::Click {
                            button: MouseButton::Left,
                            ..
                        }
                        | TrayIconEvent::DoubleClick {
                            button: MouseButton::Left,
                            ..
                        } => {
                            append_log("INFO", "Tray icon left click/double-click event triggered");
                            show_main_window(tray.app_handle());
                        }
                        _ => {}
                    }
                })
                .build(app)?;

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_, _| {});
}
