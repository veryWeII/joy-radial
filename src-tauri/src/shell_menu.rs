use std::env;

#[cfg(target_os = "windows")]
use windows::core::PCWSTR;
#[cfg(target_os = "windows")]
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
#[cfg(target_os = "windows")]
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegOpenKeyExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ,
};

#[cfg(target_os = "windows")]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(target_os = "windows")]
struct KeyGuard(HKEY);

#[cfg(target_os = "windows")]
impl Drop for KeyGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = RegCloseKey(self.0);
            }
        }
    }
}

#[allow(dead_code)]
const MENU_TEXT: &str = "添加到 JoyRadial 轮盘";
#[allow(dead_code)]
const SUBKEY_TARGETS: &[(&str, &str)] = &[
    ("Software\\Classes\\*\\shell\\JoyRadialAdd", "%1"),
    ("Software\\Classes\\Directory\\shell\\JoyRadialAdd", "%1"),
    ("Software\\Classes\\Directory\\Background\\shell\\JoyRadialAdd", "%V"),
];

pub fn register_shell_menu() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let exe_path =
            env::current_exe().map_err(|e| format!("获取当前可执行文件路径失败: {}", e))?;
        let path_str = exe_path.to_string_lossy();
        let clean_path = path_str.strip_prefix(r"\\?\").unwrap_or(&path_str);
        let icon_val = format!("\"{}\",0", clean_path);
        let icon_val_wide = to_wide_null(&icon_val);
        let icon_name_wide = to_wide_null("Icon");
        let menu_text_wide = to_wide_null(MENU_TEXT);

        for (base_key_path, arg_placeholder) in SUBKEY_TARGETS {
            let base_key_wide = to_wide_null(base_key_path);
            let mut hkey = HKEY::default();
            let status = unsafe {
                RegCreateKeyExW(
                    HKEY_CURRENT_USER,
                    PCWSTR::from_raw(base_key_wide.as_ptr()),
                    0,
                    PCWSTR::null(),
                    REG_OPTION_NON_VOLATILE,
                    KEY_WRITE,
                    None,
                    &mut hkey,
                    None,
                )
            };

            if status != ERROR_SUCCESS {
                return Err(format!(
                    "创建注册表项 {} 失败: Windows Error Code {}",
                    base_key_path, status.0
                ));
            }
            let _guard = KeyGuard(hkey);

            // 设置 (Default) 菜单项文本
            let text_bytes = unsafe {
                std::slice::from_raw_parts(
                    menu_text_wide.as_ptr() as *const u8,
                    menu_text_wide.len() * std::mem::size_of::<u16>(),
                )
            };
            let set_res = unsafe {
                RegSetValueExW(
                    hkey,
                    PCWSTR::null(),
                    0,
                    REG_SZ,
                    Some(text_bytes),
                )
            };
            if set_res != ERROR_SUCCESS {
                return Err(format!(
                    "设置菜单文本失败 ({}): Windows Error Code {}",
                    base_key_path, set_res.0
                ));
            }

            // 设置 Icon 键值
            let icon_bytes = unsafe {
                std::slice::from_raw_parts(
                    icon_val_wide.as_ptr() as *const u8,
                    icon_val_wide.len() * std::mem::size_of::<u16>(),
                )
            };
            let set_icon_res = unsafe {
                RegSetValueExW(
                    hkey,
                    PCWSTR::from_raw(icon_name_wide.as_ptr()),
                    0,
                    REG_SZ,
                    Some(icon_bytes),
                )
            };
            if set_icon_res != ERROR_SUCCESS {
                return Err(format!(
                    "设置菜单图标失败 ({}): Windows Error Code {}",
                    base_key_path, set_icon_res.0
                ));
            }

            // 创建 command 子项
            let cmd_path = format!("{}\\command", base_key_path);
            let cmd_path_wide = to_wide_null(&cmd_path);
            let mut cmd_hkey = HKEY::default();
            let cmd_status = unsafe {
                RegCreateKeyExW(
                    HKEY_CURRENT_USER,
                    PCWSTR::from_raw(cmd_path_wide.as_ptr()),
                    0,
                    PCWSTR::null(),
                    REG_OPTION_NON_VOLATILE,
                    KEY_WRITE,
                    None,
                    &mut cmd_hkey,
                    None,
                )
            };

            if cmd_status != ERROR_SUCCESS {
                return Err(format!(
                    "创建 command 注册表项失败 ({}): Windows Error Code {}",
                    cmd_path, cmd_status.0
                ));
            }
            let _cmd_guard = KeyGuard(cmd_hkey);

            let cmd_str = format!("\"{}\" --add-path \"{}\"", clean_path, arg_placeholder);
            let cmd_wide = to_wide_null(&cmd_str);
            let cmd_bytes = unsafe {
                std::slice::from_raw_parts(
                    cmd_wide.as_ptr() as *const u8,
                    cmd_wide.len() * std::mem::size_of::<u16>(),
                )
            };

            let set_cmd_res = unsafe {
                RegSetValueExW(
                    cmd_hkey,
                    PCWSTR::null(),
                    0,
                    REG_SZ,
                    Some(cmd_bytes),
                )
            };
            if set_cmd_res != ERROR_SUCCESS {
                return Err(format!(
                    "设置 command 命令失败 ({}): Windows Error Code {}",
                    cmd_path, set_cmd_res.0
                ));
            }
        }

        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        Err("右键菜单注册仅支持 Windows 系统".to_string())
    }
}

pub fn unregister_shell_menu() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        for (base_key_path, _) in SUBKEY_TARGETS {
            let key_wide = to_wide_null(base_key_path);
            let del_res = unsafe {
                RegDeleteTreeW(
                    HKEY_CURRENT_USER,
                    PCWSTR::from_raw(key_wide.as_ptr()),
                )
            };
            if del_res != ERROR_SUCCESS && del_res != ERROR_FILE_NOT_FOUND {
                return Err(format!(
                    "删除注册表项 {} 失败: Windows Error Code {}",
                    base_key_path, del_res.0
                ));
            }
        }
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        Ok(())
    }
}

pub fn is_shell_menu_registered() -> bool {
    #[cfg(target_os = "windows")]
    {
        let check_key = SUBKEY_TARGETS[0].0;
        let key_wide = to_wide_null(check_key);
        let mut hkey = HKEY::default();
        let status = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR::from_raw(key_wide.as_ptr()),
                0,
                KEY_READ,
                &mut hkey,
            )
        };
        if status == ERROR_SUCCESS {
            unsafe {
                let _ = RegCloseKey(hkey);
            }
            true
        } else {
            false
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}
