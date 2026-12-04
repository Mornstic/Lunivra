//! Login startup is a Windows setting, not a cached application preference.
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::Registry::*;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const NAMES: [&str; 3] = ["Lunivra", "OpenRGBDisplaySync", "OpenRGBStudio"];
static GATE: Mutex<()> = Mutex::new(());

#[derive(Debug, Serialize)]
pub struct StartupState {
    pub enabled: bool,
    pub registered: bool,
    pub blocked_by_windows: bool,
    pub needs_update: bool,
}

struct Key(HKEY);
impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}
fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(Some(0)).collect()
}

fn read_value(path: &str, name: &str) -> Result<Option<(REG_VALUE_TYPE, Vec<u8>)>, String> {
    let path = wide(path);
    let name = wide(name);
    let mut size = 0;
    let mut kind = REG_VALUE_TYPE::default();
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(path.as_ptr()),
            PCWSTR(name.as_ptr()),
            RRF_RT_ANY,
            Some(&mut kind),
            None,
            Some(&mut size),
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        return Err(format!("无法读取 Windows 自启设置（{}）", status.0));
    }
    if size > 8192 {
        return Err("Windows 自启设置长度异常".into());
    }
    let mut bytes = vec![0; size as usize];
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(path.as_ptr()),
            PCWSTR(name.as_ptr()),
            RRF_RT_ANY,
            Some(&mut kind),
            Some(bytes.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if status != ERROR_SUCCESS {
        return Err(format!("Windows 自启设置读取失败，请重试（{}）", status.0));
    }
    bytes.truncate(size as usize);
    Ok(Some((kind, bytes)))
}

fn string_value(path: &str, name: &str) -> Result<Option<String>, String> {
    let Some((kind, bytes)) = read_value(path, name)? else {
        return Ok(None);
    };
    if kind != REG_SZ || bytes.len() % 2 != 0 {
        return Err("Windows 自启项格式异常，请在系统设置中检查".into());
    }
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|v| u16::from_le_bytes([v[0], v[1]]))
        .collect();
    let value = String::from_utf16(&units).map_err(|_| "Windows 自启路径无法读取".to_string())?;
    Ok(Some(value.trim_end_matches('\0').into()))
}

fn open_write(path: &str) -> Result<Key, String> {
    let path = wide(path);
    let mut key = HKEY::default();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(path.as_ptr()),
            None,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &mut key,
            None,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(format!("无法保存 Windows 自启设置（{}）", status.0));
    }
    Ok(Key(key))
}
fn write_string(path: &str, name: &str, value: &str) -> Result<(), String> {
    let key = open_write(path)?;
    let name = wide(name);
    let bytes: Vec<u8> = wide(value).into_iter().flat_map(u16::to_le_bytes).collect();
    let result =
        unsafe { RegSetValueExW(key.0, PCWSTR(name.as_ptr()), None, REG_SZ, Some(&bytes)) };
    if result != ERROR_SUCCESS {
        return Err(format!("无法保存 Windows 自启设置（{}）", result.0));
    }
    Ok(())
}
fn delete_value(path: &str, name: &str) -> Result<(), String> {
    let key = open_write(path)?;
    let name = wide(name);
    let result = unsafe { RegDeleteValueW(key.0, PCWSTR(name.as_ptr())) };
    if result != ERROR_SUCCESS && result != ERROR_FILE_NOT_FOUND {
        return Err(format!("无法关闭 Windows 自启（{}）", result.0));
    }
    Ok(())
}

