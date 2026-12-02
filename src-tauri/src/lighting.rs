//! Persist user choices separately from temporary display-off recovery.
use crate::openrgb::ControllerInfo;
use crate::sync::{self, SavedControllerState};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RememberedLighting {
    pub version: u32,
    pub manual_off: bool,
    pub controllers: Vec<SavedControllerState>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartupMode {
    Last,
    Fixed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartupLighting {
    pub version: u32,
    pub mode: StartupMode,
    pub fixed_name: Option<String>,
    pub fixed: Option<Vec<SavedControllerState>>,
}

#[derive(Serialize, Deserialize)]
pub struct LightingSettings {
    pub mode: StartupMode,
    pub fixed_name: Option<String>,
    pub has_fixed: bool,
}

#[derive(Default)]
struct Cache {
    value: Option<RememberedLighting>,
    dirty: bool,
    error: Option<String>,
}
static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
static ON_SAVE_ERROR: OnceLock<Box<dyn Fn(String) + Send + Sync>> = OnceLock::new();
static SETTINGS_GATE: Mutex<()> = Mutex::new(());
pub fn on_save_error(callback: impl Fn(String) + Send + Sync + 'static) {
    let _ = ON_SAVE_ERROR.set(Box::new(callback));
}
pub fn save_error() -> Option<String> {
    cache().lock().ok().and_then(|v| v.error.clone())
}
fn cache() -> &'static Mutex<Cache> {
    CACHE.get_or_init(|| Mutex::new(Cache::default()))
}
pub fn reset_cache() {
    if let Ok(mut state)=cache().lock(){*state=Cache::default();}
}
fn memory_path() -> PathBuf {
    sync::data_dir().join("remembered_lighting.json")
}
fn startup_path() -> PathBuf {
    sync::data_dir().join("startup_lighting.json")
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<Option<T>, String> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|_| "灯光设置无法读取，已保留原文件".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("无法读取灯光设置：{e}")),
    }
}
fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    sync::atomic_write(path, &serde_json::to_vec(value).map_err(|e| e.to_string())?)
        .map_err(|e| format!("无法记住灯光设置：{e}"))
}
fn load_memory_at(path: &Path) -> Result<Option<RememberedLighting>, String> {
    let value = read_json::<RememberedLighting>(path)?;
    if value
        .as_ref()
        .is_some_and(|m| m.version != 1 || (!m.manual_off && m.controllers.is_empty()))
    {
        return Err("灯光记忆版本无法识别，已保留原文件".into());
    }
    Ok(value)
}
pub fn remembered() -> Result<Option<RememberedLighting>, String> {
    let state = cache().lock().map_err(|_| "灯光记忆暂不可用")?;
    if let Some(value) = &state.value {
        return Ok(Some(value.clone()));
    }
    load_memory_at(&memory_path())
}

/// Called while the SDK gate still protects the acknowledged device state.
pub fn remember(controllers: &[ControllerInfo]) -> Result<(), String> {
    if controllers.is_empty() {
        return Err("没有可记住的灯光设备".into());
    }
    let current: Vec<_> = controllers.iter().map(sync::capture_state).collect();
    let manual_off = current.iter().all(|c| c.was_off);
    let prior = remembered()?;
    let controllers = if manual_off {
        prior
            .map(|m| m.controllers)
            .filter(|v| v.iter().any(|c| !c.was_off))
            .or_else(sync::load_snapshot_from_disk)
            .unwrap_or(current)
    } else {
        current
    };
    let mut state = cache().lock().map_err(|_| "灯光记忆暂不可用")?;
    state.value = Some(RememberedLighting {
        version: 1,
        manual_off,
        controllers,
    });
    state.dirty = true;
    Ok(())
}

/// Explicit Off persists before touching hardware; automatic Off never calls it.
pub fn remember_off(controllers: &[ControllerInfo]) -> Result<(), String> {
    let prior = remembered()?;
    let saved = if controllers.iter().any(|c| !c.is_off()) {
        controllers.iter().map(sync::capture_state).collect()
    } else {
        prior
            .map(|m| m.controllers)
            .filter(|v| !v.is_empty())
            .or_else(sync::load_snapshot_from_disk)
            .unwrap_or_default()
    };
    let mut state = cache().lock().map_err(|_| "灯光记忆暂不可用")?;
    let value = RememberedLighting {
        version: 1,
        manual_off: true,
        controllers: saved,
    };
    write_json(&memory_path(), &value)?;
    state.value = Some(value);
    state.dirty = false;
    state.error = None;
    Ok(())
}
pub fn flush() -> Result<(), String> {
    let mut state = cache().lock().map_err(|_| "灯光记忆暂不可用")?;
    if state.dirty {
        if let Some(value) = &state.value {
            if let Err(error) = write_json(&memory_path(), value) {
                state.error = Some(error.clone());
                drop(state);
                if let Some(notify) = ON_SAVE_ERROR.get() {
                    notify(error.clone());
                }
                return Err(error);
            }
        }
        state.dirty = false;
        state.error = None;
    }
    Ok(())
}
pub fn manual_off() -> Result<bool, String> {
    Ok(remembered()?.is_some_and(|m| m.manual_off))
}

