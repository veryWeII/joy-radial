use crate::config::get_icons_dir;
use base64::Engine;
use serde::Serialize;
use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use tauri_plugin_dialog::DialogExt;
use windows::core::{Interface, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ,
};
use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED, STGM_READ,
};
use windows::Win32::UI::Shell::{
    IShellLinkW, SHGetFileInfoW, ShellLink, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, GetIconInfo, PrivateExtractIconsW, HICON, ICONINFO,
};

const MAX_IMPORT_ICON_BYTES: usize = 2 * 1024 * 1024;
const MAX_CACHED_ICONS: usize = 100;
const MAX_START_MENU_DEPTH: usize = 4;
const RPC_E_CHANGED_MODE_HR: i32 = 0x80010106u32 as i32;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedIconResult {
    pub icon_value: String,
    pub filename: String,
    pub data_url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedIconItem {
    pub icon_value: String,
    pub filename: String,
    pub data_url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartMenuApp {
    pub name: String,
    pub lnk_path: String,
    pub target_path: Option<String>,
}

struct ComInitGuard(bool);

impl Drop for ComInitGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

struct IconGuard(HICON);

impl Drop for IconGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = DestroyIcon(self.0);
            }
        }
    }
}

struct BitmapGuard(HBITMAP);

impl Drop for BitmapGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(self.0 .0));
            }
        }
    }
}

struct ScreenDcGuard(HDC);

impl Drop for ScreenDcGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = ReleaseDC(HWND(std::ptr::null_mut()), self.0);
            }
        }
    }
}

/// 计算确定性 64 位 FNV-1a 哈希。
fn fnv1a64(bytes: &[u8]) -> u64 {
    const OFFSET_BASIS: u64 = 0xcbf29ce484222325;
    const FNV_PRIME: u64 = 0x100000001b3;
    let mut hash = OFFSET_BASIS;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

/// 校验缓存图标文件名，拒绝空串、路径分隔符、上级引用及非 `[a-zA-Z0-9._-]` 字符。
fn validate_safe_filename(filename: &str) -> Result<(), String> {
    if filename.is_empty()
        || filename == "."
        || filename.contains('/')
        || filename.contains('\\')
        || filename.contains("..")
    {
        return Err("非法的图标文件名".to_string());
    }
    if !filename
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err("图标文件名包含非法字符".to_string());
    }
    Ok(())
}

fn mime_for_ext(ext: &str) -> Option<&'static str> {
    match ext.trim_start_matches('.').to_ascii_lowercase().as_str() {
        "png" => Some("image/png"),
        "svg" => Some("image/svg+xml"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "ico" => Some("image/x-icon"),
        _ => None,
    }
}

fn encode_data_url(mime: &str, bytes: &[u8]) -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    format!("data:{mime};base64,{encoded}")
}

/// 展开 Windows 风格 `%VAR%` 环境变量（如 `%SystemRoot%`、`%ProgramFiles%` 等）。
fn expand_env_vars(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find('%') {
        result.push_str(&rest[..start]);
        let after_start = &rest[start + 1..];
        if let Some(end) = after_start.find('%') {
            let var_name = &after_start[..end];
            if !var_name.is_empty() {
                if let Ok(val) = std::env::var(var_name) {
                    result.push_str(&val);
                    rest = &after_start[end + 1..];
                    continue;
                }
            }
            // 未匹配到环境变量时保留原文本，从下一个 % 起继续扫描
            result.push('%');
            rest = after_start;
        } else {
            result.push('%');
            rest = after_start;
            break;
        }
    }
    result.push_str(rest);
    result
}

fn to_wide_null(value: &OsStr) -> Vec<u16> {
    value.encode_wide().chain(Some(0)).collect()
}

fn utf16_buf_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