fn executable_in(command: &str) -> Option<&str> {
    let text = command.trim();
    if let Some(rest) = text.strip_prefix('"') {
        Some(rest.split_once('"')?.0)
    } else {
        text.split_whitespace().next()
    }
}
fn owned(command: &str) -> bool {
    executable_in(command)
        .and_then(|p| Path::new(p).file_name())
        .is_some_and(|name| {
            ["lunivra.exe", "openrgbstudio.exe", "openrgb-studio.exe"]
                .contains(&name.to_string_lossy().to_ascii_lowercase().as_str())
        })
}
fn command_for(executable: &Path) -> Result<String, String> {
    let text = executable.to_str().ok_or("启动路径包含无法识别的字符")?;
    if !executable.is_absolute() || text.contains(['"', '\0']) {
        return Err("启动路径无效".into());
    }
    let command = format!("\"{text}\" --startup");
    if command.encode_utf16().count() > 260 {
        return Err("程序路径过长，请将 Lunivra 放到较短的固定路径后重试".into());
    }
    Ok(command)
}
fn approval_disabled(path: &str, name: &str) -> Result<bool, String> {
    let Some((kind, bytes)) = read_value(path, name)? else {
        return Ok(false);
    };
    // Read the Explorer compatibility state conservatively. Never write or erase
    // this undocumented system-owned decision to bypass Task Manager disabling.
    if kind != REG_BINARY || bytes.len() < 12 {
        return Err("无法确认系统自启状态，请在 Windows 启动应用中检查".into());
    }
    match bytes[0] {
        2 | 6 => Ok(false),
        3 | 7 => Ok(true),
        _ => Err("Windows 自启状态暂不能识别，请在系统启动应用中检查".into()),
    }
}
fn inspect_at(executable: &Path, run: &str, approval: &str) -> Result<StartupState, String> {
    let desired = command_for(executable)?;
    let mut registered = false;
    let mut blocked = false;
    let mut current = false;
    let mut count = 0;
    for name in NAMES {
        if let Some(value) = string_value(run, name)? {
            if !owned(&value) {
                return Err(format!("{name} 自启项被其他程序占用，未作更改"));
            }
            registered = true;
            count += 1;
            blocked |= approval_disabled(approval, name)?;
            current |= value.eq_ignore_ascii_case(&desired);
        }
    }
    Ok(StartupState {
        enabled: registered && !blocked && current,
        registered,
        blocked_by_windows: blocked,
        needs_update: registered && (!current || count > 1),
    })
}
fn set_at(
    executable: &Path,
    run: &str,
    approval: &str,
    enabled: bool,
) -> Result<StartupState, String> {
    if !enabled {
        retire_at(run)?;
        return inspect_at(executable, run, approval);
    }
    let before = inspect_at(executable, run, approval)?; // Validate ownership before any writes.
    // Renaming a disabled legacy value would evade Windows' decision.
    // Leave its identity and path intact until the user re-enables it there.
    if before.blocked_by_windows {
        return Ok(before);
    }
    write_string(run, "Lunivra", &command_for(executable)?)?;
    for name in NAMES.iter().skip(1) {
        delete_value(run, name)?;
    }
    inspect_at(executable, run, approval)
}

fn retire_at(run: &str) -> Result<(), String> {
    // Validate the entire owned set before deleting anything. Windows' approval
    // data belongs to Windows and is irrelevant when retiring our Run values.
    let mut names = Vec::new();
    for name in NAMES {
        if let Some(value) = string_value(run, name)? {
            if !owned(&value) {
                return Err(format!("{name} 自启项被其他程序占用，未作更改"));
            }
            names.push(name);
        }
    }
    for name in names {
        delete_value(run, name)?;
    }
    Ok(())
}

pub fn retire_login_startup() -> Result<(), String> {
    let _guard = GATE.lock().map_err(|_| "自启设置暂不可用")?;
    retire_at(RUN)
}

#[tauri::command(async)]
pub fn get_startup_state() -> Result<StartupState, String> {
    let _guard = GATE.lock().map_err(|_| "自启设置暂不可用")?;
    inspect_at(&current_exe()?, RUN, APPROVED)
}
#[tauri::command(async)]
pub fn set_startup_enabled(enabled: bool) -> Result<StartupState, String> {
    let _guard = GATE.lock().map_err(|_| "自启设置暂不可用")?;
    set_at(&current_exe()?, RUN, APPROVED, enabled)
}
fn current_exe() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| format!("无法取得程序位置：{e}"))
}