fn load_startup_at(path: &Path, legacy: &Path) -> Result<StartupLighting, String> {
    if let Some(value) = read_json::<StartupLighting>(path)? {
        if value.version != 1
            || (value.mode == StartupMode::Fixed && value.fixed.as_ref().is_none_or(Vec::is_empty))
        {
            return Err("启动灯光设置无效，已保留原文件".into());
        }
        return Ok(value);
    }
    // Preserve a deliberate old default, without changing any legacy files.
    let fixed = read_json::<Vec<SavedControllerState>>(legacy)?.filter(|v| !v.is_empty());
    Ok(StartupLighting {
        version: 1,
        mode: if fixed.is_some() {
            StartupMode::Fixed
        } else {
            StartupMode::Last
        },
        fixed_name: fixed.as_ref().map(|_| "已保存的灯光".into()),
        fixed,
    })
}
pub fn startup() -> Result<StartupLighting, String> {
    load_startup_at(&startup_path(), &sync::default_snapshot_path())
}
fn settings(value: StartupLighting) -> LightingSettings {
    LightingSettings {
        mode: value.mode,
        fixed_name: value.fixed_name,
        has_fixed: value.fixed.is_some(),
    }
}
#[tauri::command(async)]
pub fn get_lighting_settings() -> Result<LightingSettings, String> {
    if let Some(value) = crate::service::call("get_lighting_settings", serde_json::Value::Null) {return value;}
    Ok(settings(startup()?))
}
#[tauri::command(async)]
pub fn set_startup_lighting(mode: String) -> Result<LightingSettings, String> {
    if let Some(value) = crate::service::call("set_startup_lighting", serde_json::json!({"mode":mode})) {return value;}
    let _guard = SETTINGS_GATE.lock().map_err(|_| "启动灯光设置暂不可用")?;
    let mut value = startup()?;
    value.mode = match mode.as_str() {
        "last" => StartupMode::Last,
        "fixed" if value.fixed.as_ref().is_some_and(|v| !v.is_empty()) => StartupMode::Fixed,
        _ => return Err("请先选择要固定使用的灯光".into()),
    };
    write_json(&startup_path(), &value)?;
    sync::cancel_startup_restore();
    Ok(settings(value))
}
#[tauri::command(async)]
pub fn capture_startup_lighting(name: String) -> Result<LightingSettings, String> {
    if let Some(value) = crate::service::call("capture_startup_lighting", serde_json::json!({"name":name})) {return value;}
    let _guard = SETTINGS_GATE.lock().map_err(|_| "启动灯光设置暂不可用")?;
    if name.trim().is_empty() || name.chars().count() > 40 {
        return Err("灯光名称无效".into());
    }
    startup()?; // Never silently replace an unreadable setting.
    sync::with_sdk_gate(|client| {
        let live = client.get_controllers()?;
        if live.is_empty() {
            return Err("请连接灯控服务后再保存当前灯光".into());
        }
        let fixed = if sync::read_turned_off_state() && !manual_off()? {
            sync::load_snapshot_from_disk().ok_or("没有可保存的关灯前灯光")?
        } else {
            live.iter().map(sync::capture_state).collect()
        };
        let value = StartupLighting {
            version: 1,
            mode: StartupMode::Fixed,
            fixed_name: Some(name.trim().into()),
            fixed: Some(fixed),
        };
        write_json(&startup_path(), &value)?;
        sync::cancel_startup_restore();
        Ok(settings(value))
    })
}

/// Legacy on-snapshots cannot tell manual Off from automatic Off. Do not guess.
pub fn last_choice() -> Result<Option<RememberedLighting>, String> {
    Ok(remembered()?.or_else(|| {
        sync::load_snapshot_from_disk()
            .filter(|v| !v.is_empty())
            .map(|controllers| RememberedLighting {
                version: 1,
                manual_off: false,
                controllers,
            })
    }))
}

