use crate::openrgb::{
    COLOR_MODE_MODE_SPECIFIC, COLOR_MODE_PER_LED, ControllerInfo, MODE_FLAG_HAS_BRIGHTNESS,
    MODE_FLAG_HAS_DIRECTION_LR, MODE_FLAG_HAS_SPEED, OpenRgbClient,
};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SavedControllerState {
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub serial: String,
    #[serde(default)]
    pub location: String,
    pub active_mode: i32,
    pub mode_name: String,
    pub flags: u32,
    pub speed: u32,
    pub brightness: u32,
    pub direction: u32,
    pub color_mode: u32,
    pub mode_colors: Vec<u32>,
    pub led_colors: Vec<u32>,
    pub was_off: bool,
    #[serde(default)]
    pub ram_dim_pct: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_intent: Option<crate::color::ColorIntent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomPreset {
    pub id: String,
    pub name: String,
    pub controllers: Vec<SavedControllerState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StudioPrefs {
    pub ram_sync: bool,
    pub case_sync: bool,
    pub sync_paused: bool,
    pub appearance: String,
    pub preview_motion: bool,
    pub ram_dim: HashMap<u32, u8>,
    pub zone_aliases: HashMap<String, String>,
    pub hidden_zones: Vec<String>,
    pub custom_presets: Vec<CustomPreset>,
}

impl Default for StudioPrefs {
    fn default() -> Self {
        Self {
            ram_sync: true,
            case_sync: false,
            sync_paused: false,
            appearance: "system".into(),
            preview_motion: true,
            ram_dim: HashMap::new(),
            zone_aliases: HashMap::new(),
            hidden_zones: Vec::new(),
            custom_presets: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncStatusSummary {
    pub paused: bool,
    pub turned_off_by_sync: bool,
    pub display_state: i32,
    pub display_idle_minutes: Option<u32>,
    pub last_saved_time: Option<String>,
    pub default_saved_time: Option<String>,
    pub has_undo: bool,
    #[serde(default)]
    pub undo_signature: Option<String>,
    pub memory_error: Option<String>,
    pub startup_pending: bool,
    pub startup_error: Option<String>,
    #[serde(default)]
    pub startup_can_retry: bool,
}

static GATE: OnceLock<Mutex<()>> = OnceLock::new();
static LOG_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
static PREFS_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
// Keep the label's identity and the device snapshot in the same in-memory slot.
#[derive(Clone)]
struct UndoSnapshot {
    controllers: Vec<SavedControllerState>,
    signature: Option<String>,
}

static UNDO_SNAPSHOT: OnceLock<Mutex<Option<UndoSnapshot>>> = OnceLock::new();
static SAVE_GEN: AtomicU64 = AtomicU64::new(0);
static WRITE_GEN: AtomicU64 = AtomicU64::new(0);
static SAVE_WORKER_RUNNING: AtomicBool = AtomicBool::new(false);
static STARTUP_RESTORE_PENDING: AtomicBool = AtomicBool::new(false);
static STARTUP_RESTORE_READY: AtomicBool = AtomicBool::new(false);
static STARTUP_ERROR: OnceLock<Mutex<Option<String>>> = OnceLock::new();
pub static PAUSED: AtomicBool = AtomicBool::new(false);
pub static LAST_DISPLAY_STATE: AtomicI32 = AtomicI32::new(-1);

pub fn mark_startup_restore() {
    set_startup_error(None);
    STARTUP_RESTORE_READY.store(false, Ordering::SeqCst);
    STARTUP_RESTORE_PENDING.store(true, Ordering::SeqCst);
}

pub fn cancel_startup_restore() {
    STARTUP_RESTORE_PENDING.store(false, Ordering::SeqCst);
    set_startup_error(None);
}

pub fn set_startup_error(error: Option<String>) {
    if let Ok(mut slot) = STARTUP_ERROR.get_or_init(|| Mutex::new(None)).lock() {
        *slot = error.filter(|_| startup_restore_pending());
    }
}

pub fn startup_restore_pending() -> bool {
    STARTUP_RESTORE_PENDING.load(Ordering::SeqCst)
}

pub fn startup_restore_ready() -> bool {
    STARTUP_RESTORE_READY.load(Ordering::SeqCst)
}

fn gate() -> &'static Mutex<()> {
    GATE.get_or_init(|| Mutex::new(()))
}

pub fn flush_when_idle() -> Result<(), String> {
    let _guard = gate().lock().map_err(|e| e.to_string())?;
    crate::lighting::flush()
}

fn undo_slot() -> &'static Mutex<Option<UndoSnapshot>> {
    UNDO_SNAPSHOT.get_or_init(|| Mutex::new(None))
}

pub fn data_dir() -> PathBuf {
    if crate::service::is_process() || crate::service::managed() { return crate::service::data_dir(); }
    // Tests never write to the real user profile. Hardware tests must opt in
    // to a separate profile explicitly with STUDIO_TEST_DATA_ROOT.
    #[cfg(test)]
    let base = std::env::var_os("STUDIO_TEST_DATA_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join(format!("openrgb-studio-tests-{}", std::process::id())));
    #[cfg(not(test))]
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("OpenRGBDisplaySync")
}

pub fn log_path() -> PathBuf {
    data_dir().join("sync.log")
}

pub fn state_path() -> PathBuf {
    data_dir().join("state.txt")
}

pub fn snapshot_path() -> PathBuf {
    data_dir().join("saved_on.json")
}

pub fn default_snapshot_path() -> PathBuf {
    data_dir().join("default_scene.json")
}

pub fn prefs_path() -> PathBuf {
    data_dir().join("studio_prefs.json")
}

pub fn log_info(msg: &str) {
    let lock = LOG_LOCK.get_or_init(|| Mutex::new(()));
    let _guard = lock.lock();
    let dir = data_dir();
    let _ = fs::create_dir_all(&dir);
    let lp = log_path();
    if let Ok(meta) = fs::metadata(&lp) {
        if meta.len() > 256 * 1024 {
            let old = dir.join("sync.log.old");
            let _ = fs::remove_file(&old);
            let _ = fs::rename(&lp, &old);
        }
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&lp) {
        let ts = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        let _ = writeln!(f, "{ts} {msg}");
    }
}

pub fn read_turned_off_state() -> bool {
    fs::read_to_string(state_path())
        .map(|s| s.trim() == "1")
        .unwrap_or(false)
}

pub fn write_turned_off_state(turned_off: bool) -> Result<(), String> {
    atomic_write(&state_path(), if turned_off { b"1" } else { b"0" })
        .map_err(|error| format!("无法保存自动恢复状态: {error}"))
}

pub fn load_prefs_checked() -> Result<StudioPrefs, String> {
    load_prefs_at(&prefs_path())
}

fn load_prefs_at(path: &Path) -> Result<StudioPrefs, String> {
    match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str::<StudioPrefs>(&text)
            .map_err(|error| format!("设置文件无法读取，原文件未更改: {error}")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(StudioPrefs::default()),
        Err(error) => Err(format!("设置文件无法读取，原文件未更改: {error}")),
    }
}

pub fn load_prefs() -> StudioPrefs {
    load_prefs_checked().unwrap_or_default()
}

pub fn save_prefs(prefs: &StudioPrefs) -> Result<(), String> {
    let json = serde_json::to_string_pretty(prefs).map_err(|e| e.to_string())?;
    atomic_write(&prefs_path(), json.as_bytes())
}

pub fn update_prefs<F>(change: F) -> Result<StudioPrefs, String>
where
    F: FnOnce(&mut StudioPrefs) -> Result<(), String>,
{
    let _guard = PREFS_LOCK.get_or_init(|| Mutex::new(())).lock().map_err(|e| e.to_string())?;
    let mut prefs = load_prefs_checked()?;
    change(&mut prefs)?;
    save_prefs(&prefs)?;
    Ok(prefs)
}

pub fn set_sync_paused(paused: bool) -> Result<(), String> {
    update_prefs(|prefs| { prefs.sync_paused = paused; Ok(()) })?;
    PAUSED.store(paused, Ordering::SeqCst);
    Ok(())
}

// Write beside the destination and replace only after the complete file has been
// flushed. Existing user settings remain intact if serialization or writing fails.
pub(crate) fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH};

    let parent = path.parent().ok_or_else(|| "保存路径无效".to_string())?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let name = path.file_name().ok_or_else(|| "保存文件名无效".to_string())?.to_string_lossy();
    let suffix = WRITE_GEN.fetch_add(1, Ordering::Relaxed);
    let temporary = parent.join(format!(".{name}.{}.{}.tmp", std::process::id(), suffix));
    let result = (|| -> Result<(), String> {
        let mut file = OpenOptions::new().write(true).create_new(true).open(&temporary).map_err(|e| e.to_string())?;
        file.write_all(bytes).map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        drop(file);
        let from: Vec<u16> = temporary.as_os_str().encode_wide().chain(Some(0)).collect();
        let to: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        unsafe { MoveFileExW(PCWSTR(from.as_ptr()), PCWSTR(to.as_ptr()), MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH) }
            .map_err(|e| e.to_string())?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

pub fn orgb_to_hex(col: u32) -> String {
    let r = (col & 0xFF) as u8;
    let g = ((col >> 8) & 0xFF) as u8;
    let b = ((col >> 16) & 0xFF) as u8;
    format!("#{r:02X}{g:02X}{b:02X}")
}

#[cfg(test)]
pub fn hex_to_orgb(hex: &str, dim_pct: u8) -> u32 {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() < 6 {
        return 0x00FF_8800; // #0088FF fallback
    }
    let r = u8::from_str_radix(&clean[0..2], 16).unwrap_or(0) as u32;
    let g = u8::from_str_radix(&clean[2..4], 16).unwrap_or(136) as u32;
    let b = u8::from_str_radix(&clean[4..6], 16).unwrap_or(255) as u32;
    let scale = (dim_pct.clamp(5, 100)) as u32;
    let sr = (r * scale + 50) / 100;
    let sg = (g * scale + 50) / 100;
    let sb = (b * scale + 50) / 100;
    sr | (sg << 8) | (sb << 16)
}

pub fn capture_state(c: &ControllerInfo) -> SavedControllerState {
    let intent = crate::color::current(c);
    let software_dim = c.modes.iter().find(|m| m.index == c.active_mode)
        .is_some_and(|m| m.color_mode == COLOR_MODE_PER_LED && (m.flags & MODE_FLAG_HAS_BRIGHTNESS) == 0);
    let mut st = SavedControllerState {
        id: c.id,
        name: c.name.clone(),
        serial: c.serial.clone(),
        location: c.location.clone(),
        active_mode: c.active_mode,
        mode_name: String::new(),
        flags: 0,
        speed: 0,
        brightness: 0,
        direction: 0,
        color_mode: 0,
        mode_colors: Vec::new(),
        led_colors: Vec::new(),
        color_intent: intent.clone(),
        was_off: c.is_off(),
        ram_dim_pct: if c.device_type == 1 || c.name.to_ascii_uppercase().contains("DRAM") {
            Some(intent.as_ref().filter(|_| software_dim).map(|v| v.software_brightness)
                .unwrap_or_else(|| load_prefs().ram_dim.get(&c.id).copied().unwrap_or(100)).clamp(5, 100))
        } else { None },
    };
    if let Some(m) = c.modes.iter().find(|mode| mode.index == c.active_mode) {
        st.mode_name = m.name.clone();
        st.flags = m.flags;
        st.speed = m.speed;
        st.brightness = m.brightness;
        st.direction = m.direction;
        st.color_mode = m.color_mode;
        st.mode_colors = m.colors.clone();
        if m.color_mode == COLOR_MODE_PER_LED && !c.colors.is_empty() {
            st.led_colors = c.colors.clone();
        }
    }
    st
}

pub fn save_snapshot_to_disk(controllers: &[ControllerInfo]) -> bool {
    let list: Vec<SavedControllerState> = controllers.iter().map(capture_state).collect();
    if let Err(e) = fs::create_dir_all(data_dir()) {
        log_info(&format!("SaveSnapshot mkdir error: {e}"));
        return false;
    }
    match serde_json::to_string(&list) {
        Ok(json) => match atomic_write(&snapshot_path(), json.as_bytes()) {
            Ok(()) => true,
            Err(e) => {
                log_info(&format!("SaveSnapshot write error: {e}"));
                false
            }
        },
        Err(e) => {
            log_info(&format!("SaveSnapshot serialize error: {e}"));
            false
        }
    }
}

pub fn load_snapshot_from_disk() -> Option<Vec<SavedControllerState>> {
    load_snapshot_at(&snapshot_path())
}

fn load_snapshot_at(path: &Path) -> Option<Vec<SavedControllerState>> {
    let txt = fs::read_to_string(path).ok()?;
    serde_json::from_str::<Vec<SavedControllerState>>(&txt).ok()
}

pub fn snapshot_mtime_string() -> Option<String> {
    snapshot_mtime_at(&snapshot_path())
}

fn snapshot_mtime_at(path: &Path) -> Option<String> {
    let meta = fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?;
    let dt: chrono::DateTime<Local> = modified.into();
    Some(dt.format("%H:%M:%S").to_string())
}

pub fn read_display_idle_minutes() -> Option<u32> {
    static CACHED: OnceLock<Option<u32>> = OnceLock::new();
    *CACHED.get_or_init(|| {
        let out = Command::new("powercfg")
            .args(["/query", "SCHEME_CURRENT", "SUB_VIDEO", "VIDEOIDLE"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        for line in stdout.lines() {
            if let Some(idx) = line.find("0x") {
                let hex = line[idx + 2..].split_whitespace().next()?;
                if let Ok(secs) = u32::from_str_radix(hex, 16) {
                    return Some(if secs == 0 { 0 } else { (secs + 59) / 60 });
                }
            }
        }
        None
    })
}

pub fn get_sync_summary() -> SyncStatusSummary {
    let (has_undo, undo_signature) = undo_slot().lock().map(|slot| {
        (slot.is_some(), slot.as_ref().and_then(|snapshot| snapshot.signature.clone()))
    }).unwrap_or_default();
    SyncStatusSummary {
        paused: PAUSED.load(Ordering::Relaxed),
        turned_off_by_sync: read_turned_off_state(),
        display_state: LAST_DISPLAY_STATE.load(Ordering::Relaxed),
        display_idle_minutes: read_display_idle_minutes(),
        last_saved_time: snapshot_mtime_string(),
        default_saved_time: snapshot_mtime_at(&default_snapshot_path()),
        has_undo,
        undo_signature,
        memory_error: crate::lighting::save_error(),
        startup_pending: startup_restore_pending(),
        startup_error: STARTUP_ERROR.get_or_init(|| Mutex::new(None)).lock().ok().and_then(|v| v.clone()),
        startup_can_retry: startup_restore_pending() && startup_restore_ready(),
    }
}

fn clamp_range(val: u32, a: u32, b: u32) -> u32 {
    let lo = a.min(b);
    let hi = a.max(b);
    val.clamp(lo, hi)
}

fn match_controllers<'a>(
    live: &'a [ControllerInfo],
    saved: &'a [SavedControllerState],
) -> Vec<(&'a ControllerInfo, &'a SavedControllerState)> {
    let mut pairs = Vec::new();
    let mut live_used = vec![false; live.len()];
    let mut saved_used = vec![false; saved.len()];

    // Stable identifiers take precedence over SDK indexes, which can change
    // when two otherwise identical devices are rediscovered in another order.
    for use_serial in [true, false] {
        for (si, s) in saved.iter().enumerate() {
            if saved_used[si] { continue; }
            let key = if use_serial { &s.serial } else { &s.location };
            if key.is_empty() { continue; }
            let saved_count = saved.iter().filter(|other| other.name == s.name && if use_serial { &other.serial == key } else { &other.location == key }).count();
            let candidates: Vec<usize> = live.iter().enumerate().filter(|(li, c)| {
                !live_used[*li] && c.name == s.name && if use_serial { &c.serial == key } else { &c.location == key }
            }).map(|(li, _)| li).collect();
            if saved_count == 1 && candidates.len() == 1 {
                let li = candidates[0];
                live_used[li] = true;
                saved_used[si] = true;
                pairs.push((&live[li], s));
            }
        }
    }

    let compatible = |s: &SavedControllerState, c: &ControllerInfo| {
        (s.serial.is_empty() || s.serial == c.serial) && (s.location.is_empty() || s.location == c.location)
    };
    for (si, s) in saved.iter().enumerate() {
        if saved_used[si] { continue; }
        for (li, c) in live.iter().enumerate() {
            if !live_used[li] && c.id == s.id && c.name == s.name && compatible(s, c) {
                live_used[li] = true;
                saved_used[si] = true;
                pairs.push((c, s));
                break;
            }
        }
    }
    for (si, s) in saved.iter().enumerate() {
        if saved_used[si] {
            continue;
        }
        let candidates: Vec<usize> = live.iter().enumerate().filter(|(li, c)| !live_used[*li] && c.name == s.name).map(|(li, _)| li).collect();
        let saved_count = saved.iter().enumerate().filter(|(index, item)| !saved_used[*index] && item.name == s.name).count();
        if candidates.len() == 1 && saved_count == 1 && compatible(s, &live[candidates[0]]) {
            let li = candidates[0];
            live_used[li] = true;
            saved_used[si] = true;
            pairs.push((&live[li], s));
        }
    }
    pairs
}

pub fn restore_controller_from_saved(
    client: &mut OpenRgbClient,
    live: &ControllerInfo,
    saved: &SavedControllerState,
) -> bool {
    if saved.was_off {
        return client.turn_controller_off(live).unwrap_or(false);
    }

    let target = if let Some(mode) = live.modes.iter().find(|mode|
        mode.index == saved.active_mode && mode.name.eq_ignore_ascii_case(&saved.mode_name))
    {
        mode
    } else if let Some(m) = live
        .modes
        .iter()
        .find(|m| m.name.trim().eq_ignore_ascii_case(saved.mode_name.trim()))
    {
        m
    } else {
        return false;
    };
    if target.color_mode != saved.color_mode {
        return false;
    }

    let mut clone = target.clone();
    if (target.flags & MODE_FLAG_HAS_SPEED) != 0 {
        clone.speed = clamp_range(saved.speed, target.speed_min, target.speed_max);
    }
    if (target.flags & MODE_FLAG_HAS_DIRECTION_LR) != 0 {
        clone.direction = saved.direction;
    }

    let bri = if (target.flags & MODE_FLAG_HAS_BRIGHTNESS) != 0 {
        clamp_range(saved.brightness, target.brightness_min, target.brightness_max)
    } else {
        target.brightness
    };

    let mcols: Vec<u32> = if target.color_mode == COLOR_MODE_MODE_SPECIFIC {
        if saved.mode_colors.len() < target.colors_min.max(1) as usize
            || saved.mode_colors.len() > target.colors_max as usize { return false; }
        saved.mode_colors.clone()
    } else { Vec::new() };
    if target.color_mode == COLOR_MODE_PER_LED
        && (saved.led_colors.is_empty() || saved.led_colors.len() != live.colors.len()) {
        return false;
    }

    // Some controllers require an intermediate Static mode before leaving a
    // controller-wide wave. Stop if that transition is rejected.
    const REQUIRES_ENTIRE_DEVICE: u32 = 1 << 10;
    let current_entire = live.modes.iter().find(|mode| mode.index == live.active_mode)
        .is_some_and(|mode| (mode.flags & REQUIRES_ENTIRE_DEVICE) != 0);
    if current_entire && (target.flags & REQUIRES_ENTIRE_DEVICE) == 0 {
        let Some(static_mode) = live.modes.iter().find(|mode| mode.name.eq_ignore_ascii_case("Static")) else { return false; };
        let colors = if static_mode.color_mode == COLOR_MODE_MODE_SPECIFIC { vec![0; static_mode.colors_min.max(1) as usize] } else { Vec::new() };
        if !client.send_update_mode(live.id, static_mode, 0, &colors).unwrap_or(false) { return false; }
        thread::sleep(Duration::from_millis(65));
    }

    let mut ok = client
        .send_update_mode(live.id, &clone, bri, &mcols)
        .unwrap_or(false);
    if ok
        && target.color_mode == COLOR_MODE_PER_LED
        && !saved.led_colors.is_empty()
        && !live.colors.is_empty()
    {
        thread::sleep(Duration::from_millis(50));
        ok &= client.send_update_leds(live.id, &saved.led_colors).unwrap_or(false);
    }
    log_info(&format!(
        "Restore: [{}] {} -> {} (ok={})",
        live.id, live.name, target.name, ok
    ));
    if ok {
        let raw = if target.color_mode == COLOR_MODE_PER_LED { saved.led_colors.as_slice() } else { saved.mode_colors.as_slice() };
        let intent = saved.color_intent.clone().filter(|v| v.valid(target, raw));
        crate::color::install(live, target, intent);
    }
    ok
}

#[derive(Debug, Clone)]
pub struct SceneRestoreOutcome {
    pub device_id: Option<u32>,
    pub device_name: String,
    pub applied: bool,
    pub detail: String,
}

// A saved scene applies only to the devices captured in it. Newly discovered
// devices must not be silently switched to an unrelated fallback effect.
pub fn apply_saved_scene(
    client: &mut OpenRgbClient,
    controllers: &[ControllerInfo],
    saved: &[SavedControllerState],
) -> Vec<SceneRestoreOutcome> {
    apply_scene(client, controllers, saved, false, || true)
}

fn already_restored(live: &ControllerInfo, saved: &SavedControllerState) -> bool {
    if saved.was_off || live.is_off() {
        return saved.was_off && live.is_off();
    }
    let Some(mode) = live.modes.iter().find(|mode| mode.index == live.active_mode) else { return false; };
    mode.name.eq_ignore_ascii_case(&saved.mode_name)
        && mode.color_mode == saved.color_mode
        && (mode.flags & MODE_FLAG_HAS_BRIGHTNESS == 0
            || mode.brightness == clamp_range(saved.brightness, mode.brightness_min, mode.brightness_max))
        && (mode.flags & MODE_FLAG_HAS_SPEED == 0
            || mode.speed == clamp_range(saved.speed, mode.speed_min, mode.speed_max))
        && (mode.flags & MODE_FLAG_HAS_DIRECTION_LR == 0 || mode.direction == saved.direction)
        && match mode.color_mode {
            COLOR_MODE_MODE_SPECIFIC => mode.colors == saved.mode_colors,
            COLOR_MODE_PER_LED => live.colors == saved.led_colors,
            _ => true,
        }
}

pub(crate) fn apply_startup_scene(
    client: &mut OpenRgbClient,
    controllers: &[ControllerInfo],
    saved: &[SavedControllerState],
    still_pending: impl Fn() -> bool,
) -> Vec<SceneRestoreOutcome> {
    apply_scene(client, controllers, saved, true, still_pending)
}

fn apply_scene(
    client: &mut OpenRgbClient,
    controllers: &[ControllerInfo],
    saved: &[SavedControllerState],
    startup: bool,
    still_pending: impl Fn() -> bool,
) -> Vec<SceneRestoreOutcome> {
    let pairs = match_controllers(controllers, saved);
    let mut matched_live = HashSet::new();
    let mut matched_saved = HashSet::new();
    let mut outcomes = Vec::new();
    let mut dim_updates = Vec::new();
    for (live, snapshot) in pairs {
        if !still_pending() { return outcomes; }
        matched_live.insert(live.id);
        matched_saved.insert(snapshot as *const SavedControllerState as usize);
        let applied = if startup && already_restored(live, snapshot) {
            if !snapshot.was_off {
                if let Some(mode) = live.modes.iter().find(|mode| mode.index == live.active_mode) {
                    let raw = if mode.color_mode == COLOR_MODE_PER_LED { &live.colors } else { &mode.colors };
                    let intent = snapshot.color_intent.clone().filter(|value| value.valid(mode, raw));
                    crate::color::install(live, mode, intent);
                }
            }
            true
        } else {
            restore_controller_from_saved(client, live, snapshot)
        };
        if applied && snapshot.color_mode == COLOR_MODE_PER_LED {
            if let Some(dim) = snapshot.ram_dim_pct {
                dim_updates.push((live.id, dim.clamp(5, 100)));
            }
        }
        outcomes.push(SceneRestoreOutcome {
            device_id: Some(live.id),
            device_name: live.name.clone(),
            applied,
            detail: if applied { String::new() } else { "设备未接受保存的灯效".into() },
        });
        thread::sleep(Duration::from_millis(25));
    }
    for snapshot in saved {
        if !matched_saved.contains(&(snapshot as *const SavedControllerState as usize)) {
            outcomes.push(SceneRestoreOutcome {
                device_id: Some(snapshot.id),
                device_name: snapshot.name.clone(),
                applied: false,
                detail: "场景中的设备未连接".into(),
            });
        }
    }
    for live in controllers.iter().filter(|_| !startup) {
        if !matched_live.contains(&live.id) {
            outcomes.push(SceneRestoreOutcome {
                device_id: Some(live.id),
                device_name: live.name.clone(),
                applied: false,
                detail: "此设备未包含在场景中，已保持原样".into(),
            });
        }
    }
    if !dim_updates.is_empty() && load_prefs_checked().map(|prefs|
        dim_updates.iter().any(|(id, dim)| prefs.ram_dim.get(id) != Some(dim))).unwrap_or(true) {
        if let Err(error) = update_prefs(|prefs| {
            for (id, dim) in dim_updates { prefs.ram_dim.insert(id, dim); }
            Ok(())
        }) {
            outcomes.push(SceneRestoreOutcome { device_id: None, device_name: "软件设置".into(), applied: false, detail: format!("保存亮度设置失败: {error}") });
        }
    }
    outcomes
}

#[cfg(test)]
pub fn save_current_snapshot() -> Result<bool, String> {
    let _g = gate().lock().map_err(|e| e.to_string())?;
    if read_turned_off_state() {
        return Ok(false);
    }
    let mut client = OpenRgbClient::connect_with_retry(3, 400)?;
    let controllers = client.get_controllers()?;
    if controllers.is_empty() || !controllers.iter().any(|c| !c.is_off()) {
        return Ok(false);
    }
    let snap_ok = save_snapshot_to_disk(&controllers);
    log_info(&format!("SaveCurrentSnapshot: json={snap_ok}"));
    Ok(snap_ok)
}

pub fn schedule_debounced_save() {
    SAVE_GEN.fetch_add(1, Ordering::SeqCst);
    if SAVE_WORKER_RUNNING.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return;
    }
    thread::spawn(|| loop {
        let observed = SAVE_GEN.load(Ordering::SeqCst);
        thread::sleep(Duration::from_millis(450));
        if SAVE_GEN.load(Ordering::SeqCst) != observed {
            continue;
        }
        // User choices were captured under the SDK gate. Coalesce disk writes,
        // without a later hardware read that could mistake automatic Off for intent.
        if let Err(error) = crate::lighting::flush() { log_info(&error); }
        SAVE_WORKER_RUNNING.store(false, Ordering::SeqCst);
        if SAVE_GEN.load(Ordering::SeqCst) != observed
            && SAVE_WORKER_RUNNING.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_ok()
        {
            continue;
        }
        break;
    });
}

pub fn push_undo_snapshot(controllers: &[ControllerInfo], signature: Option<String>) {
    if let Ok(mut slot) = undo_slot().lock() {
        *slot = Some(UndoSnapshot {
            controllers: controllers.iter().map(capture_state).collect(),
            signature,
        });
    }
}

pub fn prepare_startup_restore() {
    thread::sleep(Duration::from_millis(1500));
    STARTUP_RESTORE_READY.store(true, Ordering::SeqCst);
}

pub fn restore_on_startup() -> Result<bool, String> {
    prepare_startup_restore();
    let result = restore_pending_startup();
    publish_startup_failure(&result);
    result
}

pub(crate) fn startup_display_ready() -> bool {
    let display=LAST_DISPLAY_STATE.load(Ordering::SeqCst);
    !crate::power::is_suspended() && (matches!(display,1|2) || (display == -1 && crate::service::is_process()))
}

pub(crate) fn publish_startup_failure(result: &Result<bool, String>) {
    if startup_display_ready() {
        if let Err(detail) = result {
            set_startup_error(Some(detail.clone()));
        }
    }
}

fn startup_failure(results: &[SceneRestoreOutcome], controllers: &[ControllerInfo]) -> String {
    let mut names = Vec::new();
    for result in results.iter().filter(|result| !result.applied) {
        let name = match controllers.iter().find(|c| Some(c.id) == result.device_id && c.name == result.device_name) {
            Some(c) if c.device_type == 0 => "主板与风扇",
            Some(c) if c.device_type == 1 => "内存",
            _ if result.device_name.contains("DRAM") => "内存",
            _ => result.device_name.as_str(),
        };
        if !names.contains(&name) { names.push(name); }
    }
    if names.is_empty() { "上次的灯光未能恢复".into() }
    else { format!("{}灯光未恢复", names.join("、")) }
}

pub fn restore_pending_startup() -> Result<bool, String> {
    if !startup_restore_pending() || !STARTUP_RESTORE_READY.load(Ordering::SeqCst) {
        return Ok(false);
    }
    let _g = gate().lock().map_err(|e| e.to_string())?;
    // Interactive launches wait for a known display state. The system service
    // may restore before logon while state is unknown; explicit Off still defers.
    if !startup_restore_pending() || !startup_display_ready() {
        return Ok(false);
    }
    load_prefs_checked()?;
    let policy = crate::lighting::startup()?;
    let last = if policy.mode == crate::lighting::StartupMode::Last { crate::lighting::last_choice()? } else { None };
    let fixed_policy = policy.mode == crate::lighting::StartupMode::Fixed;
    let plan = crate::lighting::startup_plan(policy, last);
    if matches!(plan, crate::lighting::StartupPlan::Keep) {
        cancel_startup_restore();
        return Ok(false);
    }
    // The startup worker schedules retries. Keep the SDK gate free between attempts.
    let mut client = OpenRgbClient::connect_with_retry(1, 0)
        .map_err(|error| {
            log_info(&format!("Startup SDK connection: {error}"));
            "灯控服务暂未就绪".to_string()
        })?;
    if !startup_restore_pending() || !startup_display_ready() {
        return Ok(false);
    }
    let controllers = client.get_controllers().map_err(|error| {
        log_info(&format!("Startup enumeration: {error}"));
        "暂时无法读取灯光设备".to_string()
    })?;
    log_info(&format!("Startup detected: {}", controllers.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ")));
    let saved = match plan {
        crate::lighting::StartupPlan::Off(mut expected) => {
            // Retain missing remembered devices so partial enumeration cannot
            // prematurely finish Off restoration before the motherboard appears.
            let matched: HashSet<u32> = match_controllers(&controllers, &expected).iter().map(|(c,_)|c.id).collect();
            expected.extend(controllers.iter().filter(|c|!matched.contains(&c.id)).map(capture_state));
            for saved in &mut expected { saved.was_off = true; }
            expected
        },
        crate::lighting::StartupPlan::Scene(saved) => saved,
        crate::lighting::StartupPlan::Keep => unreachable!(),
    };
    let still_pending = || startup_restore_pending() && startup_display_ready();
    let results = apply_startup_scene(&mut client, &controllers, &saved, still_pending);
    if !still_pending() { return Ok(false); }
    let all_ok = outcomes_succeeded(&results);
    if all_ok {
        write_turned_off_state(false)?;
        if fixed_policy {
            crate::lighting::remember(&client.get_controllers()?)?;
            crate::lighting::flush()?;
        }
        cancel_startup_restore();
    } else {
        for result in results.iter().filter(|result| !result.applied) {
            log_info(&format!("Startup pending: {} ({})", result.device_name, result.detail));
        }
        return Err(startup_failure(&results, &controllers));
    }
    Ok(all_ok)
}

fn outcomes_succeeded(results: &[SceneRestoreOutcome]) -> bool {
    !results.is_empty() && results.iter().all(|result| result.applied)
}

pub fn turn_off_lights_detailed(force: bool) -> Result<Option<Vec<SceneRestoreOutcome>>, String> {
    let _g = gate().lock().map_err(|e| e.to_string())?;
    let mut client = OpenRgbClient::connect_with_retry(4, 500)?;
    let controllers = client.get_controllers()?;
    if controllers.is_empty() {
        return Err("没有检测到可控制的灯光设备".into());
    }
    if force { crate::lighting::remember_off(&controllers)?; }
    let any_lit = controllers.iter().any(|c| !c.is_off());
    if !any_lit && !force {
        log_info("TurnOff: all controllers already off; preserving prior restore state");
        return Ok(None);
    }
    if any_lit && !read_turned_off_state() {
        let previous_snapshot = load_snapshot_from_disk().filter(|saved| !saved.is_empty());
        if startup_restore_pending() && snapshot_path().exists() && previous_snapshot.is_none() {
            return Err("无法读取现有恢复状态，已保留当前灯光".into());
        }
        let preserve_recent = startup_restore_pending() && previous_snapshot.is_some();
        if !preserve_recent && !save_snapshot_to_disk(&controllers) {
            return Err("无法保存关灯前的状态，已保留当前灯光".into());
        }
        write_turned_off_state(true)?;
    } else if any_lit && load_snapshot_from_disk().filter(|saved| !saved.is_empty()).is_none() {
        return Err("无法读取上一次的恢复状态，已保留当前灯光".into());
    }
    let mut outcomes = Vec::with_capacity(controllers.len());
    for c in &controllers {
        let already_off = c.is_off();
        let result = if already_off { Ok(true) } else { client.turn_controller_off(c) };
        let (applied, detail) = match result {
            Ok(true) => (true, String::new()),
            Ok(false) => (false, "设备未接受关灯指令".into()),
            Err(err) => (false, err),
        };
        outcomes.push(SceneRestoreOutcome { device_id: Some(c.id), device_name: c.name.clone(), applied, detail });
        if !already_off {
            thread::sleep(Duration::from_millis(25));
        }
    }
    thread::sleep(Duration::from_millis(50));
    if let Ok(after) = client.get_controllers() {
        for c in after {
            if !c.is_off() {
                let ok = client.turn_controller_off(&c).unwrap_or(false);
                if let Some(result) = outcomes.iter_mut().find(|r| r.device_id == Some(c.id)) {
                    result.applied = ok;
                    result.detail = if ok { String::new() } else { "设备未接受关灯指令".into() };
                }
            }
        }
    }
    Ok(Some(outcomes))
}

pub fn turn_off_lights(force: bool) -> Result<bool, String> {
    Ok(turn_off_lights_detailed(force)?.map(|results| outcomes_succeeded(&results)).unwrap_or(true))
}

pub fn restore_lights_detailed(force: bool) -> Result<Option<Vec<SceneRestoreOutcome>>, String> {
    let _g = gate().lock().map_err(|e| e.to_string())?;
    let was_off = read_turned_off_state();
    if !force && crate::lighting::manual_off()? { return Ok(None); }
    if !was_off && !force {
        log_info("Restore: skipped (was not turned off by us)");
        return Ok(None);
    }
    let mut client = OpenRgbClient::connect_with_retry(12, 500)?;
    let controllers = client.get_controllers()?;
    if controllers.is_empty() {
        return Err("没有检测到可恢复的灯光设备".into());
    }
    let saved = if force {
        crate::lighting::last_choice()?.map(|m| m.controllers).or_else(load_snapshot_from_disk)
    } else { load_snapshot_from_disk() };
    let saved = saved.filter(|saved| !saved.is_empty())
        .ok_or_else(|| "尚无可恢复的关灯前状态".to_string())?;
    let mut results = apply_saved_scene(&mut client, &controllers, &saved);
    if outcomes_succeeded(&results) {
        if force {
            crate::lighting::remember(&client.get_controllers()?)?;
            crate::lighting::flush()?;
        }
        if let Err(error) = write_turned_off_state(false) {
            results.push(SceneRestoreOutcome { device_id: None, device_name: "软件设置".into(), applied: false, detail: error });
        }
    }
    Ok(Some(results))
}

pub fn restore_lights(force: bool) -> Result<bool, String> {
    Ok(restore_lights_detailed(force)?.map(|results| outcomes_succeeded(&results)).unwrap_or(true))
}

pub fn undo_last_change_detailed() -> Result<Vec<SceneRestoreOutcome>, String> {
    let _g = gate().lock().map_err(|e| e.to_string())?;
    let saved = undo_slot().lock().map_err(|e| e.to_string())?.clone()
        .ok_or_else(|| "没有可撤销的操作".to_string())?;
    let mut client = OpenRgbClient::connect_with_retry(3, 300)?;
    let controllers = client.get_controllers()?;
    let results = apply_saved_scene(&mut client, &controllers, &saved.controllers);
    if outcomes_succeeded(&results) {
        *undo_slot().lock().map_err(|e| e.to_string())? = None;
        let after = client.get_controllers()?;
        crate::lighting::remember(&after)?;
        crate::lighting::flush()?;
        if after.iter().any(|c| !c.is_off()) { write_turned_off_state(false)?; }
    }
    Ok(results)
}

pub fn blink_identify(device_id: u32, zone_index: Option<usize>) -> Result<(), String> {
    let _g = gate().lock().map_err(|e| e.to_string())?;
    let mut client = OpenRgbClient::connect_with_retry(3, 300)?;
    let controllers = client.get_controllers()?;
    let Some(ctrl) = controllers.iter().find(|c| c.id == device_id).cloned() else {
        return Err("找不到对应设备".into());
    };
    let saved_before = capture_state(&ctrl);
    let direct = ctrl.modes.iter().find(|m| m.name.eq_ignore_ascii_case("Direct"));
    let static_mode = ctrl.modes.iter().find(|m| m.name.eq_ignore_ascii_case("Static") && m.color_mode == COLOR_MODE_MODE_SPECIFIC);
    let zone = if let Some(index) = zone_index {
        let zone = ctrl.zones.get(index).ok_or_else(|| "所选灯区不存在".to_string())?;
        if saved_before.color_mode != COLOR_MODE_PER_LED || direct.is_none() || ctrl.colors.is_empty() {
            return Err("当前灯效不能单独定位灯区，请先切换为分区逐灯".into());
        }
        let end = (zone.start_led + zone.leds_count as usize).min(ctrl.colors.len());
        if zone.start_led >= end { return Err("所选灯区没有可定位的灯珠".into()); }
        Some((zone.start_led, end))
    } else { None };
    if zone.is_none() && static_mode.is_none() && (direct.is_none() || ctrl.colors.is_empty()) {
        return Err("设备不支持闪灯定位".into());
    }

    fn accepted(result: Result<bool, String>) -> Result<(), String> {
        match result { Ok(true) => Ok(()), Ok(false) => Err("设备未接受闪灯指令".into()), Err(error) => Err(error) }
    }
    let mut touched = false;
    let blink_result = (|| -> Result<(), String> {
        for step in 0..2 {
            touched = true;
            if let Some((start, end)) = zone {
                if step == 0 {
                    let mode = direct.unwrap();
                    accepted(client.send_update_mode(ctrl.id, mode, mode.brightness, &[]))?;
                    thread::sleep(Duration::from_millis(25));
                }
                let mut leds = ctrl.colors.clone();
                leds[start..end].fill(0x00FF_FFFF);
                accepted(client.send_update_leds(ctrl.id, &leds))?;
                thread::sleep(Duration::from_millis(260));
                leds[start..end].fill(0);
                accepted(client.send_update_leds(ctrl.id, &leds))?;
            } else {
                if let Some(mode) = static_mode {
                    accepted(client.send_update_mode(ctrl.id, mode, mode.brightness_max, &vec![0x00FF_FFFF; mode.colors_min.max(1) as usize]))?;
                } else {
                    let mode = direct.unwrap();
                    accepted(client.send_update_mode(ctrl.id, mode, mode.brightness_max, &[]))?;
                    thread::sleep(Duration::from_millis(25));
                    accepted(client.send_update_leds(ctrl.id, &vec![0x00FF_FFFF; ctrl.colors.len()]))?;
                }
                thread::sleep(Duration::from_millis(260));
                accepted(client.turn_controller_off(&ctrl))?;
            }
            thread::sleep(Duration::from_millis(if step == 0 { 200 } else { 120 }));
        }
        Ok(())
    })();
    if touched && !restore_controller_from_saved(&mut client, &ctrl, &saved_before) {
        return Err("闪灯后未能恢复原灯效，请重新应用之前的场景".into());
    }
    blink_result
}

// Flash a selected group together while holding the SDK gate. Validate every
// target first, and restore every device that may have been touched even if a
// later command fails. This also leaves the user's undo/saved scene untouched.
pub(crate) fn blink_group_with_client(
    client: &mut OpenRgbClient,
    controllers: &[ControllerInfo],
    device_ids: &[u32],
) -> Result<(), String> {
    if device_ids.is_empty() { return Err("没有选择可定位的设备".into()); }
    let mut seen = HashSet::new();
    let mut targets = Vec::new();
    for id in device_ids {
        if !seen.insert(*id) { continue; }
        let ctrl = controllers.iter().find(|controller| controller.id == *id)
            .ok_or_else(|| format!("设备 {id} 已断开，未开始定位"))?;
        let static_mode = ctrl.modes.iter().find(|mode| mode.name.eq_ignore_ascii_case("Static") && mode.color_mode == COLOR_MODE_MODE_SPECIFIC);
        let direct = ctrl.modes.iter().find(|mode| mode.name.eq_ignore_ascii_case("Direct"));
        if static_mode.is_none() && (direct.is_none() || ctrl.colors.is_empty()) {
            return Err(format!("{} 不支持闪灯定位，未开始定位", ctrl.name));
        }
        targets.push((ctrl, capture_state(ctrl)));
    }
    let mut touched = vec![false; targets.len()];
    let mut failure: Option<String> = None;
    'cycles: for step in 0..2 {
        for (index, (ctrl, _)) in targets.iter().enumerate() {
            touched[index] = true;
            let result = if let Some(mode) = ctrl.modes.iter().find(|mode| mode.name.eq_ignore_ascii_case("Static") && mode.color_mode == COLOR_MODE_MODE_SPECIFIC) {
                client.send_update_mode(ctrl.id, mode, mode.brightness_max, &vec![0x00FF_FFFF; mode.colors_min.max(1) as usize])
            } else {
                let mode = ctrl.modes.iter().find(|mode| mode.name.eq_ignore_ascii_case("Direct")).unwrap();
                match client.send_update_mode(ctrl.id, mode, mode.brightness_max, &[]) {
                    Ok(true) => {
                        thread::sleep(Duration::from_millis(25));
                        client.send_update_leds(ctrl.id, &vec![0x00FF_FFFF; ctrl.colors.len()])
                    }
                    other => other,
                }
            };
            if !matches!(result, Ok(true)) {
                failure = Some(format!("{} 未接受闪灯指令", ctrl.name));
                break 'cycles;
            }
        }
        thread::sleep(Duration::from_millis(260));
        for (ctrl, _) in &targets {
            if !matches!(client.turn_controller_off(ctrl), Ok(true)) {
                failure = Some(format!("{} 未接受定位闪烁指令", ctrl.name));
                break 'cycles;
            }
        }
        thread::sleep(Duration::from_millis(if step == 0 { 200 } else { 120 }));
    }
    let mut restore_failed = Vec::new();
    for (index, (ctrl, saved)) in targets.iter().enumerate() {
        if touched[index] && !restore_controller_from_saved(client, ctrl, saved) {
            restore_failed.push(ctrl.name.clone());
        }
    }
    if !restore_failed.is_empty() {
        return Err(format!("定位后未能恢复 {}，请重新应用之前的场景", restore_failed.join("、")));
    }
    if let Some(error) = failure { return Err(format!("{error}，已尝试恢复原灯效")); }
    Ok(())
}

pub fn blink_identify_group(device_ids: &[u32]) -> Result<(), String> {
    let _g = gate().lock().map_err(|e| e.to_string())?;
    let mut client = OpenRgbClient::connect_with_retry(3, 300)?;
    let controllers = client.get_controllers()?;
    blink_group_with_client(&mut client, &controllers, device_ids)
}

pub fn query_status_text() -> String {
    match OpenRgbClient::connect_with_retry(2, 200) {
        Ok(mut client) => {
            let mut out = String::new();
            if let Ok(profs) = client.get_profile_list() {
                out.push_str(&format!("Profiles: {}\n", profs.join(", ")));
            }
            if let Ok(ctrls) = client.get_controllers() {
                for c in ctrls {
                    let mname = c
                        .modes
                        .get(c.active_mode as usize)
                        .map(|m| m.name.as_str())
                        .unwrap_or("?");
                    out.push_str(&format!(
                        "[{}] {} | mode={} ({}) | isOff={}\n",
                        c.id,
                        c.name,
                        c.active_mode,
                        mname,
                        c.is_off()
                    ));
                }
            }
            out
        }
        Err(e) => e,
    }
}

pub fn with_sdk_gate<F, T>(f: F) -> Result<T, String>
where
    F: FnOnce(&mut OpenRgbClient) -> Result<T, String>,
{
    let _g = gate().lock().map_err(|e| e.to_string())?;
    let mut client = OpenRgbClient::connect_with_retry(3, 300)?;
    f(&mut client)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(id: u32, name: &str, mode: &str) -> SavedControllerState {
        SavedControllerState {
            id, name: name.into(), serial: String::new(), location: String::new(), active_mode: 0, mode_name: mode.into(), flags: 0,
            speed: 0, brightness: 100, direction: 0, color_mode: 0,
            mode_colors: vec![], led_colors: vec![], was_off: false, ram_dim_pct: None, color_intent: None,
        }
    }

    fn controller(id: u32, name: &str) -> ControllerInfo {
        ControllerInfo {
            id, device_type: 0, name: name.into(), vendor: String::new(),
            description: String::new(), version: String::new(), serial: String::new(),
            location: String::new(), active_mode: 0, modes: vec![], zones: vec![], colors: vec![],
        }
    }

    #[test]
    fn undo_identity_follows_the_snapshot_and_is_optional_for_older_services() {
        let live = [controller(1, "board")];
        push_undo_snapshot(&live, Some("first".into()));
        assert_eq!(get_sync_summary().undo_signature.as_deref(), Some("first"));
        push_undo_snapshot(&live, None);
        let summary = get_sync_summary();
        assert!(summary.has_undo && summary.undo_signature.is_none());
        *undo_slot().lock().unwrap() = None;
        let mut legacy = serde_json::to_value(summary).unwrap();
        legacy.as_object_mut().unwrap().remove("undo_signature");
        let decoded: SyncStatusSummary = serde_json::from_value(legacy).unwrap();
        assert!(decoded.has_undo && decoded.undo_signature.is_none());
    }

    #[test]
    fn identical_device_names_keep_exact_id_matches() {
        let live = vec![controller(2, "ENE DRAM"), controller(1, "ENE DRAM"), controller(3, "new device")];
        let saved = vec![snapshot(1, "ENE DRAM", "Static"), snapshot(2, "ENE DRAM", "Rainbow")];
        let matches = match_controllers(&live, &saved);
        assert_eq!(matches.len(), 2);
        assert!(matches.iter().any(|(device, state)| device.id == 1 && state.mode_name == "Static"));
        assert!(matches.iter().any(|(device, state)| device.id == 2 && state.mode_name == "Rainbow"));
        assert!(!matches.iter().any(|(device, _)| device.id == 3));
    }

    #[test]
    fn physical_location_wins_when_identical_devices_swap_indexes() {
        let mut first = snapshot(1, "ENE DRAM", "Static");
        let mut second = snapshot(2, "ENE DRAM", "Rainbow");
        first.location = "SMBus address A".into();
        second.location = "SMBus address B".into();
        let mut live_a = controller(2, "ENE DRAM");
        let mut live_b = controller(1, "ENE DRAM");
        live_a.location = "SMBus address A".into();
        live_b.location = "SMBus address B".into();
        let live = vec![live_a, live_b];
        let saved = vec![first, second];
        let matches = match_controllers(&live, &saved);
        assert!(matches.iter().any(|(device, state)| device.location == "SMBus address A" && state.mode_name == "Static"));
        assert!(matches.iter().any(|(device, state)| device.location == "SMBus address B" && state.mode_name == "Rainbow"));

        let legacy = vec![snapshot(7, "ENE DRAM", "Static"), snapshot(8, "ENE DRAM", "Rainbow")];
        assert!(match_controllers(&live, &legacy).is_empty(), "ambiguous old snapshots should not be assigned by order");
    }

    #[test]
    fn old_scenes_remain_readable_and_partial_restore_is_not_success() {
        let mut value = serde_json::to_value(snapshot(1, "board", "Static")).unwrap();
        value.as_object_mut().unwrap().remove("RamDimPct");
        value.as_object_mut().unwrap().remove("Serial");
        value.as_object_mut().unwrap().remove("Location");
        let old: SavedControllerState = serde_json::from_value(value).unwrap();
        assert_eq!(old.ram_dim_pct, None);
        let results = vec![
            SceneRestoreOutcome { device_id: Some(1), device_name: "board".into(), applied: true, detail: String::new() },
            SceneRestoreOutcome { device_id: Some(2), device_name: "ram".into(), applied: false, detail: "offline".into() },
        ];
        assert!(!outcomes_succeeded(&results));
        assert!(!outcomes_succeeded(&[]));
        assert!(outcomes_succeeded(&results[..1]));
        let mut legacy: StudioPrefs = serde_json::from_str("{}").unwrap();
        assert!(!legacy.sync_paused);
        assert_eq!(legacy.appearance, "system");
        assert!(legacy.preview_motion);
        legacy.sync_paused = true;
        let loaded: StudioPrefs = serde_json::from_str(&serde_json::to_string(&legacy).unwrap()).unwrap();
        assert!(loaded.sync_paused, "pause preference should survive a restart");
    }

    #[test]
    fn damaged_preferences_and_failed_replace_preserve_original_data() {
        let root = std::env::temp_dir().join(format!("openrgb-studio-preservation-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let prefs = root.join("bad-prefs.json");
        let original = b"{ malformed user configuration";
        fs::write(&prefs, original).unwrap();
        assert!(load_prefs_at(&prefs).is_err());
        assert_eq!(fs::read(&prefs).unwrap(), original);
        let destination = root.join("directory-target");
        fs::create_dir(&destination).unwrap();
        let marker = destination.join("keep.txt");
        fs::write(&marker, b"keep").unwrap();
        assert!(atomic_write(&destination, b"replacement").is_err());
        assert_eq!(fs::read(&marker).unwrap(), b"keep");
        assert_eq!(fs::read_dir(&root).unwrap().count(), 2, "temporary file must be cleaned up");
        fs::remove_file(marker).unwrap();
        fs::remove_dir(destination).unwrap();
        fs::remove_file(prefs).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn startup_does_not_restore_while_display_is_off() {
        let previous = LAST_DISPLAY_STATE.swap(0, Ordering::SeqCst);
        mark_startup_restore();
        let result = restore_on_startup();
        assert!(!result.unwrap(), "the display-off state must not trigger a restore");
        assert!(startup_restore_pending(), "startup restore must remain pending for display-on");
        LAST_DISPLAY_STATE.store(-1, Ordering::SeqCst);
        let unknown_result = restore_pending_startup();
        let pending = startup_restore_pending();
        cancel_startup_restore();
        LAST_DISPLAY_STATE.store(previous, Ordering::SeqCst);
        assert!(!unknown_result.unwrap(), "an unknown display state must not trigger a restore");
        assert!(pending, "startup restore must remain pending until Windows reports the display state");
    }

    #[test]
    #[ignore = "read-only diagnostic requires the local OpenRGB SDK server"]
    fn inspect_live_hardware_read_only() {
        let mut client = OpenRgbClient::connect_with_retry(1, 0).expect("OpenRGB server");
        let controllers = client.get_controllers().expect("read controllers");
        println!("Detected {} controller(s)", controllers.len());
        for controller in &controllers {
            let modes: Vec<_> = controller.modes.iter().map(|mode| format!("{}(color={}, flags={:#x})", mode.name, mode.color_mode, mode.flags)).collect();
            println!("[{}] {} type={} leds={} active={} off={} modes={}", controller.id, controller.name, controller.device_type, controller.colors.len(), controller.active_mode, controller.is_off(), modes.join(", "));
        }
        assert!(!controllers.is_empty(), "server reported no controllers");
    }
}
