use std::env;

#[allow(dead_code)]
const RUN_KEY_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
#[allow(dead_code)]
const APP_NAME: &str = "JoyRadial";

#[cfg(target_os = "windows")]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn set_launch_at_login(enable: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
        use windows::Win32::System::Registry::{
            RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
            KEY_SET_VALUE, REG_SZ,
        };

        let subkey_wide = to_wide_null(RUN_KEY_PATH);
        let app_name_wide = to_wide_null(APP_NAME);
        let mut hkey = HKEY::default();

        let status = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR::from_raw(subkey_wide.as_ptr()),
                0,
                KEY_SET_VALUE,
                &mut hkey,
            )
        };

        if status != ERROR_SUCCESS {
            return Err(format!(
                "打开注册表启动项失败: Windows Error Code {}",
                status.0
            ));
        }

        struct KeyGuard(HKEY);
        impl Drop for KeyGuard {
            fn drop(&mut self) {
                if !self.0.is_invalid() {
                    unsafe {
                        let _ = RegCloseKey(self.0);
                    }
                }
            }
        }
        let _guard = KeyGuard(hkey);

        if enable {
            let exe_path =
                env::current_exe().map_err(|e| format!("获取当前可执行文件路径失败: {}", e))?;
            let path_str = exe_path.to_string_lossy();
            let clean_path = path_str.strip_prefix(r"\\?\").unwrap_or(&path_str);
            let formatted_path = format!("\"{clean_path}\" --minimized");
            let path_wide = to_wide_null(&formatted_path);
            let byte_slice = unsafe {
                std::slice::from_raw_parts(
                    path_wide.as_ptr() as *const u8,
                    path_wide.len() * std::mem::size_of::<u16>(),
                )
            };

            let set_res = unsafe {
                RegSetValueExW(
                    hkey,
                    PCWSTR::from_raw(app_name_wide.as_ptr()),
                    0,
                    REG_SZ,
                    Some(byte_slice),
                )
            };

            if set_res != ERROR_SUCCESS {
                return Err(format!(
                    "写入注册表自启动项失败: Windows Error Code {}",
                    set_res.0
                ));
            }
        } else {
            let del_res =
                unsafe { RegDeleteValueW(hkey, PCWSTR::from_raw(app_name_wide.as_ptr())) };
            if del_res != ERROR_SUCCESS && del_res != ERROR_FILE_NOT_FOUND {
                return Err(format!(
                    "删除注册表自启动项失败: Windows Error Code {}",
                    del_res.0
                ));
            }
        }

        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = enable;
        Ok(())
    }
}

pub fn is_launch_at_login_enabled() -> bool {
    #[cfg(target_os = "windows")]
    {
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::ERROR_SUCCESS;
        use windows::Win32::System::Registry::{
            RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE,
            REG_VALUE_TYPE,
        };

        let subkey_wide = to_wide_null(RUN_KEY_PATH);
        let app_name_wide = to_wide_null(APP_NAME);
        let mut hkey = HKEY::default();

        let status = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR::from_raw(subkey_wide.as_ptr()),
                0,
                KEY_QUERY_VALUE,
                &mut hkey,
            )
        };

        if status != ERROR_SUCCESS {
            return false;
        }

        struct KeyGuard(HKEY);
        impl Drop for KeyGuard {
            fn drop(&mut self) {
                if !self.0.is_invalid() {
                    unsafe {
                        let _ = RegCloseKey(self.0);
                    }
                }
            }
        }
        let _guard = KeyGuard(hkey);

        let mut val_type = REG_VALUE_TYPE::default();
        let mut byte_len: u32 = 0;

        let query_size_res = unsafe {
            RegQueryValueExW(
                hkey,
                PCWSTR::from_raw(app_name_wide.as_ptr()),
                None,
                Some(&mut val_type),
                None,
                Some(&mut byte_len),
            )
        };

        if query_size_res != ERROR_SUCCESS || byte_len <= 2 {
            return false;
        }

        let mut buffer: Vec<u8> = vec![0u8; byte_len as usize];
        let query_data_res = unsafe {
            RegQueryValueExW(
                hkey,
                PCWSTR::from_raw(app_name_wide.as_ptr()),
                None,
                Some(&mut val_type),
                Some(buffer.as_mut_ptr()),
                Some(&mut byte_len),
            )
        };

        if query_data_res != ERROR_SUCCESS {
            return false;
        }

        let u16_len = (byte_len as usize) / 2;
        let u16_slice =
            unsafe { std::slice::from_raw_parts(buffer.as_ptr() as *const u16, u16_len) };
        let s = String::from_utf16_lossy(u16_slice);
        let trimmed = s.trim_matches('\0').trim();
        !trimmed.is_empty()
    }

    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}