/// 通过 COM `IShellLinkW` 解析 `.lnk` 快捷方式的目标路径、图标路径与图标索引。
fn resolve_lnk(lnk_path: &Path) -> Option<(Option<PathBuf>, Option<PathBuf>, i32)> {
    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    // 仅在 CoInitializeEx 成功时释放 COM；遇到 RPC_E_CHANGED_MODE 绝不调用 CoUninitialize。
    let _com_guard = if hr.is_ok() {
        ComInitGuard(true)
    } else if hr.0 == RPC_E_CHANGED_MODE_HR {
        ComInitGuard(false)
    } else {
        return None;
    };

    let shell_link: IShellLinkW =
        unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }.ok()?;
    let persist_file: IPersistFile = shell_link.cast().ok()?;
    let wide_lnk = to_wide_null(lnk_path.as_os_str());
    unsafe { persist_file.Load(PCWSTR(wide_lnk.as_ptr()), STGM_READ) }.ok()?;

    let mut target_buf = vec![0u16; 1024];
    let target_path = unsafe {
        shell_link
            .GetPath(&mut target_buf, std::ptr::null_mut(), 0)
            .ok()
    }
    .and_then(|_| {
        let raw = utf16_buf_to_string(&target_buf);
        let expanded = expand_env_vars(raw.trim());
        if expanded.is_empty() {
            None
        } else {
            Some(PathBuf::from(expanded))
        }
    });

    let mut icon_buf = vec![0u16; 1024];
    let mut icon_idx: i32 = 0;
    let icon_path = unsafe { shell_link.GetIconLocation(&mut icon_buf, &mut icon_idx).ok() }
        .and_then(|_| {
            let raw = utf16_buf_to_string(&icon_buf);
            let expanded = expand_env_vars(raw.trim());
            if expanded.is_empty() {
                None
            } else {
                Some(PathBuf::from(expanded))
            }
        });

    Some((target_path, icon_path, icon_idx))
}

fn try_private_extract_icon(path: &Path, icon_index: i32) -> Option<HICON> {
    let wide = to_wide_null(path.as_os_str());
    if wide.len() > 260 {
        return None;
    }
    let mut path_buf = [0u16; 260];
    path_buf[..wide.len()].copy_from_slice(&wide);

    let mut icons = [HICON::default(); 1];
    let mut icon_id: u32 = 0;
    let count = unsafe {
        PrivateExtractIconsW(
            &path_buf,
            icon_index,
            64,
            64,
            Some(&mut icons),
            Some(&mut icon_id as *mut u32),
            0,
        )
    };
    if count > 0 && !icons[0].is_invalid() {
        Some(icons[0])
    } else {
        None
    }
}

fn try_sh_get_file_icon(path: &Path) -> Option<HICON> {
    let wide = to_wide_null(path.as_os_str());
    let mut shfi = SHFILEINFOW::default();
    let res = unsafe {
        SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut shfi),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        )
    };
    if res != 0 && !shfi.hIcon.is_invalid() {
        Some(shfi.hIcon)
    } else {
        None
    }
}