#[tauri::command]
pub fn open_startup_settings() -> Result<(), String> {
    use windows::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            w!("ms-settings:startupapps"),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        Err("无法打开 Windows 启动应用设置".into())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    struct Sandbox {
        root: String,
        run: String,
        approval: String,
    }
    impl Sandbox {
        fn new() -> Self {
            let root = format!(
                r"Software\LunivraStartupTests\{}-{}",
                std::process::id(),
                SEQ.fetch_add(1, Ordering::Relaxed)
            );
            Self {
                run: format!(r"{root}\Run"),
                approval: format!(r"{root}\Approval"),
                root,
            }
        }
    }
    impl Drop for Sandbox {
        fn drop(&mut self) {
            assert!(self.root.starts_with(r"Software\LunivraStartupTests\"));
            let key = wide(&self.root);
            unsafe {
                let _ = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(key.as_ptr()));
            }
        }
    }
    fn exe() -> PathBuf {
        PathBuf::from(r"C:\Apps\Lunivra\Lunivra.exe")
    }
    #[test]
    fn startup_round_trip_reads_registry_and_handles_a_moved_executable() {
        let s = Sandbox::new();
        assert!(!inspect_at(&exe(), &s.run, &s.approval).unwrap().registered);
        assert!(set_at(&exe(), &s.run, &s.approval, true).unwrap().enabled);
        assert_eq!(
            string_value(&s.run, "Lunivra").unwrap().unwrap(),
            r#""C:\Apps\Lunivra\Lunivra.exe" --startup"#
        );
        let moved = Path::new(r"D:\工具\Lunivra.exe");
        assert!(inspect_at(moved, &s.run, &s.approval).unwrap().needs_update);
        assert!(set_at(moved, &s.run, &s.approval, true).unwrap().enabled);
        assert!(
            !set_at(moved, &s.run, &s.approval, false)
                .unwrap()
                .registered
        );
    }
    #[test]
    fn startup_migrates_only_owned_legacy_entries_and_preserves_unrelated_values() {
        let s = Sandbox::new();
        write_string(
            &s.run,
            "OpenRGBDisplaySync",
            r#""C:\Old\OpenRGBStudio.exe" --startup"#,
        )
        .unwrap();
        write_string(&s.run, "OtherApp", "unchanged").unwrap();
        assert!(set_at(&exe(), &s.run, &s.approval, true).unwrap().enabled);
        assert!(string_value(&s.run, "OpenRGBDisplaySync")
            .unwrap()
            .is_none());
        assert_eq!(
            string_value(&s.run, "OtherApp").unwrap().as_deref(),
            Some("unchanged")
        );
        write_string(&s.run, "Lunivra", r#""C:\Other\unrelated.exe""#).unwrap();
        assert!(set_at(&exe(), &s.run, &s.approval, false).is_err());
        assert!(string_value(&s.run, "Lunivra").unwrap().is_some());
    }
    #[test]
    fn windows_disabling_is_reported_and_never_overridden() {
        let s = Sandbox::new();
        set_at(&exe(), &s.run, &s.approval, true).unwrap();
        let key = open_write(&s.approval).unwrap();
        let bytes = [3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        unsafe {
            assert_eq!(
                RegSetValueExW(key.0, w!("Lunivra"), None, REG_BINARY, Some(&bytes)),
                ERROR_SUCCESS
            );
        }
        let state = set_at(&exe(), &s.run, &s.approval, true).unwrap();
        assert!(state.registered && state.blocked_by_windows && !state.enabled);
        assert_eq!(
            read_value(&s.approval, "Lunivra").unwrap().unwrap().1,
            bytes
        );
        assert!(
            !set_at(&exe(), &s.run, &s.approval, false)
                .unwrap()
                .registered
        );
    }
    #[test]
    fn startup_command_bounds_and_ownership() {
        assert!(command_for(Path::new("relative.exe")).is_err());
        assert!(command_for(Path::new(&format!("C:\\{}\\Lunivra.exe", "a".repeat(260)))).is_err());
        assert!(owned(r#""C:\Path with spaces\Lunivra.exe" --startup"#));
        assert!(!owned(r#""C:\Apps\malware-Lunivra.exe" --startup"#));
    }
    #[test]
    fn disabled_legacy_entry_is_not_renamed_to_bypass_windows() {
        let s = Sandbox::new();
        let legacy = r#""C:\Old\OpenRGBStudio.exe" --startup"#;
        write_string(&s.run, "OpenRGBDisplaySync", legacy).unwrap();
        let key = open_write(&s.approval).unwrap();
        let bytes = [3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        unsafe {
            assert_eq!(
                RegSetValueExW(
                    key.0,
                    w!("OpenRGBDisplaySync"),
                    None,
                    REG_BINARY,
                    Some(&bytes)
                ),
                ERROR_SUCCESS
            );
        }
        let state = set_at(&exe(), &s.run, &s.approval, true).unwrap();
        assert!(state.blocked_by_windows && !state.enabled);
        assert_eq!(
            string_value(&s.run, "OpenRGBDisplaySync")
                .unwrap()
                .as_deref(),
            Some(legacy)
        );
        assert!(string_value(&s.run, "Lunivra").unwrap().is_none());
    }

    #[test]
    fn service_handoff_retires_owned_entries_without_touching_windows_approval() {
        let s = Sandbox::new();
        for name in NAMES {
            write_string(&s.run, name, r#""C:\Old\OpenRGBStudio.exe" --startup"#).unwrap();
        }
        write_string(&s.run, "OtherApp", "unchanged").unwrap();
        // Even an unfamiliar approval format must not block removal or be reset.
        let approval = open_write(&s.approval).unwrap();
        let bytes = [99, 0, 0, 0];
        unsafe {
            assert_eq!(RegSetValueExW(approval.0, w!("Lunivra"), None, REG_BINARY, Some(&bytes)), ERROR_SUCCESS);
        }
        set_at(&exe(), &s.run, &s.approval, false).unwrap();
        retire_at(&s.run).unwrap(); // Idempotent on subsequent launches.
        for name in NAMES {
            assert!(string_value(&s.run, name).unwrap().is_none());
        }
        assert_eq!(string_value(&s.run, "OtherApp").unwrap().as_deref(), Some("unchanged"));
        assert_eq!(read_value(&s.approval, "Lunivra").unwrap().unwrap().1, bytes);
    }

    #[test]
    fn service_handoff_does_not_partially_remove_a_conflicting_set() {
        let s = Sandbox::new();
        write_string(&s.run, "Lunivra", r#""C:\Apps\Lunivra.exe" --startup"#).unwrap();
        write_string(&s.run, "OpenRGBStudio", r#""C:\Other\unrelated.exe""#).unwrap();
        assert!(retire_at(&s.run).is_err());
        assert!(string_value(&s.run, "Lunivra").unwrap().is_some());
        assert!(string_value(&s.run, "OpenRGBStudio").unwrap().is_some());
    }
}
