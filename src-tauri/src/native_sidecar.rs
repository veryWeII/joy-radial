use crate::{
    config::{append_log, get_config_dir},
    status::{self, NativeRuntimeStatus},
};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Manager};

const CONFIG_FILES: [&str; 3] = ["user-config.json", "theme-config.json", "app-settings.json"];

pub fn status(app: &AppHandle) -> NativeRuntimeStatus {
    let config_dir = get_config_dir();
    let candidates = native_exe_candidates(app);
    let executable = candidates.iter().find(|path| path.exists()).cloned();
    let mut result = status::get_native_status_for_path(
        executable
            .as_deref()
            .or_else(|| candidates.first().map(PathBuf::as_path)),
        &config_dir,
    );

    if executable.is_none() {
        result.error = Some(format!(
            "RadialNative.exe not found. Checked: {}",
            format_candidates(&candidates)
        ));
    }

    result
}

pub fn start(app: &AppHandle, restart: bool) -> Value {
    let executable = match resolve_native_exe(app) {
        Ok(path) => path,
        Err(error) => return json!({ "success": false, "error": error }),
    };
    let config_dir = match ensure_native_config(app) {
        Ok(path) => path,
        Err(error) => return json!({ "success": false, "error": error }),
    };

    if restart {
        let stopped = stop_for_path(&executable, &config_dir);
        if !stopped
            .get("success")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            return stopped;
        }
    }

    let current = status::get_native_status_for_path(Some(&executable), &config_dir);
    if current.running {
        return json!({
            "success": true,
            "alreadyRunning": true,
            "path": executable.to_string_lossy().to_string(),
            "status": current
        });
    }

    let mut command = native_command(&executable, &config_dir);
    if let Err(error) = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        return json!({
            "success": false,
            "error": format!("Failed to start Native sidecar: {error}"),
            "path": executable.to_string_lossy().to_string()
        });
    }

    let started = wait_for_state(&executable, &config_dir, true, Duration::from_secs(3));
    if !started.running {
        return json!({
            "success": false,
            "error": "Native process did not become visible after start; another RadialNative.exe path may hold its single-instance lock",
            "path": executable.to_string_lossy().to_string(),
            "status": started
        });
    }

    append_log(
        "INFO",
        &format!("Native sidecar started: {}", executable.display()),
    );
    json!({
        "success": true,
        "path": executable.to_string_lossy().to_string(),
        "status": started
    })
}

pub fn stop(app: &AppHandle) -> Value {
    let config_dir = get_config_dir();
    match resolve_native_exe(app) {
        Ok(executable) => stop_for_path(&executable, &config_dir),
        Err(_) => json!({
            "success": true,
            "alreadyStopped": true,
            "status": status(app)
        }),
    }
}

pub fn check(app: &AppHandle) -> Value {
    let executable = match resolve_native_exe(app) {
        Ok(path) => path,
        Err(error) => return json!({ "success": false, "error": error }),
    };
    let config_dir = match ensure_native_config(app) {
        Ok(path) => path,
        Err(error) => return json!({ "success": false, "error": error }),
    };
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or_default();
    let status_file = std::env::temp_dir().join(format!(
        "radial-native-status-{}-{nonce}.json",
        std::process::id()
    ));

    let mut command = native_command(&executable, &config_dir);
    let output = match command.arg("--status-file").arg(&status_file).output() {
        Ok(output) => output,
        Err(error) => {
            return json!({
                "success": false,
                "error": format!("Failed to run Native self-check: {error}"),
                "path": executable.to_string_lossy().to_string()
            })
        }
    };

    let status_text = fs::read_to_string(&status_file);
    let _ = fs::remove_file(&status_file);
    let status_text = match status_text {
        Ok(text) => text,
        Err(error) => {
            return json!({
                "success": false,
                "error": format!("Native self-check did not write status: {error}"),
                "path": executable.to_string_lossy().to_string()
            })
        }
    };
    let report: Value = match serde_json::from_str(&status_text) {
        Ok(report) => report,
        Err(error) => {
            return json!({
                "success": false,
                "error": format!("Native self-check returned invalid JSON: {error}"),
                "path": executable.to_string_lossy().to_string()
            })
        }
    };
    let command_ok = output.status.success();
    let report_ok = report.get("ok").and_then(Value::as_bool).unwrap_or(false);
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let error = (!command_ok || !report_ok).then(|| {
        if stderr.is_empty() {
            format!("Native self-check exited with {}", output.status)
        } else {
            stderr
        }
    });

    json!({
        "success": command_ok && report_ok,
        "error": error,
        "path": executable.to_string_lossy().to_string(),
        "status": report
    })
}

pub fn set_backend(app: &AppHandle, backend: &str, restart: bool) -> Value {
    let mut result = if backend.eq_ignore_ascii_case("native") {
        start(app, restart)
    } else {
        stop(app)
    };
    if let Some(object) = result.as_object_mut() {
        object.insert("backend".to_string(), json!(backend));
    }
    result
}