fn read_bitmap_bgra(
    hdc: HDC,
    hbm: HBITMAP,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, String> {
    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width as i32,
            // 负高度表示自顶向下的 DIB，与 PNG 行序一致
            biHeight: -(height as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut buf = vec![0u8; (width as usize) * (height as usize) * 4];
    let scanlines = unsafe {
        GetDIBits(
            hdc,
            hbm,
            0,
            height,
            Some(buf.as_mut_ptr() as *mut _),
            &mut bmi,
            DIB_RGB_COLORS,
        )
    };
    if scanlines == 0 {
        return Err("GetDIBits 读取位图像素失败".to_string());
    }
    Ok(buf)
}

fn hicon_to_png_bytes(hicon: HICON) -> Result<Vec<u8>, String> {
    let mut icon_info = ICONINFO::default();
    unsafe { GetIconInfo(hicon, &mut icon_info) }
        .map_err(|e| format!("GetIconInfo 失败: {e}"))?;

    let _color_guard = BitmapGuard(icon_info.hbmColor);
    let _mask_guard = BitmapGuard(icon_info.hbmMask);

    let has_color = !icon_info.hbmColor.is_invalid();
    let has_mask = !icon_info.hbmMask.is_invalid();

    let (width, height) = if has_color {
        let mut bmp = BITMAP::default();
        let ret = unsafe {
            GetObjectW(
                HGDIOBJ(icon_info.hbmColor.0),
                size_of::<BITMAP>() as i32,
                Some(&mut bmp as *mut _ as *mut _),
            )
        };
        if ret == 0 {
            return Err("GetObjectW 获取颜色位图信息失败".to_string());
        }
        (bmp.bmWidth.max(0) as u32, bmp.bmHeight.unsigned_abs())
    } else if has_mask {
        let mut bmp = BITMAP::default();
        let ret = unsafe {
            GetObjectW(
                HGDIOBJ(icon_info.hbmMask.0),
                size_of::<BITMAP>() as i32,
                Some(&mut bmp as *mut _ as *mut _),
            )
        };
        if ret == 0 {
            return Err("GetObjectW 获取掩码位图信息失败".to_string());
        }
        // 单色图标的 hbmMask 上半部分为 AND 掩码、下半部分为 XOR 掩码，高度为图标高度两倍
        (bmp.bmWidth.max(0) as u32, bmp.bmHeight.unsigned_abs() / 2)
    } else {
        return Err("图标不包含有效位图".to_string());
    };

    if width == 0 || height == 0 {
        return Err("图标尺寸无效".to_string());
    }

    let dc = ScreenDcGuard(unsafe { GetDC(HWND(std::ptr::null_mut())) });
    if dc.0.is_invalid() {
        return Err("GetDC 获取屏幕上下文失败".to_string());
    }

    let mut pixels = if has_color {
        let mut color_pixels = read_bitmap_bgra(dc.0, icon_info.hbmColor, width, height)?;
        let has_alpha = color_pixels.chunks_exact(4).any(|px| px[3] != 0);
        if !has_alpha && has_mask {
            // 部分传统图标 alpha 通道全 0，需借助 AND 掩码恢复透明区域
            let mask_pixels = read_bitmap_bgra(dc.0, icon_info.hbmMask, width, height)?;
            for (px, mask) in color_pixels
                .chunks_exact_mut(4)
                .zip(mask_pixels.chunks_exact(4))
            {
                px[3] = if mask[0] == 0 { 255 } else { 0 };
            }
        }
        color_pixels
    } else {
        let mask_pixels = read_bitmap_bgra(dc.0, icon_info.hbmMask, width, height * 2)?;
        let pixel_count = (width as usize) * (height as usize);
        let mut rgba_from_mono = vec![0u8; pixel_count * 4];
        for i in 0..pixel_count {
            let and_white = mask_pixels[i * 4] != 0;
            let xor_white = mask_pixels[(pixel_count + i) * 4] != 0;
            let dst = &mut rgba_from_mono[i * 4..i * 4 + 4];
            if !and_white {
                let val = if xor_white { 255 } else { 0 };
                dst[0] = val;
                dst[1] = val;
                dst[2] = val;
                dst[3] = 255;
            } else if xor_white {
                // 反色像素回退为可见灰白，避免彻底丢失图形细节
                dst[0] = 255;
                dst[1] = 255;
                dst[2] = 255;
                dst[3] = 255;
            }
        }
        rgba_from_mono
    };

    // BGRA -> RGBA
    for px in pixels.chunks_exact_mut(4) {
        px.swap(0, 2);
    }

    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|e| format!("写入 PNG 头失败: {e}"))?;
        writer
            .write_image_data(&pixels)
            .map_err(|e| format!("编码 PNG 数据失败: {e}"))?;
    }
    Ok(out)
}

/// 从 `.lnk` / `.exe` / `.ico` / `.dll` 或任意文件提取高清图标并转为 RGBA PNG 字节。
fn extract_icon_to_png_bytes(path: &Path) -> Result<Vec<u8>, String> {
    if !path.exists() {
        return Err(format!("文件不存在: {}", path.display()));
    }

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let hicon = if ext == "lnk" {
        let mut found = None;
        if let Some((target, icon_loc, icon_idx)) = resolve_lnk(path) {
            if let Some(loc) = icon_loc.as_deref().filter(|p| p.exists()) {
                found = try_private_extract_icon(loc, icon_idx);
            }
            if found.is_none() {
                if let Some(tgt) = target.as_deref().filter(|p| p.exists()) {
                    found = try_private_extract_icon(tgt, 0);
                }
            }
            if found.is_none() {
                found = try_sh_get_file_icon(path);
            }
            if found.is_none() {
                if let Some(tgt) = target.as_deref().filter(|p| p.exists()) {
                    found = try_sh_get_file_icon(tgt);
                }
            }
        } else {
            found = try_sh_get_file_icon(path);
        }
        found
    } else if matches!(ext.as_str(), "exe" | "ico" | "dll") {
        try_private_extract_icon(path, 0).or_else(|| try_sh_get_file_icon(path))
    } else {
        try_sh_get_file_icon(path)
    };

    let hicon = hicon.ok_or_else(|| format!("无法从文件提取图标: {}", path.display()))?;
    let _icon_guard = IconGuard(hicon);
    hicon_to_png_bytes(_icon_guard.0)
}

fn format_icon_value(filename: &str) -> String {
    format!("iconfile:{filename}")
}

fn save_icon_and_build_result(
    prefix: &str,
    ext: &str,
    mime: &str,
    bytes: &[u8],
) -> Result<ImportedIconResult, String> {
    let hash16 = format!("{:016x}", fnv1a64(bytes));
    let filename = format!("{prefix}_{hash16}.{ext}");
    let dest = get_icons_dir().join(&filename);
    fs::write(&dest, bytes).map_err(|e| format!("写入图标缓存失败: {e}"))?;
    let data_url = encode_data_url(mime, bytes);
    Ok(ImportedIconResult {
        icon_value: format_icon_value(&filename),
        filename,
        data_url,
    })
}