pub enum StartupPlan {
    Keep,
    Off(Vec<SavedControllerState>),
    Scene(Vec<SavedControllerState>),
}
pub fn startup_plan(policy: StartupLighting, last: Option<RememberedLighting>) -> StartupPlan {
    match policy.mode {
        StartupMode::Fixed => policy
            .fixed
            .filter(|v| !v.is_empty())
            .map(StartupPlan::Scene)
            .unwrap_or(StartupPlan::Keep),
        StartupMode::Last => match last {
            Some(m) if m.manual_off => StartupPlan::Off(m.controllers),
            Some(m) if !m.controllers.is_empty() => StartupPlan::Scene(m.controllers),
            _ => StartupPlan::Keep,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn dir(label: &str) -> PathBuf {
        let p =
            std::env::temp_dir().join(format!("lunivra-lifecycle-{}-{label}", std::process::id()));
        fs::create_dir_all(&p).unwrap();
        p
    }
    fn saved() -> SavedControllerState {
        SavedControllerState {
            id: 1,
            name: "fixture".into(),
            serial: String::new(),
            location: String::new(),
            active_mode: 0,
            mode_name: "Static".into(),
            flags: 0,
            speed: 0,
            brightness: 80,
            direction: 0,
            color_mode: 1,
            mode_colors: vec![0x123456],
            led_colors: vec![],
            was_off: false,
            ram_dim_pct: None,
            color_intent: None,
        }
    }
    #[test]
    fn startup_restores_user_off_but_fixed_policy_is_an_explicit_override() {
        let mut policy = StartupLighting {
            version: 1,
            mode: StartupMode::Last,
            fixed_name: Some("fixed".into()),
            fixed: Some(vec![saved()]),
        };
        let off = RememberedLighting {
            version: 1,
            manual_off: true,
            controllers: vec![saved()],
        };
        match startup_plan(policy.clone(), Some(off.clone())) {
            StartupPlan::Off(targets) => assert_eq!(targets.len(), 1, "Off must retain expected devices while SDK enumeration is partial"),
            _ => panic!("manual Off was lost"),
        }
        policy.mode = StartupMode::Fixed;
        assert!(matches!(
            startup_plan(policy, Some(off)),
            StartupPlan::Scene(_)
        ));
    }
    #[test]
    fn empty_first_run_keeps_hardware_and_last_ignores_an_inactive_fixed_scene() {
        let policy = StartupLighting {
            version: 1,
            mode: StartupMode::Last,
            fixed_name: Some("old fixed".into()),
            fixed: Some(vec![saved()]),
        };
        assert!(matches!(
            startup_plan(policy.clone(), None),
            StartupPlan::Keep
        ));
        let mut recent = saved();
        recent.mode_colors = vec![0xabcdef];
        match startup_plan(
            policy,
            Some(RememberedLighting {
                version: 1,
                manual_off: false,
                controllers: vec![recent],
            }),
        ) {
            StartupPlan::Scene(items) => assert_eq!(items[0].mode_colors, vec![0xabcdef]),
            _ => panic!("last lighting was not selected"),
        }
    }
    #[test]
    fn startup_policy_migrates_fixed_default_and_keeps_last_explicit() {
        let root = dir("policy");
        let path = root.join("settings.json");
        let old = root.join("legacy.json");
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(&old);
        assert_eq!(
            load_startup_at(&path, &old).unwrap().mode,
            StartupMode::Last
        );
        write_json(&old, &vec![saved()]).unwrap();
        assert_eq!(
            load_startup_at(&path, &old).unwrap().mode,
            StartupMode::Fixed
        );
        assert_eq!(
            fs::read(&old).unwrap(),
            serde_json::to_vec(&vec![saved()]).unwrap()
        );
        let saved = RememberedLighting {
            version: 1,
            manual_off: true,
            controllers: vec![],
        };
        write_json(&root.join("memory.json"), &saved).unwrap();
        assert!(
            load_memory_at(&root.join("memory.json"))
                .unwrap()
                .unwrap()
                .manual_off
        );
        write_json(
            &path,
            &StartupLighting {
                version: 1,
                mode: StartupMode::Last,
                fixed_name: None,
                fixed: None,
            },
        )
        .unwrap();
        fs::write(&old, b"corrupt legacy must not override explicit last").unwrap();
        assert_eq!(
            load_startup_at(&path, &old).unwrap().mode,
            StartupMode::Last
        );
    }
    #[test]
    fn unreadable_or_unknown_memory_is_not_silently_replaced() {
        let root = dir("damage");
        let path = root.join("memory.json");
        fs::write(&path, b"original broken data").unwrap();
        assert!(load_memory_at(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"original broken data");
        write_json(
            &path,
            &RememberedLighting {
                version: 99,
                manual_off: true,
                controllers: vec![],
            },
        )
        .unwrap();
        assert!(load_memory_at(&path).is_err());
        assert!(load_startup_at(&path, &root.join("missing.json")).is_err());
    }
}