fn stop_for_path(executable: &Path, config_dir: &Path) -> Value {
    let current = status::get_native_status_for_path(Some(executable), config_dir);
    if !current.running {
        return json!({
            "success": true,
            "alreadyStopped": true,
            "path": executable.to_string_lossy().to_string(),
            "status": current
        });
    }

    let mut command = native_command(executable, config_dir);
    let shutdown_error = match command.arg("--shutdown").status() {
        Ok(exit_status) if exit_status.success() => None,
        Ok(exit_status) => Some(format!("Native shutdown exited with {exit_status}")),
        Err(error) => Some(format!("Native shutdown failed: {error}")),
    };
    let stopped = wait_for_state(executable, config_dir, false, Duration::from_millis(2500));
    if stopped.running {
        return json!({
            "success": false,
            "error": shutdown_error.unwrap_or_else(|| "Native process did not exit after its graceful shutdown request".to_string()),
            "path": executable.to_string_lossy().to_string(),
            "status": stopped
        });
    }

    append_log(
        "INFO",
        &format!("Native sidecar stopped: {}", executable.display()),
    );
    json!({
        "success": true,
        "path": executable.to_string_lossy().to_string(),
        "status": stopped
    })
}

fn wait_for_state(
    executable: &Path,
    config_dir: &Path,
    expected_running: bool,
    timeout: Duration,
) -> NativeRuntimeStatus {
    let deadline = Instant::now() + timeout;
    loop {
        let current = status::get_native_status_for_path(Some(executable), config_dir);
        if current.running == expected_running || Instant::now() >= deadline {
            return current;
        }
        thread::sleep(Duration::from_millis(250));
    }
}

fn native_command(executable: &Path, config_dir: &Path) -> Command {
    let mut command = Command::new(executable);
    if let Some(directory) = executable.parent() {
        command.current_dir(directory);
    }
    command.env("RADIAL_CONFIG_DIR", config_dir);
    hide_command_window(&mut command);
    command
}

fn ensure_native_config(app: &AppHandle) -> Result<PathBuf, String> {
    let config_dir = get_config_dir();
    fs::create_dir_all(&config_dir)
        .map_err(|error| format!("Failed to create Native config directory: {error}"))?;

    for file_name in CONFIG_FILES {
        let target = config_dir.join(file_name);
        if target.exists() {
            continue;
        }
        if let Some(source) = native_config_candidates(app, file_name)
            .into_iter()
            .find(|path| path.exists())
        {
            fs::copy(&source, &target).map_err(|error| {
                format!(
                    "Failed to seed Native config {} from {}: {error}",
                    target.display(),
                    source.display()
                )
            })?;
        }
    }

    Ok(config_dir)
}

fn native_config_candidates(app: &AppHandle, file_name: &str) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(resource_dir) = app.path().resource_dir() {
        push_unique_path(
            &mut candidates,
            resource_dir
                .join("native-win32")
                .join("config")
                .join(file_name),
        );
        push_unique_path(
            &mut candidates,
            resource_dir
                .join("resources")
                .join("native-win32")
                .join("config")
                .join(file_name),
        );
    }
    if let Ok(current_dir) = std::env::current_dir() {
        push_ancestor_config_candidates(&mut candidates, &current_dir, file_name);
    }
    if let Ok(current_exe) = std::env::current_exe() {
        if let Some(exe_dir) = current_exe.parent() {
            push_ancestor_config_candidates(&mut candidates, exe_dir, file_name);
        }
    }
    candidates
}

fn push_ancestor_config_candidates(paths: &mut Vec<PathBuf>, start: &Path, file_name: &str) {
    let mut current = Some(start);
    for _ in 0..8 {
        let Some(base) = current else {
            break;
        };
        push_unique_path(paths, base.join(file_name));
        current = base.parent();
    }
}

fn resolve_native_exe(app: &AppHandle) -> Result<PathBuf, String> {
    let candidates = native_exe_candidates(app);
    candidates
        .iter()
        .find(|path| path.exists())
        .cloned()
        .ok_or_else(|| {
            format!(
                "RadialNative.exe not found. Checked: {}",
                format_candidates(&candidates)
            )
        })
}

fn native_exe_candidates(app: &AppHandle) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(resource_dir) = app.path().resource_dir() {
        push_unique_path(
            &mut candidates,
            resource_dir.join("native-win32").join("RadialNative.exe"),
        );
        push_unique_path(
            &mut candidates,
            resource_dir
                .join("resources")
                .join("native-win32")
                .join("RadialNative.exe"),
        );
    }
    if let Ok(current_dir) = std::env::current_dir() {
        push_ancestor_native_candidates(&mut candidates, &current_dir);
    }
    if let Ok(current_exe) = std::env::current_exe() {
        if let Some(exe_dir) = current_exe.parent() {
            push_ancestor_native_candidates(&mut candidates, exe_dir);
        }
    }
    candidates
}

fn push_ancestor_native_candidates(paths: &mut Vec<PathBuf>, start: &Path) {
    let mut current = Some(start);
    for _ in 0..8 {
        let Some(base) = current else {
            break;
        };
        push_unique_path(
            paths,
            base.join("native-win32")
                .join("build")
                .join("Release")
                .join("RadialNative.exe"),
        );
        push_unique_path(paths, base.join("native-win32").join("RadialNative.exe"));
        push_unique_path(
            paths,
            base.join("resources")
                .join("native-win32")
                .join("RadialNative.exe"),
        );
        current = base.parent();
    }
}

fn push_unique_path(paths: &mut Vec<PathBuf>, path: PathBuf) {
    if !paths.iter().any(|candidate| candidate == &path) {
        paths.push(path);
    }
}

fn format_candidates(candidates: &[PathBuf]) -> String {
    candidates
        .iter()
        .map(|path| path.to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join("; ")
}

#[cfg(target_os = "windows")]
fn hide_command_window(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(target_os = "windows"))]
fn hide_command_window(_command: &mut Command) {}