/// 打开文件选择框导入自定义图片或提取 `.exe`/`.lnk`/`.ico` 图标并缓存到本地图标目录。
#[tauri::command]
pub async fn import_icon_file(app: tauri::AppHandle) -> Result<Option<ImportedIconResult>, String> {
    let picked = tokio::task::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title("选择图标或程序")
            .add_filter(
                "图标与程序",
                &["svg", "png", "ico", "jpg", "jpeg", "webp", "exe", "lnk"],
            )
            .blocking_pick_file()
    })
    .await
    .map_err(|e| format!("文件选择任务异常: {e}"))?;

    let Some(file_path) = picked else {
        return Ok(None);
    };
    let path = file_path.into_path().map_err(|e| e.to_string())?;

    let result = tokio::task::spawn_blocking(move || {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();

        if matches!(ext.as_str(), "exe" | "lnk" | "ico") {
            let png_bytes = extract_icon_to_png_bytes(&path)?;
            save_icon_and_build_result("custom", "png", "image/png", &png_bytes)
        } else if let Some(mime) = mime_for_ext(&ext) {
            let meta = fs::metadata(&path).map_err(|e| format!("读取文件信息失败: {e}"))?;
            if meta.len() > MAX_IMPORT_ICON_BYTES as u64 {
                return Err("图标文件大小不能超过 2MB".to_string());
            }
            let bytes = fs::read(&path).map_err(|e| format!("读取图标文件失败: {e}"))?;
            if bytes.len() > MAX_IMPORT_ICON_BYTES {
                return Err("图标文件大小不能超过 2MB".to_string());
            }
            save_icon_and_build_result("custom", &ext, mime, &bytes)
        } else {
            Err(format!("不支持的图标文件格式: {ext}"))
        }
    })
    .await
    .map_err(|e| format!("导入图标任务异常: {e}"))??;

    Ok(Some(result))
}

/// 提取指定程序或快捷方式图标并写入 `app_<hash16>.png`。
#[tauri::command]
pub async fn extract_app_icon(path: String) -> Result<ImportedIconResult, String> {
    let target = PathBuf::from(path.trim());
    if !target.exists() {
        return Err(format!("指定路径不存在: {}", target.display()));
    }

    tokio::task::spawn_blocking(move || {
        let png_bytes = extract_icon_to_png_bytes(&target)?;
        save_icon_and_build_result("app", "png", "image/png", &png_bytes)
    })
    .await
    .map_err(|e| format!("提取程序图标任务异常: {e}"))?
}

/// 仅在内存中提取程序图标并返回 PNG Data URL，不写入磁盘缓存。
#[tauri::command]
pub async fn preview_app_icon(path: String) -> Result<String, String> {
    let target = PathBuf::from(path.trim());
    if !target.exists() {
        return Err(format!("指定路径不存在: {}", target.display()));
    }

    tokio::task::spawn_blocking(move || {
        let png_bytes = extract_icon_to_png_bytes(&target)?;
        Ok(encode_data_url("image/png", &png_bytes))
    })
    .await
    .map_err(|e| format!("预览程序图标任务异常: {e}"))?
}

/// 按安全文件名从图标缓存目录读取图片并编码为 Data URL。
#[tauri::command]
pub fn load_icon_data_url(filename: String) -> Result<String, String> {
    validate_safe_filename(&filename)?;
    let path = get_icons_dir().join(&filename);
    if !path.is_file() {
        return Err(format!("缓存图标不存在: {filename}"));
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .ok_or_else(|| "图标缺少文件扩展名".to_string())?;
    let mime = mime_for_ext(ext).ok_or_else(|| format!("不支持的图标格式: {ext}"))?;
    let bytes = fs::read(&path).map_err(|e| format!("读取缓存图标失败: {e}"))?;
    Ok(encode_data_url(mime, &bytes))
}

/// 列出本地缓存图标目录中最近修改的最多 100 个图标。
#[tauri::command]
pub fn list_cached_icons() -> Result<Vec<CachedIconItem>, String> {
    let dir = get_icons_dir();
    let entries = fs::read_dir(&dir).map_err(|e| format!("读取图标缓存目录失败: {e}"))?;

    let mut records: Vec<(SystemTime, PathBuf, String, &'static str)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(filename) = path.file_name().and_then(|n| n.to_str()).map(str::to_string) else {
            continue;
        };
        if validate_safe_filename(&filename).is_err() {
            continue;
        }
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        let Some(mime) = mime_for_ext(ext) else {
            continue;
        };
        let modified = entry
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        records.push((modified, path, filename, mime));
    }

    records.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.2.cmp(&b.2)));
    records.truncate(MAX_CACHED_ICONS);

    let mut items = Vec::with_capacity(records.len());
    for (_, path, filename, mime) in records {
        if let Ok(bytes) = fs::read(&path) {
            let data_url = encode_data_url(mime, &bytes);
            items.push(CachedIconItem {
                icon_value: format_icon_value(&filename),
                filename,
                data_url,
            });
        }
    }
    Ok(items)
}

fn collect_lnk_files(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > MAX_START_MENU_DEPTH || !dir.is_dir() {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if depth < MAX_START_MENU_DEPTH {
                collect_lnk_files(&path, depth + 1, out);
            }
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("lnk"))
            .unwrap_or(false)
        {
            out.push(path);
        }
    }
}

fn is_ignored_start_menu_name(name_lower: &str) -> bool {
    const IGNORED: &[&str] = &[
        "uninstall",
        "卸载",
        "readme",
        "自述",
        "help",
        "帮助",
        "manual",
    ];
    IGNORED.iter().any(|kw| name_lower.contains(kw))
}

/// 递归扫描系统与当前用户开始菜单中的 `.lnk` 应用快捷方式。
#[tauri::command]
pub async fn scan_start_menu_apps() -> Result<Vec<StartMenuApp>, String> {
    tokio::task::spawn_blocking(|| {
        let mut roots = Vec::new();
        if let Some(pd) = std::env::var_os("ProgramData") {
            roots.push(PathBuf::from(pd).join(r"Microsoft\Windows\Start Menu\Programs"));
        }
        if let Some(appdata) = std::env::var_os("APPDATA") {
            roots.push(PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs"));
        }

        let mut lnk_paths = Vec::new();
        for root in roots {
            collect_lnk_files(&root, 0, &mut lnk_paths);
        }

        let mut seen = HashSet::new();
        let mut apps = Vec::new();

        for path in lnk_paths {
            let Some(stem) = path
                .file_stem()
                .and_then(|s| s.to_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            else {
                continue;
            };
            let lower = stem.to_lowercase();
            if is_ignored_start_menu_name(&lower) || !seen.insert(lower) {
                continue;
            }
            apps.push(StartMenuApp {
                name: stem.to_string(),
                lnk_path: path.to_string_lossy().into_owned(),
                target_path: None,
            });
        }

        apps.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| a.name.cmp(&b.name))
        });

        Ok(apps)
    })
    .await
    .map_err(|e| format!("扫描开始菜单任务异常: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_safe_filename() {
        assert!(validate_safe_filename("custom_0123456789abcdef.png").is_ok());
        assert!(validate_safe_filename("app-icon.v2_test.svg").is_ok());

        assert!(validate_safe_filename("").is_err());
        assert!(validate_safe_filename(".").is_err());
        assert!(validate_safe_filename("..").is_err());
        assert!(validate_safe_filename("../secret.png").is_err());
        assert!(validate_safe_filename("dir/icon.png").is_err());
        assert!(validate_safe_filename(r"dir\icon.png").is_err());
        assert!(validate_safe_filename("icon:1.png").is_err());
        assert!(validate_safe_filename("icon name.png").is_err());
        assert!(validate_safe_filename("图标.png").is_err());
    }

    #[test]
    fn test_fnv1a64() {
        // 标准 FNV-1a 64-bit 已知测试向量
        assert_eq!(fnv1a64(b""), 0xcbf29ce484222325);
        assert_eq!(fnv1a64(b"a"), 0xaf63dc4c8601ec8c);
        assert_eq!(fnv1a64(b"foobar"), 0x85944171f73967e8);
        assert_eq!(fnv1a64(b"joy-radial"), fnv1a64(b"joy-radial"));
        assert_ne!(fnv1a64(b"joy-radial-1"), fnv1a64(b"joy-radial-2"));
    }

    #[test]
    fn test_encode_data_url() {
        assert_eq!(
            encode_data_url("image/png", b"hello"),
            "data:image/png;base64,aGVsbG8="
        );
        assert_eq!(
            encode_data_url("image/svg+xml", b"<svg/>"),
            "data:image/svg+xml;base64,PHN2Zy8+"
        );
    }
}
