use crate::color;
use crate::openrgb::{
    COLOR_MODE_MODE_SPECIFIC, COLOR_MODE_PER_LED, ControllerInfo, ModeInfo, OpenRgbClient,
    MODE_FLAG_HAS_BRIGHTNESS, MODE_FLAG_HAS_DIRECTION_LR, MODE_FLAG_HAS_SPEED,
};
use crate::sync::{
    self, CustomPreset, SavedControllerState, StudioPrefs, SyncStatusSummary,
};
use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};
use std::os::windows::process::CommandExt;
use std::process::Command;
#[cfg(test)]
use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModeDto {
    pub index: i32,
    pub name: String,
    pub label_zh: String,
    pub has_speed: bool,
    pub has_direction: bool,
    pub has_brightness: bool,
    pub speed_min: u32,
    pub speed_max: u32,
    pub speed_pct: u8,
    pub brightness_min: u32,
    pub brightness_max: u32,
    pub brightness_pct: u8,
    pub color_mode: u32,
    pub direction: u32,
    pub color_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneDto {
    pub key: String,
    pub index: usize,
    pub raw_name: String,
    pub default_label_zh: String,
    pub label_zh: String,
    pub hidden: bool,
    pub start_led: usize,
    pub leds_count: u32,
    pub color_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControllerDto {
    pub id: u32,
    pub name: String,
    pub friendly_name: String,
    pub subtitle: String,
    pub role: String,
    pub active_mode: i32,
    pub is_off: bool,
    pub modes: Vec<ModeDto>,
    pub zones: Vec<ZoneDto>,
    pub led_count: usize,
    pub ram_dim_pct: u8,
    #[serde(default)]
    pub preview_colors: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct ScenePalette {
    pub id: &'static str,
    pub board_color: &'static str,
    pub ram_color: &'static str,
    pub board_brightness_pct: u8,
    pub ram_brightness_pct: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenePaletteDto {
    pub id: String, pub board_color: String, pub ram_color: String,
    pub board_brightness_pct: u8, pub ram_brightness_pct: u8,
    #[serde(default)]
    pub ram_gradient: Vec<String>,
}
fn scene_palettes() -> Vec<ScenePaletteDto> {
    SCENE_PALETTES.iter().map(|p| ScenePaletteDto {id:p.id.into(),board_color:p.board_color.into(),ram_color:p.ram_color.into(),
        board_brightness_pct:p.board_brightness_pct,ram_brightness_pct:p.ram_brightness_pct,
        ram_gradient:scene_ram_gradient(p.id).iter().map(|hex| (*hex).into()).collect()}).collect()
}

// One source for the colors sent to hardware and shown by the scene picker.
const SCENE_PALETTES: &[ScenePalette] = &[
    ScenePalette { id: "moonlight", board_color: "#D8E6FF", ram_color: "#D8E6FF", board_brightness_pct: 59, ram_brightness_pct: 70 },
    ScenePalette { id: "amber_warm", board_color: "#FF861F", ram_color: "#FF992C", board_brightness_pct: 65, ram_brightness_pct: 75 },
    ScenePalette { id: "ocean_static", board_color: "#4EA9D6", ram_color: "#99D3E8", board_brightness_pct: 69, ram_brightness_pct: 75 },
    ScenePalette { id: "mist_dawn", board_color: "#B9D2E8", ram_color: "#C9DCEC", board_brightness_pct: 45, ram_brightness_pct: 55 },
    ScenePalette { id: "forest_calm", board_color: "#56B48B", ram_color: "#8BD6AC", board_brightness_pct: 49, ram_brightness_pct: 60 },
    ScenePalette { id: "afterglow", board_color: "#FFAE82", ram_color: "#C99BD9", board_brightness_pct: 67, ram_brightness_pct: 70 },
    ScenePalette { id: "blue_hour", board_color: "#526BBC", ram_color: "#8A9DE5", board_brightness_pct: 29, ram_brightness_pct: 45 },
    ScenePalette { id: "cyber_duo", board_color: "#75BBD8", ram_color: "#C99ED8", board_brightness_pct: 100, ram_brightness_pct: 100 },
    ScenePalette { id: "celadon", board_color: "#73C5BF", ram_color: "#DDE6D8", board_brightness_pct: 54, ram_brightness_pct: 62 },
    ScenePalette { id: "sakura", board_color: "#E6ABC4", ram_color: "#EEE4EE", board_brightness_pct: 52, ram_brightness_pct: 62 },
    ScenePalette { id: "sand", board_color: "#DAB58D", ram_color: "#DADFE7", board_brightness_pct: 56, ram_brightness_pct: 63 },
    ScenePalette { id: "aurora", board_color: "#45D7A8", ram_color: "#877BE7", board_brightness_pct: 54, ram_brightness_pct: 62 },
    ScenePalette { id: "bamboo", board_color: "#9CB69A", ram_color: "#DEE2CA", board_brightness_pct: 48, ram_brightness_pct: 58 },
    ScenePalette { id: "glacier", board_color: "#82C6DE", ram_color: "#E3ECF1", board_brightness_pct: 50, ram_brightness_pct: 62 },
    ScenePalette { id: "iris", board_color: "#AA97CF", ram_color: "#DDD3EC", board_brightness_pct: 45, ram_brightness_pct: 58 },
    ScenePalette { id: "terracotta", board_color: "#CE866F", ram_color: "#E8C8AB", board_brightness_pct: 48, ram_brightness_pct: 60 },
    ScenePalette { id: "crimson_moon", board_color: "#C9627A", ram_color: "#D6ADB8", board_brightness_pct: 38, ram_brightness_pct: 52 },
    ScenePalette { id: "tide", board_color: "#54AAB1", ram_color: "#ADCED9", board_brightness_pct: 42, ram_brightness_pct: 56 },
    ScenePalette { id: "firefly", board_color: "#B6C778", ram_color: "#E7CE92", board_brightness_pct: 42, ram_brightness_pct: 56 },
    ScenePalette { id: "starlit", board_color: "#7089C9", ram_color: "#BEB3DD", board_brightness_pct: 32, ram_brightness_pct: 48 },
    ScenePalette { id: "peach_cloud", board_color: "#D99585", ram_color: "#D8A0BC", board_brightness_pct: 46, ram_brightness_pct: 60 },
    ScenePalette { id: "deep_sea", board_color: "#3F919C", ram_color: "#668DCE", board_brightness_pct: 40, ram_brightness_pct: 56 },
    ScenePalette { id: "rose_nebula", board_color: "#BC6D98", ram_color: "#B18CCA", board_brightness_pct: 40, ram_brightness_pct: 58 },
    ScenePalette { id: "jade_stream", board_color: "#699B87", ram_color: "#A8D4B8", board_brightness_pct: 46, ram_brightness_pct: 60 },
    ScenePalette { id: "autumn_glow", board_color: "#C99A66", ram_color: "#E2B775", board_brightness_pct: 48, ram_brightness_pct: 60 },
    ScenePalette { id: "rain_neon", board_color: "#586AAA", ram_color: "#8D7AC7", board_brightness_pct: 38, ram_brightness_pct: 54 },
    ScenePalette { id: "opal", board_color: "#A5B6C1", ram_color: "#C4B6D9", board_brightness_pct: 45, ram_brightness_pct: 58 },
    ScenePalette { id: "mountain_haze", board_color: "#8A91B0", ram_color: "#A5A8CA", board_brightness_pct: 34, ram_brightness_pct: 50 },
    ScenePalette { id: "candlelight", board_color: "#CF8D52", ram_color: "#E2B488", board_brightness_pct: 36, ram_brightness_pct: 48 },
    ScenePalette { id: "pine_wind", board_color: "#6C9C8D", ram_color: "#C6CDAF", board_brightness_pct: 38, ram_brightness_pct: 52 },
    ScenePalette { id: "moon_tide", board_color: "#7C9DBD", ram_color: "#CED7E3", board_brightness_pct: 32, ram_brightness_pct: 46 },
    ScenePalette { id: "velvet_night", board_color: "#936995", ram_color: "#C69FAE", board_brightness_pct: 30, ram_brightness_pct: 46 },
];

fn scene_ram_gradient(id: &str) -> &'static [&'static str] {
    match id {
        "peach_cloud" => &["#9683D0", "#D8A0BC", "#E9BA96"],
        "deep_sea" => &["#62C1BF", "#668DCE", "#927BD2"],
        "rose_nebula" => &["#7691CF", "#B18CCA", "#DCA2BF"],
        "jade_stream" => &["#76BAA0", "#A8D4B8", "#D6DAB3"],
        "autumn_glow" => &["#C48162", "#E2B775", "#E8D5A0"],
        "rain_neon" => &["#4EAFC0", "#8D7AC7", "#C878A7"],
        "opal" => &["#9BCBCE", "#C4B6D9", "#E4C4BA"],
        "mountain_haze" => &["#808EBD", "#A5A8CA", "#D1BDCE"],
        _ => &[],
    }
}

fn is_breathing_scene(id: &str) -> bool {
    matches!(id, "cyber_duo" | "aurora" | "tide" | "firefly" | "starlit" | "candlelight" | "pine_wind" | "moon_tide" | "velvet_night")
}

fn scene_palette(id: &str) -> Option<&'static ScenePalette> {
    SCENE_PALETTES.iter().find(|palette| palette.id == id)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioStateDto {
    pub connected: bool,
    pub error: Option<String>,
    pub prefs_error: Option<String>,
    pub controllers: Vec<ControllerDto>,
    pub lighting_signature: Option<String>,
    pub scene_palettes: Vec<ScenePaletteDto>,
    pub prefs: StudioPrefs,
    pub sync: SyncStatusSummary,
    pub action_report: Option<ActionReport>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceActionResult {
    pub device_id: Option<u32>,
    pub device_name: String,
    pub applied: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionReport {
    pub action: String,
    pub results: Vec<DeviceActionResult>,
}

fn reported_state(action: &str, results: Vec<DeviceActionResult>) -> StudioStateDto {
    let mut state = build_studio_state();
    state.action_report = Some(ActionReport { action: action.into(), results });
    state
}

fn reported_outcomes(action: &str, outcomes: Vec<sync::SceneRestoreOutcome>) -> StudioStateDto {
    reported_state(action, outcomes.into_iter().map(|outcome| DeviceActionResult {
        device_id: outcome.device_id,
        device_name: outcome.device_name,
        applied: outcome.applied,
        detail: outcome.detail,
    }).collect())
}

fn record_successful_action(client: &mut OpenRgbClient, results: &mut Vec<DeviceActionResult>) {
    if !results.iter().any(|result| result.applied) { return; }
    sync::cancel_startup_restore();
    let remembered = client.get_controllers().and_then(|live| crate::lighting::remember(&live));
    if let Err(error) = remembered {
        results.push(DeviceActionResult { device_id: None, device_name: "灯光记忆".into(), applied: false, detail: error });
    }
    if sync::read_turned_off_state() {
        if let Err(error) = sync::write_turned_off_state(false) {
            results.push(DeviceActionResult { device_id: None, device_name: "软件设置".into(), applied: false, detail: error });
        }
    }
    sync::schedule_debounced_save();
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplyModeRequest {
    pub device_ids: Vec<u32>,
    pub mode_name: Option<String>,
    pub mode_index: Option<i32>,
    pub color_hex: Option<String>,
    pub speed_pct: Option<u8>,
    pub brightness_pct: Option<u8>,
    pub direction: Option<u32>,
    pub zone_index: Option<usize>,
    pub record_undo: Option<bool>,
    pub preserve_current_color: Option<bool>,
}

fn translate_mode_name(name: &str) -> String {
    match name.trim() {
        "Direct" => "分区逐灯",
        "Off" => "关闭灯光",
        "Static" => "纯色常亮",
        "Breathing" => "呼吸渐变",
        "Flashing" => "单色闪烁",
        "Double Flash" => "双闪脉冲",
        "Spectrum Cycle" | "Color Cycle" => "七彩循环",
        "Rainbow" => "彩虹流动",
        "Chase Fade" => "渐变流星",
        "Chase" => "跑马追逐",
        "Random Flicker" => "星点闪烁",
        "Random" => "随机变色",
        "Wave 1" => "波浪律动 1",
        "Wave 2" => "波浪律动 2",
        "Wave 3" => "波浪律动 3",
        "Wave 4" => "波浪律动 4",
        other => other,
    }
    .to_string()
}

fn translate_zone_name(name: &str) -> String {
    match name.trim() {
        "DRAM" => "内存灯条",
        "ARGB_V2_1" => "ARGB 接口 1",
        "ARGB_V2_2" => "ARGB 接口 2",
        "ARGB_V2_3" => "ARGB 接口 3",
        "Game On LED" => "主板状态灯",
        "Chipset Accent" => "芯片组灯区",
        "LED_C" => "12V RGB 口",
        "I/O Cover" => "I/O 装甲灯带",
        other => other,
    }
    .to_string()
}

fn speed_to_pct(val: u32, smin: u32, smax: u32) -> u8 {
    if smin == smax {
        return 50;
    }
    if smin > smax {
        let span = (smin - smax) as f64;
        let pos = (smin.saturating_sub(val)) as f64;
        ((pos / span) * 100.0).round().clamp(0.0, 100.0) as u8
    } else {
        let span = (smax - smin) as f64;
        let pos = (val.saturating_sub(smin)) as f64;
        ((pos / span) * 100.0).round().clamp(0.0, 100.0) as u8
    }
}

fn pct_to_speed(pct: u8, smin: u32, smax: u32) -> u32 {
    let p = (pct.min(100) as f64) / 100.0;
    if smin > smax {
        let span = (smin - smax) as f64;
        smin.saturating_sub((span * p).round() as u32).clamp(smax, smin)
    } else {
        let span = (smax - smin) as f64;
        (smin + (span * p).round() as u32).clamp(smin, smax)
    }
}

fn bri_to_pct(val: u32, bmin: u32, bmax: u32) -> u8 {
    if bmax <= bmin {
        return 100;
    }
    (((val.saturating_sub(bmin)) as f64 / (bmax - bmin) as f64) * 100.0)
        .round()
        .clamp(0.0, 100.0) as u8
}

fn pct_to_bri(pct: u8, bmin: u32, bmax: u32) -> u32 {
    if bmax <= bmin {
        return bmax;
    }
    let span = (bmax - bmin) as f64;
    (bmin + (span * (pct.min(100) as f64 / 100.0)).round() as u32).clamp(bmin, bmax)
}

fn rescale_led_color(color: u32, previous_pct: u8, next_pct: u8) -> u32 {
    let old = u32::from(previous_pct.clamp(5, 100));
    let next = u32::from(next_pct.clamp(5, 100));
    let channel = |shift: u32| ((((color >> shift) & 0xff) * next + old / 2) / old).min(255) << shift;
    channel(0) | channel(8) | channel(16)
}

fn uses_software_ram_dimming(controller: &ControllerInfo, mode: &ModeInfo) -> bool {
    is_ram_controller(controller) && mode.color_mode == COLOR_MODE_PER_LED
        && (mode.flags & MODE_FLAG_HAS_BRIGHTNESS) == 0
}

// Automatic or multicolor effects do not have one truthful color to carry over.
fn uniform_current_color(controller: &ControllerInfo, prefs: &StudioPrefs) -> Option<String> {
    // A very dark target can quantize to black; intent still preserves its hue.
    if let Some(intent) = color::current(controller).filter(|v| v.targets.iter().any(Option::is_some)) {
        let target = intent.targets.first().copied().flatten()?;
        return intent.targets.iter().all(|v| *v == Some(target)).then(|| sync::orgb_to_hex(target));
    }
    if controller.is_off() { return None; }
    let current = controller.modes.iter().find(|mode| mode.index == controller.active_mode)?;
    let colors = match current.color_mode {
        COLOR_MODE_MODE_SPECIFIC => &current.colors,
        COLOR_MODE_PER_LED => &controller.colors,
        _ => return None,
    };
    let first = *colors.first()? & 0x00FF_FFFF;
    if first == 0 || colors.iter().any(|color| (color & 0x00FF_FFFF) != first) { return None; }
    let color = if uses_software_ram_dimming(controller, current) {
        let dim = prefs.ram_dim.get(&controller.id).copied().unwrap_or(100);
        rescale_led_color(first, dim, 100)
    } else { first };
    Some(sync::orgb_to_hex(color))
}

fn is_ram_controller(c: &ControllerInfo) -> bool {
    c.device_type == 1 || c.name.to_ascii_uppercase().contains("DRAM")
}

fn is_board_controller(c: &ControllerInfo) -> bool {
    c.device_type == 0
}

fn enrich_controller(
    c: &ControllerInfo,
    ram_ordinal: usize,
    prefs: &StudioPrefs,
) -> ControllerDto {
    let is_ram = is_ram_controller(c);
    let is_mb = is_board_controller(c) && !is_ram;
    let role = if is_ram {
        "ram"
    } else if is_mb {
        "motherboard"
    } else {
        "other"
    }
    .to_string();

    let (friendly_name, subtitle) = if is_ram {
        let ordinal = ram_ordinal + 1;
        let addr = c
            .location
            .split("address ")
            .nth(1)
            .unwrap_or("SMBus")
            .to_string();
        (format!("内存 {ordinal} · {}", c.name), format!("{} 颗灯珠 · {addr}", c.colors.len()))
    } else if is_mb {
        (
            c.name.clone(),
            format!("{} 个硬件灯区 · 共 {} 颗灯珠", c.zones.len(), c.colors.len()),
        )
    } else {
        (c.name.clone(), format!("{} 颗灯珠", c.colors.len()))
    };

    let intent = color::current(c);
    let software_dimmed = c.modes.iter().find(|m| m.index == c.active_mode)
        .is_some_and(|m| uses_software_ram_dimming(c, m));
    let dim_pct = if software_dimmed {
        intent.as_ref().map(|v| v.software_brightness)
            .unwrap_or_else(|| prefs.ram_dim.get(&c.id).copied().unwrap_or(100)).clamp(5,100)
    } else { prefs.ram_dim.get(&c.id).copied().unwrap_or(100).clamp(5,100) };
    let displayed_led_color = |index: usize, raw: u32| {
        if let Some(target) = intent.as_ref().filter(|v| v.color_mode == COLOR_MODE_PER_LED)
            .and_then(|v| v.targets.get(index)).copied().flatten() {
            sync::orgb_to_hex(target)
        } else {
            sync::orgb_to_hex(if software_dimmed { rescale_led_color(raw,dim_pct,100) } else { raw })
        }
    };
    let fallback_led_col = c.colors.iter().enumerate()
        .find(|(_, x)| (**x & 0x00FF_FFFF) != 0)
        .map(|(index, raw)| displayed_led_color(index,*raw))
        .unwrap_or_else(|| "#38BDF8".to_string());

    let modes = c
        .modes
        .iter()
        .map(|m| {
            let color_hex = if m.color_mode == COLOR_MODE_MODE_SPECIFIC
                && !m.colors.is_empty()
                && (m.colors[0] & 0x00FF_FFFF) != 0
            {
                let target = intent.as_ref().filter(|_| m.index == c.active_mode)
                    .and_then(|v| v.targets.first()).copied().flatten();
                sync::orgb_to_hex(target.unwrap_or(m.colors[0]))
            } else if m.color_mode == COLOR_MODE_PER_LED {
                fallback_led_col.clone()
            } else {
                "#38BDF8".to_string()
            };
            let has_speed = (m.flags & MODE_FLAG_HAS_SPEED) != 0 && m.speed_min != m.speed_max;
            let has_bri = (m.flags & MODE_FLAG_HAS_BRIGHTNESS) != 0 && m.brightness_max > m.brightness_min;
            // Never report stale bri=0 from TurnOff as 0% in UI unless mode itself is Off
            let effective_bri = if has_bri && m.brightness == 0 && !c.is_off() {
                m.brightness_max
            } else {
                m.brightness
            };
            ModeDto {
                index: m.index,
                name: m.name.clone(),
                label_zh: translate_mode_name(&m.name),
                has_speed,
                has_direction: (m.flags & MODE_FLAG_HAS_DIRECTION_LR) != 0,
                has_brightness: has_bri,
                speed_min: m.speed_min,
                speed_max: m.speed_max,
                speed_pct: speed_to_pct(m.speed, m.speed_min, m.speed_max),
                brightness_min: m.brightness_min,
                brightness_max: m.brightness_max,
                brightness_pct: if has_bri {
                    bri_to_pct(effective_bri, m.brightness_min, m.brightness_max)
                } else if is_ram && m.color_mode == COLOR_MODE_PER_LED {
                    dim_pct
                } else {
                    100
                },
                color_mode: m.color_mode,
                direction: m.direction,
                color_hex,
            }
        })
        .collect();

    let zones = c
        .zones
        .iter()
        .map(|z| {
            let key = format!("{}:{}", c.id, z.index);
            let default_zh = translate_zone_name(&z.name);
            let label_zh = prefs
                .zone_aliases
                .get(&key)
                .filter(|s| !s.trim().is_empty())
                .cloned()
                .unwrap_or_else(|| default_zh.clone());
            let hidden = prefs.hidden_zones.contains(&key);
            let z_col = if z.leds_count > 0 && z.start_led < c.colors.len() {
                let end = (z.start_led + z.leds_count as usize).min(c.colors.len());
                c.colors[z.start_led..end]
                    .iter().enumerate()
                    .find(|(_, x)| (**x & 0x00FF_FFFF) != 0)
                    .map(|(offset, raw)| displayed_led_color(z.start_led + offset, *raw))
                    .unwrap_or_else(|| "#38BDF8".to_string())
            } else {
                "#38BDF8".to_string()
            };
            ZoneDto {
                key,
                index: z.index,
                raw_name: z.name.clone(),
                default_label_zh: default_zh,
                label_zh,
                hidden,
                start_led: z.start_led,
                leds_count: z.leds_count,
                color_hex: z_col,
            }
        })
        .collect();

    ControllerDto {
        id: c.id,
        name: c.name.clone(),
        friendly_name,
        subtitle,
        role,
        active_mode: c.active_mode,
        is_off: c.is_off(),
        modes,
        zones,
        led_count: c.colors.len(),
        ram_dim_pct: dim_pct,
        preview_colors: if is_ram && c.modes.iter().any(|m| m.index == c.active_mode && m.color_mode == COLOR_MODE_PER_LED) {
            c.colors.iter().enumerate().map(|(i, raw)| displayed_led_color(i, *raw)).collect()
        } else { Vec::new() },
    }
}

// Compare observed device state rather than assuming the last scene is still active.
// Dynamic effects have no readable phase; hash only their exposed mode parameters.
fn lighting_signature(controllers: &[ControllerInfo], prefs: &StudioPrefs) -> Option<String> {
    if controllers.is_empty() { return None; }
    let mut devices: Vec<_> = controllers.iter().collect();
    devices.sort_by_key(|controller| controller.id);
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    devices.len().hash(&mut hasher);
    for controller in devices {
        let mode = controller.modes.iter().find(|mode| mode.index == controller.active_mode)?;
        controller.id.hash(&mut hasher);
        controller.device_type.hash(&mut hasher);
        controller.name.hash(&mut hasher);
        controller.serial.hash(&mut hasher);
        controller.location.hash(&mut hasher);
        mode.index.hash(&mut hasher);
        mode.name.hash(&mut hasher);
        mode.flags.hash(&mut hasher);
        mode.color_mode.hash(&mut hasher);
        controller.is_off().hash(&mut hasher);
        if (mode.flags & MODE_FLAG_HAS_SPEED) != 0 { mode.speed.hash(&mut hasher); }
        if (mode.flags & MODE_FLAG_HAS_BRIGHTNESS) != 0 { mode.brightness.hash(&mut hasher); }
        if (mode.flags & MODE_FLAG_HAS_DIRECTION_LR) != 0 { mode.direction.hash(&mut hasher); }
        match mode.color_mode {
            COLOR_MODE_MODE_SPECIFIC => mode.colors.hash(&mut hasher),
            COLOR_MODE_PER_LED => {
                controller.colors.hash(&mut hasher);
                if uses_software_ram_dimming(controller, mode) {
                    prefs.ram_dim.get(&controller.id).copied().unwrap_or(100).clamp(5, 100).hash(&mut hasher);
                }
            }
            _ => {}
        }
    }
    Some(format!("v1:{:016x}", hasher.finish()))
}

pub fn build_studio_state() -> StudioStateDto {
    let (prefs, prefs_error) = match sync::load_prefs_checked() {
        Ok(prefs) => (prefs, None),
        Err(error) => (StudioPrefs::default(), Some(error)),
    };
    let sync_sum = sync::get_sync_summary();
    match sync::with_sdk_gate(|client| client.get_controllers()) {
        Ok(list) => {
            let mut ram_idx = 0usize;
            let mut dtos = Vec::with_capacity(list.len());
            for c in &list {
                let ord = if is_ram_controller(c) {
                    let r = ram_idx;
                    ram_idx += 1;
                    r
                } else {
                    0
                };
                dtos.push(enrich_controller(c, ord, &prefs));
            }
            StudioStateDto {
                connected: true,
                error: None,
                prefs_error,
                controllers: dtos,
                lighting_signature: lighting_signature(&list, &prefs),
                scene_palettes: scene_palettes(),
                prefs,
                sync: sync_sum,
                action_report: None,
            }
        }
        Err(e) => StudioStateDto {
            connected: false,
            error: Some(e),
            prefs_error,
            controllers: Vec::new(),
            lighting_signature: None,
            scene_palettes: scene_palettes(),
            prefs,
            sync: sync_sum,
            action_report: None,
        },
    }
}

// SDK waits and snapshot I/O must not block the native window event loop.
// The SDK gate still serialises device access across these background commands.
#[tauri::command(async)]
pub fn get_studio_state() -> Result<StudioStateDto, String> {
    if let Some(value) = crate::service::call("get_studio_state", serde_json::Value::Null) { return value; }
    Ok(build_studio_state())
}

#[tauri::command(async)]
pub fn retry_startup_lighting() -> Result<StudioStateDto, String> {
    if let Some(value) = crate::service::call("retry_startup_lighting", serde_json::Value::Null) {
        return value;
    }
    // Retry the configured startup policy, including fixed choices and manual Off.
    // Keep the pending state on partial failure so the same request can be retried.
    let result = sync::restore_pending_startup();
    sync::publish_startup_failure(&result);
    Ok(build_studio_state())
}

const MODE_FLAG_REQUIRES_ENTIRE_DEVICE: u32 = 1 << 10;

fn ensure_exit_entire_device(
    client: &mut OpenRgbClient,
    ctrl: &ControllerInfo,
    target_flags: u32,
) -> Result<(), String> {
    let cur_entire = ctrl
        .modes
        .iter().find(|mode| mode.index == ctrl.active_mode)
        .map(|m| (m.flags & MODE_FLAG_REQUIRES_ENTIRE_DEVICE) != 0)
        .unwrap_or(false);
    if cur_entire && (target_flags & MODE_FLAG_REQUIRES_ENTIRE_DEVICE) == 0 {
        if let Some(static_m) = ctrl
            .modes
            .iter()
            .find(|m| m.name.trim().eq_ignore_ascii_case("Static"))
        {
            let cols = if static_m.color_mode == COLOR_MODE_MODE_SPECIFIC {
                vec![0u32; static_m.colors_min.max(1) as usize]
            } else {
                Vec::new()
            };
            require_ack(client.send_update_mode(ctrl.id, static_m, 0, &cols), "无法退出当前整机灯效")?;
            thread::sleep(Duration::from_millis(65));
        } else {
            return Err("设备没有可用于退出整机灯效的静态模式".into());
        }
    }
    Ok(())
}

fn require_ack(result: Result<bool, String>, detail: &str) -> Result<(), String> {
    match result {
        Ok(true) => Ok(()),
        Ok(false) => Err(detail.to_string()),
        Err(e) => Err(format!("{detail}: {e}")),
    }
}

fn preset_mode<'a>(controller: &'a ControllerInfo, name: &str) -> Result<&'a ModeInfo, String> {
    controller.modes.iter().find(|m| m.name.eq_ignore_ascii_case(name))
        .ok_or_else(|| format!("设备不支持 {name} 灯效"))
}

// Shared target output path. Snapshot/undo/identify writes intentionally bypass it.
fn write_target_mode(client: &mut OpenRgbClient, device: &ControllerInfo, mode: &ModeInfo,
    native_brightness: u32, hex: &str, software_brightness: u8) -> Result<(),String> {
    let target = color::parse_hex(hex).ok_or_else(|| "颜色值无效".to_string())?;
    let raw = color::encode_hex(device,hex,software_brightness);
    let count = match mode.color_mode {
        COLOR_MODE_MODE_SPECIFIC => mode.colors_min.max(1) as usize,
        COLOR_MODE_PER_LED if !device.colors.is_empty() => device.colors.len(),
        _ => return Err("设备的当前模式不支持设置颜色".into()),
    };
    let colors = vec![raw;count];
    let mode_colors = if mode.color_mode == COLOR_MODE_MODE_SPECIFIC { colors.as_slice() } else { &[] };
    require_ack(client.send_update_mode(device.id,mode,native_brightness,mode_colors),"设备未接受灯效")?;
    if mode.color_mode == COLOR_MODE_PER_LED {
        thread::sleep(Duration::from_millis(35));
        require_ack(client.send_update_leds(device.id,&colors),"设备未接受颜色")?;
    }
    color::remember(device,mode,colors,vec![Some(target);count],software_brightness);
    Ok(())
}

// Interpolate target RGB, then run each LED through the existing calibrated encoder.
// This is computed once per selection; the device holds the resulting static frame.
fn gradient_targets(stops: &[&str], count: usize) -> Result<Vec<u32>, String> {
    if stops.len() < 2 || count < 2 { return Err("渐变需要至少两个颜色和两颗灯珠".into()); }
    let stops: Vec<u32> = stops.iter().map(|hex| color::parse_hex(hex)
        .ok_or_else(|| "渐变颜色值无效".to_string())).collect::<Result<_, _>>()?;
    Ok((0..count).map(|index| {
        let position = index as f64 * (stops.len() - 1) as f64 / (count - 1) as f64;
        let left = (position.floor() as usize).min(stops.len() - 2);
        let t = position - left as f64;
        [0, 8, 16].iter().fold(0, |rgb, shift| {
            let a = ((stops[left] >> shift) & 255) as f64;
            let b = ((stops[left + 1] >> shift) & 255) as f64;
            rgb | (((a + (b - a) * t).round() as u32) << shift)
        })
    }).collect())
}

fn write_gradient_mode(client: &mut OpenRgbClient, device: &ControllerInfo, mode: &ModeInfo,
    native_brightness: u32, stops: &[&str], software_brightness: u8) -> Result<(), String> {
    if mode.color_mode != COLOR_MODE_PER_LED { return Err("设备不支持逐灯渐变".into()); }
    let targets = gradient_targets(stops, device.colors.len())?;
    let encoder = color::encoder(device);
    let raw: Vec<_> = targets.iter().map(|target| encoder.encode(*target, software_brightness)).collect();
    require_ack(client.send_update_mode(device.id, mode, native_brightness, &[]), "设备未接受灯效")?;
    thread::sleep(Duration::from_millis(35));
    require_ack(client.send_update_leds(device.id, &raw), "设备未接受渐变颜色")?;
    color::remember(device, mode, raw, targets.into_iter().map(Some).collect(), software_brightness);
    Ok(())
}

fn apply_builtin_scene(client: &mut OpenRgbClient, controller: &ControllerInfo, preset_id: &str) -> Result<(), String> {
    let is_ram = is_ram_controller(controller);
    let is_board = is_board_controller(controller) && !is_ram;
    if !is_ram && !is_board {
        return Err("此设备尚未适配该场景，已保持原样".into());
    }
    match preset_id {
        "wave_rainbow" | "prism_wave" => {
            let mode_name = if is_ram { "Rainbow" } else if preset_id == "wave_rainbow" { "Wave 1" } else { "Wave 2" };
            let mode = preset_mode(controller, mode_name)?;
            let mut selected = mode.clone();
            if is_ram && (selected.flags & MODE_FLAG_HAS_SPEED) != 0 {
                let speed = if preset_id == "wave_rainbow" { 2 } else { 1 };
                selected.speed = speed.clamp(selected.speed_min.min(selected.speed_max), selected.speed_min.max(selected.speed_max));
            }
            if is_ram && (selected.flags & MODE_FLAG_HAS_DIRECTION_LR) != 0 {
                selected.direction = 1;
            }
            ensure_exit_entire_device(client, controller, selected.flags)?;
            let brightness = if is_ram { 0 } else { selected.brightness_max };
            require_ack(client.send_update_mode(controller.id, &selected, brightness, &[]), "设备未接受灯效")
        }
        _ if scene_palette(preset_id).is_some() && !is_breathing_scene(preset_id) => {
            let palette = scene_palette(preset_id).ok_or_else(|| "未找到场景配色".to_string())?;
            let hex = if is_ram { palette.ram_color } else { palette.board_color };
            let board_pct = palette.board_brightness_pct;
            let ram_dim = palette.ram_brightness_pct;
            let mode = preset_mode(controller, "Static")?;
            let gradient = if is_ram { scene_ram_gradient(preset_id) } else { &[] };
            if !gradient.is_empty() && (mode.color_mode != COLOR_MODE_PER_LED || controller.colors.len() < 2) {
                return Err("此内存不支持逐灯渐变，已保持原样".into());
            }
            ensure_exit_entire_device(client, controller, mode.flags)?;
            let native_brightness = if (mode.flags & MODE_FLAG_HAS_BRIGHTNESS) != 0 {
                pct_to_bri(if is_ram { ram_dim } else { board_pct }, mode.brightness_min, mode.brightness_max)
            } else { mode.brightness };
            let dim = if uses_software_ram_dimming(controller,mode) { ram_dim } else { 100 };
            if gradient.is_empty() { write_target_mode(client,controller,mode,native_brightness,hex,dim) }
            else { write_gradient_mode(client,controller,mode,native_brightness,gradient,dim) }
        }
        _ if is_breathing_scene(preset_id) => {
            let mode = preset_mode(controller, "Breathing")?;
            ensure_exit_entire_device(client, controller, mode.flags)?;
            let mut selected = mode.clone();
            if (selected.flags & MODE_FLAG_HAS_SPEED) != 0 {
                let speed = if is_ram { 2 } else { 5 };
                selected.speed = speed.clamp(selected.speed_min.min(selected.speed_max), selected.speed_min.max(selected.speed_max));
            }
            let palette = scene_palette(preset_id).ok_or_else(|| "未找到场景配色".to_string())?;
            let color = if is_ram { palette.ram_color } else { palette.board_color };
            let bri = if mode.color_mode == COLOR_MODE_MODE_SPECIFIC { selected.brightness_max } else { selected.brightness };
            let (bri, dim) = if preset_id != "cyber_duo" {
                let pct = if is_ram { palette.ram_brightness_pct } else { palette.board_brightness_pct };
                let native = if (selected.flags & MODE_FLAG_HAS_BRIGHTNESS) != 0 {
                    pct_to_bri(pct, selected.brightness_min, selected.brightness_max)
                } else { selected.brightness };
                (native, if uses_software_ram_dimming(controller, &selected) { pct } else { 100 })
            } else { (bri, 100) };
            write_target_mode(client,controller,&selected,bri,color,dim)
        }
        _ => Err("未找到该场景".into()),
    }
}

#[tauri::command(async)]
pub fn apply_mode(req: ApplyModeRequest) -> Result<StudioStateDto, String> {
    if let Some(value) = crate::service::call("apply_mode", serde_json::json!({"req":req})) { return value; }
    if let Some(hex) = &req.color_hex {
        let clean = hex.strip_prefix('#').unwrap_or(hex);
        if clean.len() != 6 || !clean.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("请输入有效的六位颜色值".into());
        }
    }
    sync::cancel_startup_restore();
    let prefs = sync::load_prefs();
    let mut ram_dim_updates = Vec::new();

    let mut results = sync::with_sdk_gate(|client| {
        let live = client.get_controllers()?;
        if req.record_undo.unwrap_or(false) {
            sync::push_undo_snapshot(&live, lighting_signature(&live, &prefs));
        }
        let mut results = Vec::with_capacity(req.device_ids.len());
        for dev_id in &req.device_ids {
            let Some(ctrl) = live.iter().find(|c| c.id == *dev_id) else {
                results.push(DeviceActionResult { device_id: Some(*dev_id), device_name: format!("设备 {dev_id}"), applied: false, detail: "设备未连接".into() });
                continue;
            };
            let target_mode = if let Some(ref mname) = req.mode_name {
                ctrl.modes
                    .iter()
                    .find(|m| m.name.eq_ignore_ascii_case(mname.trim()))
            } else if let Some(idx) = req.mode_index {
                ctrl.modes.iter().find(|m| m.index == idx)
            } else {
                ctrl.modes.iter().find(|m| m.index == ctrl.active_mode)
            };
            let Some(m) = target_mode else {
                results.push(DeviceActionResult { device_id: Some(ctrl.id), device_name: ctrl.name.clone(), applied: false, detail: "设备不支持所选灯效".into() });
                continue;
            };

            let is_ram = is_ram_controller(ctrl);
            let unsupported = if req.speed_pct.is_some() && (m.flags & MODE_FLAG_HAS_SPEED) == 0 {
                Some("当前灯效不支持调节速度")
            } else if req.direction.is_some() && (m.flags & MODE_FLAG_HAS_DIRECTION_LR) == 0 {
                Some("当前灯效不支持调节方向")
            } else if req.brightness_pct.is_some() && (m.flags & MODE_FLAG_HAS_BRIGHTNESS) == 0 && !(is_ram && m.color_mode == COLOR_MODE_PER_LED) {
                Some("当前灯效不支持调节亮度")
            } else if req.color_hex.is_some() && m.color_mode != COLOR_MODE_MODE_SPECIFIC && m.color_mode != COLOR_MODE_PER_LED {
                Some("当前灯效不支持自定义颜色")
            } else if req.zone_index.is_some_and(|index| ctrl.zones.get(index).is_none()) {
                Some("所选灯区不存在")
            } else {
                None
            };
            if let Some(detail) = unsupported {
                results.push(DeviceActionResult { device_id: Some(ctrl.id), device_name: ctrl.name.clone(), applied: false, detail: detail.into() });
                continue;
            }
            sync::cancel_startup_restore();
            if let Err(detail) = ensure_exit_entire_device(client, ctrl, m.flags) {
                results.push(DeviceActionResult { device_id: Some(ctrl.id), device_name: ctrl.name.clone(), applied: false, detail });
                continue;
            }

            let is_off_mode = m.name.trim().eq_ignore_ascii_case("Off");
            let mut clone = m.clone();
            if let Some(sp) = req.speed_pct {
                if (m.flags & MODE_FLAG_HAS_SPEED) != 0 {
                    clone.speed = pct_to_speed(sp, m.speed_min, m.speed_max);
                }
            }
            if let Some(dir) = req.direction {
                if (m.flags & MODE_FLAG_HAS_DIRECTION_LR) != 0 {
                    clone.direction = dir;
                }
            }

            let bri = if (m.flags & MODE_FLAG_HAS_BRIGHTNESS) != 0 {
                match req.brightness_pct {
                    Some(bp) => pct_to_bri(bp, m.brightness_min, m.brightness_max),
                    None => {
                        // Guard against TurnOff having left Static brightness at 0
                        if !is_off_mode && m.brightness == 0 && m.brightness_max > 0 {
                            m.brightness_max
                        } else {
                            m.brightness
                        }
                    }
                }
            } else {
                m.brightness
            };

            let current_intent = color::current(ctrl);
            let previous_dim = current_intent.as_ref().map(|v| v.software_brightness)
                .unwrap_or_else(|| prefs.ram_dim.get(&ctrl.id).copied().unwrap_or(100));
            let dim_pct = if is_ram { req.brightness_pct.unwrap_or(previous_dim).clamp(5,100) } else { 100 };
            let software_dimmed = uses_software_ram_dimming(ctrl,m);
            let led_dim_pct = if software_dimmed { dim_pct } else { 100 };
            let preserving = req.preserve_current_color.unwrap_or(false)
                && req.color_hex.is_none() && req.zone_index.is_none();
            // Unknown old/external bytes must be copied, never decoded and re-encoded.
            let preserved_target = if preserving && current_intent.as_ref().is_some_and(|v| v.targets.iter().all(Option::is_some)) {
                uniform_current_color(ctrl,&prefs).and_then(|hex| color::parse_hex(&hex))
            } else { None };
            let current_mode = ctrl.modes.iter().find(|v| v.index == ctrl.active_mode);
            let current_raw = current_mode.map(|v| match v.color_mode {
                COLOR_MODE_MODE_SPECIFIC => v.colors.as_slice(),
                COLOR_MODE_PER_LED => ctrl.colors.as_slice(),
                _ => &[],
            }).unwrap_or(&[]);
            let preserved_raw = if preserving && preserved_target.is_none() && current_intent.as_ref().is_none_or(|v| v.targets.iter().all(Option::is_none)) {
                current_raw.first().copied().filter(|first| *first != 0 && current_raw.iter().all(|v| v==first))
            } else { None };
            let target = req.color_hex.as_deref().and_then(color::parse_hex).or(preserved_target);
            let output = color::encoder(ctrl);
            let mut mode_targets = Vec::new();
            let mcols = if m.color_mode == COLOR_MODE_MODE_SPECIFIC {
                let count = m.colors_min.max(1) as usize;
                if let Some(target) = target {
                    mode_targets = vec![Some(target);count];
                    vec![output.encode(target,100);count]
                } else if let Some(raw) = preserved_raw {
                    mode_targets = vec![None;count];
                    vec![raw;count]
                } else if !m.colors.is_empty() && m.colors.iter().any(|v| *v & 0x00ff_ffff != 0) {
                    mode_targets = current_intent.as_ref().filter(|v| v.color_mode == COLOR_MODE_MODE_SPECIFIC && v.mode_name==m.name)
                        .map(|v| v.targets.clone()).unwrap_or_else(|| vec![None;m.colors.len()]);
                    m.colors.clone()
                } else {
                    let fallback = color::parse_hex("#38BDF8").unwrap();
                    mode_targets = vec![Some(fallback);count];
                    vec![output.encode(fallback,100);count]
                }
            } else { Vec::new() };
            let mode_result = require_ack(client.send_update_mode(ctrl.id,&clone,bri,&mcols),"设备未接受灯效");
            let mode_ok = mode_result.is_ok();
            let mut led_ok = true;
            let mut detail = mode_result.err().unwrap_or_default();
            if mode_ok && m.color_mode == COLOR_MODE_MODE_SPECIFIC {
                color::remember(ctrl,m,mcols,mode_targets,100);
            }
            if mode_ok && m.color_mode == COLOR_MODE_PER_LED && !ctrl.colors.is_empty() {
                let mut leds = ctrl.colors.clone();
                let mut targets = current_intent.as_ref().filter(|v| v.color_mode == COLOR_MODE_PER_LED)
                    .map(|v| v.targets.clone()).unwrap_or_else(|| vec![None;leds.len()]);
                let range = req.zone_index.and_then(|index| ctrl.zones.get(index))
                    .map(|z| z.start_led..(z.start_led+z.leds_count as usize).min(leds.len()))
                    .unwrap_or(0..leds.len());
                let all_black = leds.iter().all(|v| *v & 0x00ff_ffff == 0);
                let mut changed = false;
                if let Some(target) = target {
                    if range.start < range.end {
                        leds[range.clone()].fill(output.encode(target,led_dim_pct));
                        targets[range.clone()].fill(Some(target));
                        changed = true;
                    }
                } else if software_dimmed && req.brightness_pct.is_some() && (!all_black || targets.iter().any(Option::is_some)) {
                    // Recompute known targets at full LUT precision. Never rescale a
                    // quantized calibrated output: repeated dimming must not drift.
                    for i in 0..leds.len() {
                        leds[i] = if let Some(target) = targets[i] { output.encode(target,dim_pct) }
                            else { rescale_led_color(leds[i],previous_dim,dim_pct) };
                    }
                    changed = true;
                } else if let Some(raw) = preserved_raw {
                    leds.fill(raw); targets.fill(None); changed = true;
                } else if all_black && req.zone_index.is_none() {
                    let fallback = color::parse_hex("#38BDF8").unwrap();
                    leds.fill(output.encode(fallback,led_dim_pct)); targets.fill(Some(fallback)); changed=true;
                }
                if changed {
                    thread::sleep(Duration::from_millis(if ctrl.zones.len()>1 {65} else {30}));
                    let result = require_ack(client.send_update_leds(ctrl.id,&leds),"设备未接受颜色或亮度");
                    led_ok = result.is_ok();
                    if let Err(error) = result { detail=error; }
                }
                if led_ok { color::remember(ctrl,m,leds,targets,led_dim_pct); }
            }

            sync::log_info(&format!(
                "ApplyMode: [{}] {} -> {} bri={} cm={} modeOk={} ledOk={}",
                ctrl.id, ctrl.name, clone.name, bri, clone.color_mode, mode_ok, led_ok
            ));
            if mode_ok && led_ok && is_ram && req.brightness_pct.is_some() {
                ram_dim_updates.push((ctrl.id, dim_pct));
            }
            results.push(DeviceActionResult { device_id: Some(ctrl.id), device_name: ctrl.name.clone(), applied: mode_ok && led_ok, detail });
            thread::sleep(Duration::from_millis(15));
        }
        record_successful_action(client, &mut results);
        Ok(results)
    })?;

    if !ram_dim_updates.is_empty() {
        if let Err(error) = sync::update_prefs(|current| {
            for (id, value) in ram_dim_updates { current.ram_dim.insert(id, value); }
            Ok(())
        }) {
            results.push(DeviceActionResult { device_id: None, device_name: "软件设置".into(), applied: false, detail: format!("保存设置失败: {error}") });
        }
    }
    Ok(reported_state("mode", results))
}

#[tauri::command(async)]
pub fn apply_preset(preset_id: String) -> Result<StudioStateDto, String> {
    if let Some(value) = crate::service::call("apply_preset", serde_json::json!({"presetId":preset_id})) { return value; }
    sync::cancel_startup_restore();
    let prefs = sync::load_prefs();

    if preset_id == "all_off" {
        let outcomes = sync::turn_off_lights_detailed(true)?.unwrap_or_default();
        if outcomes.iter().any(|outcome| outcome.applied) { sync::cancel_startup_restore(); }
        return Ok(reported_outcomes("off", outcomes));
    }

    if let Some(custom) = prefs.custom_presets.iter().find(|p| p.id == preset_id) {
        let results = sync::with_sdk_gate(|client| {
            let live = client.get_controllers()?;
            if !live.is_empty() { sync::cancel_startup_restore(); }
            sync::push_undo_snapshot(&live, lighting_signature(&live, &prefs));
            let mut results: Vec<DeviceActionResult> = sync::apply_saved_scene(client, &live, &custom.controllers).into_iter().map(|outcome| DeviceActionResult {
            device_id: outcome.device_id,
            device_name: outcome.device_name,
            applied: outcome.applied,
            detail: outcome.detail,
            }).collect();
            record_successful_action(client, &mut results);
            Ok(results)
        })?;
        return Ok(reported_state("scene", results));
    }

    if !["wave_rainbow", "prism_wave"].contains(&preset_id.as_str()) && scene_palette(&preset_id).is_none() {
        return Err("未找到该场景".into());
    }

    let (mut results, dim_updates) = sync::with_sdk_gate(|client| {
        let live = client.get_controllers()?;
        if live.is_empty() {
            return Err("没有检测到可控制的灯光设备".into());
        }
        sync::cancel_startup_restore();
        sync::push_undo_snapshot(&live, lighting_signature(&live, &prefs));
        let mut results = Vec::with_capacity(live.len());
        let mut dim_updates = Vec::new();
        for c in &live {
            let outcome = apply_builtin_scene(client, c, &preset_id);
            if outcome.is_ok() && is_ram_controller(c) {
                let mode_name = if is_breathing_scene(&preset_id) { "Breathing" } else { "Static" };
                if c.modes.iter().any(|mode| mode.name.eq_ignore_ascii_case(mode_name) && mode.color_mode == COLOR_MODE_PER_LED) {
                    let dim = scene_palette(&preset_id).map(|palette| palette.ram_brightness_pct);
                    if let Some(dim) = dim { dim_updates.push((c.id, dim)); }
                }
            }
            results.push(DeviceActionResult {
                device_id: Some(c.id),
                device_name: c.name.clone(),
                applied: outcome.is_ok(),
                detail: outcome.err().unwrap_or_default(),
            });
            thread::sleep(Duration::from_millis(20));
        }
        sync::log_info(&format!("ApplyPreset: {preset_id}"));
        record_successful_action(client, &mut results);
        Ok((results, dim_updates))
    })?;

    if !dim_updates.is_empty() {
        if let Err(error) = sync::update_prefs(|prefs| {
            for (id, dim) in dim_updates { prefs.ram_dim.insert(id, dim); }
            Ok(())
        }) {
            results.push(DeviceActionResult { device_id: None, device_name: "软件设置".into(), applied: false, detail: format!("保存亮度设置失败: {error}") });
        }
    }

    Ok(reported_state("scene", results))
}

#[tauri::command(async)]
pub fn save_custom_preset(name: String) -> Result<StudioStateDto, String> {
    if let Some(value) = crate::service::call("save_custom_preset", serde_json::json!({"name":name})) { return value; }
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("预设名称不能为空".into());
    }
    if trimmed.chars().count() > 20 {
        return Err("场景名称不能超过 20 个字".into());
    }
    let captured: Vec<SavedControllerState> = sync::with_sdk_gate(|client| {
        let live = client.get_controllers()?;
        if live.is_empty() { return Err("没有检测到可保存的灯光设备".into()); }
        Ok(live.iter().map(sync::capture_state).collect())
    })?;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    sync::update_prefs(|prefs| {
        let mut id = format!("custom_{ts}");
        let mut suffix = 1;
        while prefs.custom_presets.iter().any(|preset| preset.id == id) {
            id = format!("custom_{ts}_{suffix}");
            suffix += 1;
        }
        prefs.custom_presets.push(CustomPreset {
            id,
            name: trimmed.to_string(),
            controllers: captured,
        });
        Ok(())
    })?;
    Ok(build_studio_state())
}

#[tauri::command(async)]
pub fn delete_custom_preset(id: String) -> Result<StudioStateDto, String> {
    if let Some(value) = crate::service::call("delete_custom_preset", serde_json::json!({"id":id})) { return value; }
    sync::update_prefs(|prefs| {
        let before = prefs.custom_presets.len();
        prefs.custom_presets.retain(|p| p.id != id);
        if before == prefs.custom_presets.len() { return Err("未找到该场景".into()); }
        Ok(())
    })?;
    Ok(build_studio_state())
}

#[tauri::command(async)]
pub fn rename_custom_preset(id: String, name: String) -> Result<StudioStateDto, String> {
    if let Some(value) = crate::service::call("rename_custom_preset", serde_json::json!({"id":id,"name":name})) { return value; }
    let trimmed = name.trim();
    if trimmed.is_empty() { return Err("场景名称不能为空".into()); }
    if trimmed.chars().count() > 20 { return Err("场景名称不能超过 20 个字".into()); }
    sync::update_prefs(|prefs| {
        let preset = prefs.custom_presets.iter_mut().find(|p| p.id == id).ok_or_else(|| "未找到该场景".to_string())?;
        preset.name = trimmed.to_string();
        Ok(())
    })?;
    Ok(build_studio_state())
}

#[tauri::command(async)]
pub fn update_custom_preset(id: String) -> Result<StudioStateDto, String> {
    if let Some(value) = crate::service::call("update_custom_preset", serde_json::json!({"id":id})) { return value; }
    let captured: Vec<SavedControllerState> = sync::with_sdk_gate(|client| {
        let live = client.get_controllers()?;
        if live.is_empty() { return Err("没有检测到可保存的灯光设备".into()); }
        Ok(live.iter().map(sync::capture_state).collect())
    })?;
    sync::update_prefs(|prefs| {
        let preset = prefs.custom_presets.iter_mut().find(|p| p.id == id).ok_or_else(|| "未找到该场景".to_string())?;
        preset.controllers = captured;
        Ok(())
    })?;
    Ok(build_studio_state())
}

#[tauri::command(async)]
pub fn blink_identify(device_id: u32, zone_index: Option<usize>) -> Result<(), String> {
    if let Some(value) = crate::service::call("blink_identify", serde_json::json!({"deviceId":device_id,"zoneIndex":zone_index})) { return value; }
    sync::blink_identify(device_id, zone_index)
}

#[tauri::command(async)]
pub fn blink_identify_group(device_ids: Vec<u32>) -> Result<(), String> {
    if let Some(value) = crate::service::call("blink_identify_group", serde_json::json!({"deviceIds":device_ids})) { return value; }
    sync::blink_identify_group(&device_ids)
}

#[tauri::command(async)]
pub fn update_prefs(
    ram_sync: Option<bool>,
    case_sync: Option<bool>,
    appearance: Option<String>,
    preview_motion: Option<bool>,
    zone_key: Option<String>,
    zone_alias: Option<String>,
    zone_hidden: Option<bool>,
) -> Result<StudioStateDto, String> {
    if let Some(value) = crate::service::call("update_prefs", serde_json::json!({"ramSync":ram_sync,"caseSync":case_sync,"appearance":appearance,"previewMotion":preview_motion,"zoneKey":zone_key,"zoneAlias":zone_alias,"zoneHidden":zone_hidden})) {return value;}
    if appearance.as_deref().is_some_and(|value| !["system", "light", "dark"].contains(&value)) {
        return Err("不支持的外观设置".into());
    }
    sync::update_prefs(|prefs| {
        if let Some(rs) = ram_sync { prefs.ram_sync = rs; }
        if let Some(cs) = case_sync { prefs.case_sync = cs; }
        if let Some(value) = appearance { prefs.appearance = value; }
        if let Some(value) = preview_motion { prefs.preview_motion = value; }
        if let Some(key) = zone_key {
            if let Some(alias) = zone_alias {
                if alias.trim().is_empty() {
                    prefs.zone_aliases.remove(&key);
                } else {
                    prefs.zone_aliases.insert(key.clone(), alias.trim().to_string());
                }
            }
            if let Some(hide) = zone_hidden {
                if hide {
                    if !prefs.hidden_zones.contains(&key) { prefs.hidden_zones.push(key); }
                } else {
                    prefs.hidden_zones.retain(|k| k != &key);
                }
            }
        }
        Ok(())
    })?;
    Ok(build_studio_state())
}

#[tauri::command(async)]
pub fn toggle_sync_paused(app: tauri::AppHandle, paused: bool) -> Result<StudioStateDto, String> {
    if let Some(value) = crate::service::call("toggle_sync_paused", serde_json::json!({"paused":paused})) { return value; }
    use tauri::Emitter;
    sync::set_sync_paused(paused)?;
    sync::log_info(&format!("Paused={paused}"));
    let _ = app.emit("sync-pause-changed", ());
    if !paused { crate::power::request_reconcile(); }
    Ok(build_studio_state())
}

#[tauri::command(async)]
pub fn turn_off_now() -> Result<StudioStateDto, String> {
    if let Some(value) = crate::service::call("turn_off_now", serde_json::Value::Null) { return value; }
    sync::cancel_startup_restore();
    let outcomes = sync::turn_off_lights_detailed(true)?.unwrap_or_default();
    if outcomes.iter().any(|outcome| outcome.applied) { sync::cancel_startup_restore(); }
    Ok(reported_outcomes("off", outcomes))
}

#[tauri::command(async)]
pub fn restore_now() -> Result<StudioStateDto, String> {
    if let Some(value) = crate::service::call("restore_now", serde_json::Value::Null) { return value; }
    sync::cancel_startup_restore();
    let outcomes = sync::restore_lights_detailed(true)?.unwrap_or_default();
    if outcomes.iter().any(|outcome| outcome.applied) { sync::cancel_startup_restore(); }
    Ok(reported_outcomes("restore", outcomes))
}

#[tauri::command(async)]
pub fn undo_last() -> Result<StudioStateDto, String> {
    if let Some(value) = crate::service::call("undo_last", serde_json::Value::Null) { return value; }
    sync::cancel_startup_restore();
    let outcomes = sync::undo_last_change_detailed()?;
    if outcomes.iter().any(|outcome| outcome.applied) { sync::cancel_startup_restore(); }
    Ok(reported_outcomes("undo", outcomes))
}

#[tauri::command]
pub fn close_main_window(app: tauri::AppHandle) {
    use tauri::Manager;
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.close();
    }
}

#[tauri::command]
pub fn drag_main_window(app: tauri::AppHandle) {
    use tauri::Manager;
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.start_dragging();
    }
}

#[tauri::command(async)]
pub fn restart_lighting_service() -> Result<(), String> {
    crate::service::restart_driver()
}

#[tauri::command(async)]
pub fn open_log_file() -> Result<(), String> {
    let lp = sync::log_path();
    let target = lp.to_string_lossy().into_owned();
    Command::new("cmd")
        .args(["/C", "start", "", &target])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_sdk(statuses: Vec<u32>) -> (OpenRgbClient, std::thread::JoinHandle<Vec<(u32, Vec<u8>)>>) {
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            let mut packets = Vec::new();
            for status in statuses {
                let mut header = [0u8; 16];
                stream.read_exact(&mut header).unwrap();
                assert_eq!(&header[..4], b"ORGB");
                let packet_id = u32::from_le_bytes(header[8..12].try_into().unwrap());
                let size = u32::from_le_bytes(header[12..16].try_into().unwrap()) as usize;
                let mut payload = vec![0u8; size];
                stream.read_exact(&mut payload).unwrap();
                packets.push((packet_id, payload));
                let mut ack = Vec::new();
                ack.extend_from_slice(b"ORGB");
                ack.extend_from_slice(&0u32.to_le_bytes());
                ack.extend_from_slice(&10u32.to_le_bytes());
                ack.extend_from_slice(&8u32.to_le_bytes());
                ack.extend_from_slice(&packet_id.to_le_bytes());
                ack.extend_from_slice(&status.to_le_bytes());
                stream.write_all(&ack).unwrap();
            }
            packets
        });
        let stream = TcpStream::connect(address).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        (OpenRgbClient::from_test_stream(stream), server)
    }

    fn fixture_mode(index: i32, name: &str, flags: u32, color_mode: u32) -> ModeInfo {
        ModeInfo { index, name: name.into(), flags, speed_min: 0, speed_max: 5,
            brightness_min: 0, brightness_max: 255, colors_min: 1, colors_max: 8,
            speed: 2, brightness: 100, direction: 0, color_mode, colors: vec![] }
    }

    fn fixture_controller(device_type: i32, modes: Vec<ModeInfo>) -> ControllerInfo {
        ControllerInfo { id: 7, device_type, name: if device_type == 1 { "ENE DRAM" } else { "Board" }.into(),
            vendor: String::new(), description: String::new(), version: String::new(), serial: String::new(),
            location: String::new(), active_mode: 0, modes, zones: vec![], colors: vec![0; 8] }
    }

    #[test]
    fn color_roundtrip_and_order() {
        assert_eq!(sync::hex_to_orgb("#0088FF", 100), 0x00FF_8800);
        assert_eq!(sync::orgb_to_hex(0x00FF_8800), "#0088FF");
        assert_eq!(sync::hex_to_orgb("#FF0000", 50), 0x0000_0080);
    }

    #[test]
    fn speed_slider_inversion_respects_reversed_ranges() {
        assert_eq!(pct_to_speed(0, 4, 0), 4);
        assert_eq!(pct_to_speed(100, 4, 0), 0);
        assert_eq!(pct_to_speed(50, 4, 0), 2);
        assert_eq!(speed_to_pct(4, 4, 0), 0);
        assert_eq!(speed_to_pct(0, 4, 0), 100);
    }

    #[test]
    fn ram_brightness_round_trip_preserves_each_led_color() {
        let colors = [0x0040_80ff, 0x0000_ff00, 0x00ff_0000];
        let dimmed: Vec<u32> = colors.iter().map(|&color| rescale_led_color(color, 100, 50)).collect();
        assert_eq!(dimmed, vec![0x0020_4080, 0x0000_8000, 0x0080_0000]);
        let brightened: Vec<u32> = dimmed.iter().map(|&color| rescale_led_color(color, 50, 100)).collect();
        assert_eq!(brightened, colors);
    }

    #[test]
    fn software_dimming_is_not_applied_to_native_brightness() {
        let ram = fixture_controller(1, vec![fixture_mode(0, "Static", 0, COLOR_MODE_PER_LED)]);
        assert!(uses_software_ram_dimming(&ram, &ram.modes[0]));
        let mut native = ram.modes[0].clone();
        native.flags |= MODE_FLAG_HAS_BRIGHTNESS;
        assert!(!uses_software_ram_dimming(&ram, &native));
        let board = fixture_controller(0, vec![fixture_mode(0, "Direct", 0, COLOR_MODE_PER_LED)]);
        assert!(!uses_software_ram_dimming(&board, &board.modes[0]));
    }

    #[test]
    fn ram_color_readback_undoes_only_software_brightness() {
        let target = "#C86432";
        let raw = sync::hex_to_orgb(target, 50);
        let mut ram = fixture_controller(1, vec![fixture_mode(0, "Static", 0, COLOR_MODE_PER_LED)]);
        ram.colors.fill(raw);
        let mut prefs = StudioPrefs::default();
        prefs.ram_dim.insert(ram.id, 50);
        let shown = enrich_controller(&ram, 0, &prefs);
        assert_eq!(shown.modes[0].color_hex, target);
        assert_eq!(shown.modes[0].brightness_pct, 50);
        assert_eq!(ram.colors, vec![raw; 8], "readback must never change raw saved colors");

        ram.modes[0].flags |= MODE_FLAG_HAS_BRIGHTNESS;
        let native = enrich_controller(&ram, 0, &prefs);
        assert_eq!(native.modes[0].color_hex, sync::orgb_to_hex(raw), "native brightness must not be reversed");
        let mut board = fixture_controller(0, vec![fixture_mode(0, "Static", 0, COLOR_MODE_PER_LED)]);
        board.colors.fill(raw);
        let board_view = enrich_controller(&board, 0, &prefs);
        assert_eq!(board_view.modes[0].color_hex, sync::orgb_to_hex(raw), "other devices must keep raw readback");
    }

    #[test]
    fn mode_switch_keeps_each_device_color_without_flattening_mixed_leds() {
        let mut prefs = StudioPrefs::default();
        let mut board_mode = fixture_mode(0, "Static", MODE_FLAG_HAS_BRIGHTNESS, COLOR_MODE_MODE_SPECIFIC);
        board_mode.colors = vec![sync::hex_to_orgb("#FFAE82", 100)];
        let mut board = fixture_controller(0, vec![board_mode]);
        assert_eq!(uniform_current_color(&board, &prefs).as_deref(), Some("#FFAE82"));

        let mut ram = fixture_controller(1, vec![fixture_mode(0, "Static", 0, COLOR_MODE_PER_LED)]);
        ram.colors.fill(sync::hex_to_orgb("#C86432", 50));
        prefs.ram_dim.insert(ram.id, 50);
        assert_eq!(uniform_current_color(&ram, &prefs).as_deref(), Some("#C86432"));

        ram.colors[1] = sync::hex_to_orgb("#0032C8", 50);
        assert_eq!(uniform_current_color(&ram, &prefs), None, "per-LED differences must not be flattened");
        board.modes[0].color_mode = 0;
        assert_eq!(uniform_current_color(&board, &prefs), None, "automatic effects have no single known color");
    }

    #[test]
    fn scene_signature_tracks_observable_state_and_device_identity() {
        let mut prefs = StudioPrefs::default();
        let mut board_mode = fixture_mode(0, "Static", MODE_FLAG_HAS_BRIGHTNESS, COLOR_MODE_MODE_SPECIFIC);
        board_mode.colors = vec![sync::hex_to_orgb("#FFAE82", 100)];
        let mut board = fixture_controller(0, vec![board_mode]);
        board.id = 2;
        let mut ram = fixture_controller(1, vec![fixture_mode(0, "Static", 0, COLOR_MODE_PER_LED)]);
        ram.id = 0;
        ram.colors.fill(sync::hex_to_orgb("#C86432", 50));
        prefs.ram_dim.insert(0, 50);
        let reference = lighting_signature(&[board.clone(), ram.clone()], &prefs);
        assert_eq!(reference, lighting_signature(&[ram.clone(), board.clone()], &prefs), "device enumeration order is irrelevant");
        ram.colors[3] ^= 1;
        assert_ne!(reference, lighting_signature(&[board.clone(), ram.clone()], &prefs), "any LED change invalidates the match");
        ram.colors[3] ^= 1;
        prefs.ram_dim.insert(0, 51);
        assert_ne!(reference, lighting_signature(&[board.clone(), ram.clone()], &prefs), "software brightness affects the match");
        prefs.ram_dim.insert(0, 50);
        board.serial = "another device".into();
        assert_ne!(reference, lighting_signature(&[board, ram], &prefs), "a different physical device must not inherit the scene label");
        assert_eq!(lighting_signature(&[], &prefs), None);
    }

    #[test]
    fn scene_signature_does_not_track_unreported_dynamic_led_phase() {
        let prefs = StudioPrefs::default();
        let mut controller = fixture_controller(1, vec![fixture_mode(0, "Rainbow", MODE_FLAG_HAS_SPEED, 0)]);
        let before = lighting_signature(&[controller.clone()], &prefs);
        controller.colors.fill(0x0012_3456);
        assert_eq!(before, lighting_signature(&[controller.clone()], &prefs));
        controller.modes[0].speed += 1;
        assert_ne!(before, lighting_signature(&[controller], &prefs));
    }

    #[test]
    fn group_identify_flashes_both_and_restores_after_failure() {
        let make_ram = |id| {
            let mut ram = fixture_controller(1, vec![
                fixture_mode(0, "Static", 0, COLOR_MODE_PER_LED),
                fixture_mode(1, "Direct", 0, COLOR_MODE_PER_LED),
                fixture_mode(2, "Off", 0, 0),
            ]);
            ram.id = id;
            ram.colors = vec![0x0012_3456; 8];
            ram
        };
        let controllers = vec![make_ram(0), make_ram(1)];
        let (mut client, server) = mock_sdk(vec![0; 16]);
        sync::blink_group_with_client(&mut client, &controllers, &[0, 1]).unwrap();
        let packets = server.join().unwrap();
        assert_eq!(packets.iter().map(|packet| packet.0).collect::<Vec<_>>(),
            vec![1101, 1050, 1101, 1050, 1101, 1101, 1101, 1050, 1101, 1050, 1101, 1101, 1101, 1050, 1101, 1050]);

        // The second LED write is rejected. Both devices must still be restored.
        let (mut client, server) = mock_sdk(vec![0, 0, 0, 1, 0, 0, 0, 0]);
        let error = sync::blink_group_with_client(&mut client, &controllers, &[0, 1]).unwrap_err();
        assert!(error.contains("已尝试恢复原灯效"));
        let packets = server.join().unwrap();
        assert_eq!(packets.iter().map(|packet| packet.0).collect::<Vec<_>>(),
            vec![1101, 1050, 1101, 1050, 1101, 1050, 1101, 1050]);
    }

    #[test]
    fn scene_sends_real_per_led_payload_and_reports_rejected_led_write() {
        let ram = fixture_controller(1, vec![fixture_mode(0, "Static", 0, COLOR_MODE_PER_LED)]);
        let (mut client, server) = mock_sdk(vec![0, 0]);
        apply_builtin_scene(&mut client, &ram, "moonlight").unwrap();
        let packets = server.join().unwrap();
        assert_eq!(packets.iter().map(|packet| packet.0).collect::<Vec<_>>(), vec![1101, 1050]);
        let payload = &packets[1].1;
        assert_eq!(u16::from_le_bytes(payload[4..6].try_into().unwrap()), 8);
        assert_eq!(u32::from_le_bytes(payload[6..10].try_into().unwrap()), color::parse_hex("#7B8DB3").unwrap());

        let (mut client, server) = mock_sdk(vec![0, 1]);
        assert!(apply_builtin_scene(&mut client, &ram, "moonlight").is_err());
        assert_eq!(server.join().unwrap().len(), 2);
    }

    #[test]
    fn new_scene_palettes_are_unique_and_shared_with_picker() {
        let palettes = scene_palettes();
        let ids: std::collections::HashSet<_> = palettes.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids.len(), palettes.len());
        for id in ["celadon", "sakura", "sand", "aurora", "bamboo", "glacier", "iris", "terracotta", "crimson_moon", "tide", "firefly", "starlit"] {
            let palette = scene_palette(id).expect("new scene palette");
            let shown = palettes.iter().find(|p| p.id == id).expect("picker palette");
            assert_eq!(shown.board_color, palette.board_color);
            assert_eq!(shown.ram_color, palette.ram_color);
            assert!((1..=100).contains(&palette.board_brightness_pct));
            assert!((1..=100).contains(&palette.ram_brightness_pct));
        }
    }

    fn mode_payload_brightness(packet: &[u8]) -> u32 {
        let name_len = u16::from_le_bytes(packet[8..10].try_into().unwrap()) as usize;
        let offset = 10 + name_len + 8 * 4;
        u32::from_le_bytes(packet[offset..offset + 4].try_into().unwrap())
    }

    #[test]
    fn startup_restores_late_board_and_does_not_rewrite_restored_memory() {
        let mut ram = fixture_controller(1, vec![fixture_mode(0, "Static", 0, COLOR_MODE_PER_LED)]);
        ram.id = 0;
        ram.colors.fill(0x102030);
        let mut memory_snapshot = sync::capture_state(&ram);
        memory_snapshot.ram_dim_pct = None;
        let mut board = fixture_controller(0, vec![
            fixture_mode(0, "Direct", 0, COLOR_MODE_PER_LED),
            fixture_mode(1, "Static", MODE_FLAG_HAS_BRIGHTNESS, COLOR_MODE_MODE_SPECIFIC),
        ]);
        board.id = 2;
        board.active_mode = 1;
        board.modes[1].colors = vec![0x204080];
        board.modes[1].brightness = 50;
        let saved = vec![memory_snapshot, sync::capture_state(&board)];
        board.active_mode = 0;

        let (mut client, server) = mock_sdk(vec![]);
        let partial = sync::apply_startup_scene(&mut client, &[ram.clone()], &saved, || true);
        assert!(server.join().unwrap().is_empty());
        assert!(partial.iter().any(|result| result.device_id == Some(2) && !result.applied));

        // The first write is rejected while the board is coming online.
        let (mut client, server) = mock_sdk(vec![1]);
        let partial = sync::apply_startup_scene(&mut client, &[ram.clone(), board.clone()], &saved, || true);
        assert_eq!(server.join().unwrap().len(), 1);
        assert!(partial.iter().any(|result| result.device_id == Some(2) && !result.applied));

        let unrelated = fixture_controller(2, vec![]);
        let (mut client, server) = mock_sdk(vec![0]);
        let complete = sync::apply_startup_scene(&mut client, &[ram, board.clone(), unrelated], &saved, || true);
        let packets = server.join().unwrap();
        assert_eq!(complete.len(), 2);
        assert!(complete.iter().all(|result| result.applied));
        assert_eq!(packets.len(), 1);
        assert_eq!(packets[0].0, 1101);
        assert_eq!(u32::from_le_bytes(packets[0].1[packets[0].1.len() - 4..].try_into().unwrap()), 0x204080);

        let (mut client, server) = mock_sdk(vec![]);
        assert!(sync::apply_startup_scene(&mut client, &[board], &saved, || false).is_empty());
        assert!(server.join().unwrap().is_empty());
    }

    #[test]
    fn gradient_endpoints_and_transition_are_independent_of_led_count() {
        for count in [2, 8, 16, 60] {
            let targets = gradient_targets(&["#FF0000", "#00FF00", "#0000FF"], count).unwrap();
            assert_eq!(targets.len(), count);
            assert_eq!(targets[0], color::parse_hex("#FF0000").unwrap());
            assert_eq!(*targets.last().unwrap(), color::parse_hex("#0000FF").unwrap());
        }
        assert_eq!(gradient_targets(&["#000000", "#FFFFFF"], 3).unwrap()[1], 0x808080);
        assert!(gradient_targets(&["#FFFFFF"], 8).is_err());
        assert!(gradient_targets(&["#FFFFFF", "invalid"], 8).is_err());
        assert!(gradient_targets(&["#FFFFFF", "#000000"], 1).is_err());
    }

    #[test]
    fn gradient_scenes_write_calibrated_leds_once_and_restore_exactly() {
        for id in ["peach_cloud", "deep_sea", "rose_nebula", "jade_stream", "autumn_glow", "rain_neon", "opal", "mountain_haze"] {
            let palette = scene_palette(id).unwrap();
            let mut ram = fixture_controller(1, vec![fixture_mode(0, "Static", 0, COLOR_MODE_PER_LED)]);
            ram.location = format!("gradient-test-{id}");
            let (mut client, server) = mock_sdk(vec![0, 0]);
            apply_builtin_scene(&mut client, &ram, id).unwrap();
            let packets = server.join().unwrap();
            assert_eq!(packets.iter().map(|p| p.0).collect::<Vec<_>>(), vec![1101, 1050]);
            let raw: Vec<u32> = packets[1].1[6..].chunks_exact(4)
                .map(|b| u32::from_le_bytes(b.try_into().unwrap())).collect();
            let targets = gradient_targets(scene_ram_gradient(id), 8).unwrap();
            assert_eq!(raw, targets.iter().map(|target| color::encoder(&ram).encode(*target, palette.ram_brightness_pct)).collect::<Vec<_>>());
            assert!(std::collections::HashSet::<_>::from_iter(raw.iter()).len() > 2);
            ram.colors = raw.clone();
            let snapshot = sync::capture_state(&ram);
            assert_eq!(snapshot.led_colors, raw);
            assert_eq!(snapshot.color_intent.as_ref().unwrap().targets, targets.iter().copied().map(Some).collect::<Vec<_>>());
            let shown = enrich_controller(&ram, 0, &StudioPrefs::default());
            assert_eq!(shown.preview_colors, targets.iter().map(|target| sync::orgb_to_hex(*target)).collect::<Vec<_>>());
            let (mut client, server) = mock_sdk(vec![0, 0]);
            assert!(sync::restore_controller_from_saved(&mut client, &ram, &snapshot));
            let restored = server.join().unwrap();
            assert_eq!(&restored[1].1[6..], &packets[1].1[6..], "restore must not encode the raw snapshot twice");
            let advertised = scene_palettes().into_iter().find(|p| p.id == id).unwrap();
            assert_eq!(advertised.ram_gradient, scene_ram_gradient(id));
        }
    }

    #[test]
    fn unsupported_or_rejected_gradient_is_not_reported_as_applied() {
        let mut ram = fixture_controller(1, vec![fixture_mode(0, "Static", 0, COLOR_MODE_MODE_SPECIFIC)]);
        let (mut client, server) = mock_sdk(vec![]);
        assert!(apply_builtin_scene(&mut client, &ram, "deep_sea").unwrap_err().contains("不支持逐灯渐变"));
        drop(client);
        assert!(server.join().unwrap().is_empty());
        ram.modes[0].color_mode = COLOR_MODE_PER_LED;
        ram.location = "rejected-gradient-test".into();
        let (mut client, server) = mock_sdk(vec![0, 1]);
        assert!(apply_builtin_scene(&mut client, &ram, "deep_sea").is_err());
        drop(client);
        assert_eq!(server.join().unwrap().len(), 2);
        assert!(color::current(&ram).is_none());
    }

    #[test]
    fn new_static_scenes_use_advertised_brightness_and_software_ram_dimming() {
        for id in ["celadon", "sakura", "sand", "bamboo", "glacier", "iris", "terracotta", "crimson_moon"] {
            let palette = scene_palette(id).unwrap();
            let mut board_mode = fixture_mode(0, "Static", MODE_FLAG_HAS_BRIGHTNESS, COLOR_MODE_MODE_SPECIFIC);
            board_mode.brightness_min = 20;
            board_mode.brightness_max = 220;
            let board = fixture_controller(0, vec![board_mode]);
            let (mut client, server) = mock_sdk(vec![0]);
            apply_builtin_scene(&mut client, &board, id).unwrap();
            let packet = server.join().unwrap().pop().unwrap().1;
            assert_eq!(mode_payload_brightness(&packet),
                20 + u32::from(palette.board_brightness_pct) * 2);
            assert_eq!(u32::from_le_bytes(packet[packet.len() - 4..].try_into().unwrap()),
                color::parse_hex(palette.board_color).unwrap());

            let ram = fixture_controller(1, vec![fixture_mode(0, "Static", 0, COLOR_MODE_PER_LED)]);
            let (mut client, server) = mock_sdk(vec![0, 0]);
            apply_builtin_scene(&mut client, &ram, id).unwrap();
            let packets = server.join().unwrap();
            assert_eq!(packets.iter().map(|p| p.0).collect::<Vec<_>>(), vec![1101, 1050]);
            assert_eq!(u16::from_le_bytes(packets[1].1[4..6].try_into().unwrap()), 8);
            let expected = color::encode_hex(&ram, palette.ram_color, palette.ram_brightness_pct);
            assert_ne!(expected, color::encode_hex(&ram, palette.ram_color, 100));
            for led in packets[1].1[6..].chunks_exact(4) {
                assert_eq!(u32::from_le_bytes(led.try_into().unwrap()), expected);
            }
        }
    }

    #[test]
    fn new_breathing_scenes_use_advertised_native_and_software_brightness() {
        for id in ["aurora", "tide", "firefly", "starlit", "candlelight", "pine_wind", "moon_tide", "velvet_night"] {
            let palette = scene_palette(id).unwrap();
            let mut board_mode = fixture_mode(0, "Breathing", MODE_FLAG_HAS_BRIGHTNESS | MODE_FLAG_HAS_SPEED, COLOR_MODE_MODE_SPECIFIC);
            board_mode.brightness_min = 20;
            board_mode.brightness_max = 220;
            let board = fixture_controller(0, vec![board_mode]);
            let (mut client, server) = mock_sdk(vec![0]);
            apply_builtin_scene(&mut client, &board, id).unwrap();
            let packet = server.join().unwrap().pop().unwrap().1;
            assert_eq!(mode_payload_brightness(&packet), 20 + u32::from(palette.board_brightness_pct) * 2);

            let ram = fixture_controller(1, vec![fixture_mode(0, "Breathing", 0, COLOR_MODE_PER_LED)]);
            let (mut client, server) = mock_sdk(vec![0, 0]);
            apply_builtin_scene(&mut client, &ram, id).unwrap();
            let packets = server.join().unwrap();
            assert_eq!(u32::from_le_bytes(packets[1].1[6..10].try_into().unwrap()),
                color::encode_hex(&ram, palette.ram_color, palette.ram_brightness_pct));
        }
    }


    #[test]
    fn new_breathing_scenes_reject_missing_mode_without_writing() {
        for id in ["aurora", "tide", "firefly", "starlit", "candlelight", "pine_wind", "moon_tide", "velvet_night"] {
            let ram = fixture_controller(1, vec![fixture_mode(0, "Static", 0, COLOR_MODE_PER_LED)]);
            let (mut client, server) = mock_sdk(vec![]);
            assert!(apply_builtin_scene(&mut client, &ram, id).is_err());
            assert!(server.join().unwrap().is_empty());
        }
    }


    #[test]
    fn amber_scene_palette_matches_sdk_payloads_and_device_brightness_range() {
        let palette = scene_palette("amber_warm").expect("amber palette");
        let shown = serde_json::to_value(palette).unwrap();
        assert_eq!(shown["board_color"], "#FF861F");
        assert_eq!(shown["ram_color"], "#FF992C");

        let mut board_mode = fixture_mode(0, "Static", MODE_FLAG_HAS_BRIGHTNESS, COLOR_MODE_MODE_SPECIFIC);
        board_mode.brightness_min = 20;
        board_mode.brightness_max = 220;
        let board = fixture_controller(0, vec![board_mode]);
        let (mut client, server) = mock_sdk(vec![0]);
        apply_builtin_scene(&mut client, &board, "amber_warm").unwrap();
        let packet = server.join().unwrap().pop().unwrap().1;
        assert_eq!(u32::from_le_bytes(packet[49..53].try_into().unwrap()), 150);
        assert_eq!(u32::from_le_bytes(packet[packet.len() - 4..].try_into().unwrap()), 0x001F_86FF);

        let ram = fixture_controller(1, vec![fixture_mode(0, "Static", 0, COLOR_MODE_PER_LED)]);
        let (mut client, server) = mock_sdk(vec![0, 0]);
        apply_builtin_scene(&mut client, &ram, "amber_warm").unwrap();
        let packets = server.join().unwrap();
        assert_eq!(u32::from_le_bytes(packets[1].1[6..10].try_into().unwrap()), color::parse_hex("#BF3D05").unwrap());
    }

    #[test]
    fn calibrated_target_readback_and_raw_snapshot_restore_do_not_double_convert() {
        let mut device = fixture_controller(0,vec![fixture_mode(0,"Static",MODE_FLAG_HAS_BRIGHTNESS,COLOR_MODE_MODE_SPECIFIC)]);
        device.name="Z890 GAMING X WIFI7".into();
        device.serial="snapshot-colour-test".into();
        let raw = color::parse_hex("#FF2603").unwrap();
        let target = color::parse_hex("#FF6C1C").unwrap();
        device.modes[0].colors=vec![raw];
        color::remember(&device,&device.modes[0],vec![raw],vec![Some(target)],100);
        assert_eq!(enrich_controller(&device,0,&StudioPrefs::default()).modes[0].color_hex,"#FF6C1C");
        let snapshot=sync::capture_state(&device);
        assert!(snapshot.color_intent.is_some());
        assert_eq!(snapshot.mode_colors,vec![raw]);
        let (mut client,server)=mock_sdk(vec![0]);
        assert!(sync::restore_controller_from_saved(&mut client,&device,&snapshot));
        let packet=server.join().unwrap().pop().unwrap().1;
        assert_eq!(u32::from_le_bytes(packet[packet.len()-4..].try_into().unwrap()),raw,"snapshot bytes must bypass the encoder");
        assert_eq!(uniform_current_color(&device,&StudioPrefs::default()).as_deref(),Some("#FF6C1C"));

        let mut old=snapshot.clone();old.color_intent=None;
        let (mut client,server)=mock_sdk(vec![0]);
        assert!(sync::restore_controller_from_saved(&mut client,&device,&old));
        assert_eq!(server.join().unwrap().len(),1);
        assert!(color::current(&device).is_none(),"old scenes must not inherit a previous target label");
        assert_eq!(enrich_controller(&device,0,&StudioPrefs::default()).modes[0].color_hex,"#FF2603");
    }

    #[test]
    fn new_scenes_send_the_designed_board_and_memory_colors() {
        let ram = fixture_controller(1, vec![fixture_mode(0, "Static", 0, COLOR_MODE_PER_LED)]);
        let board = fixture_controller(0, vec![fixture_mode(0, "Static", 0, COLOR_MODE_MODE_SPECIFIC)]);
        for (id, board_hex, ram_hex, dim) in [
            ("mist_dawn", "#B9D2E8", "#C9DCEC", 55),
            ("forest_calm", "#56B48B", "#8BD6AC", 60),
            ("afterglow", "#FFAE82", "#C99BD9", 70),
            ("blue_hour", "#526BBC", "#8A9DE5", 45),
        ] {
            let (mut client, server) = mock_sdk(vec![0]);
            apply_builtin_scene(&mut client, &board, id).unwrap();
            let packet = server.join().unwrap().pop().unwrap().1;
            assert_eq!(u32::from_le_bytes(packet[packet.len() - 4..].try_into().unwrap()), sync::hex_to_orgb(board_hex, 100));
            let (mut client, server) = mock_sdk(vec![0, 0]);
            apply_builtin_scene(&mut client, &ram, id).unwrap();
            let packets = server.join().unwrap();
            assert_eq!(u32::from_le_bytes(packets[1].1[6..10].try_into().unwrap()), color::encoder(&ram).encode(color::parse_hex(ram_hex).unwrap(), dim));
        }
    }

    #[test]
    fn failed_exit_from_entire_device_mode_stops_scene_switch() {
        let board = fixture_controller(0, vec![
            fixture_mode(0, "Wave 1", MODE_FLAG_REQUIRES_ENTIRE_DEVICE, 0),
            fixture_mode(1, "Static", 0, COLOR_MODE_MODE_SPECIFIC),
        ]);
        let (mut client, server) = mock_sdk(vec![1]);
        let error = apply_builtin_scene(&mut client, &board, "moonlight").unwrap_err();
        assert!(error.contains("无法退出当前整机灯效"));
        assert_eq!(server.join().unwrap().len(), 1);
    }

    #[test]
    #[ignore = "changes real lights briefly; run only for supervised hardware validation"]
    fn supervised_live_scene_round_trip() {
        use std::fs::{self, OpenOptions};
        use std::io::Write;
        use std::panic::{catch_unwind, AssertUnwindSafe};
        use std::path::PathBuf;

        let profile = PathBuf::from(std::env::var_os("STUDIO_TEST_DATA_ROOT")
            .expect("set STUDIO_TEST_DATA_ROOT to an isolated test profile"));
        let expected_profile = fs::canonicalize(&profile).expect("create the isolated test profile first");
        let actual_profile = fs::canonicalize(std::env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA"))
            .expect("resolve test profile");
        assert_eq!(actual_profile, expected_profile, "refusing hardware test without isolated application data");
        let mut client = OpenRgbClient::connect_with_retry(1, 0).expect("OpenRGB server");
        let before = client.get_controllers().expect("read original state");
        assert_eq!(before.len(), 3, "unexpected device set; do not change lights");
        assert!(before.iter().all(|c| c.modes.iter().any(|m| m.index == c.active_mode)), "cannot capture every active mode");
        thread::sleep(Duration::from_millis(700));
        let stable = client.get_controllers().expect("recheck original state");
        let fingerprint = |controllers: &[ControllerInfo]| {
            let mut values: Vec<_> = controllers.iter().map(|c| (c.id, serde_json::to_string(&sync::capture_state(c)).unwrap())).collect();
            values.sort_by_key(|(id, _)| *id);
            values
        };
        assert_eq!(fingerprint(&before), fingerprint(&stable), "lighting changed during preparation; no test commands were sent");
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();
        let backup = profile.join(format!("hardware-before-scene-test-{timestamp}.json"));
        let mut backup_file = OpenOptions::new().write(true).create_new(true).open(&backup).expect("create rollback evidence");
        backup_file.write_all(&serde_json::to_vec_pretty(&before).unwrap()).expect("save rollback evidence");
        backup_file.sync_all().expect("flush rollback evidence");

        let run = catch_unwind(AssertUnwindSafe(|| {
            if std::env::var("STUDIO_HARDWARE_LIFECYCLE_ONLY").as_deref() == Ok("1") {
                assert!(before.iter().any(|c| !c.is_off()), "start with a visible lighting state");
                crate::lighting::remember(&before).unwrap();
                crate::lighting::flush().unwrap();
                crate::lighting::set_startup_lighting("last".into()).unwrap();
                let assert_original = |client: &mut OpenRgbClient| {
                    assert_eq!(fingerprint(&before), fingerprint(&client.get_controllers().unwrap()), "original lighting was not restored");
                };
                sync::turn_off_lights_detailed(false).unwrap();
                assert!(!crate::lighting::manual_off().unwrap(), "automatic Off became user intent");
                assert!(sync::restore_lights_detailed(false).unwrap().unwrap().iter().all(|v| v.applied));
                assert_original(&mut client);
                println!("lifecycle: automatic display Off restores the exact prior lighting");

                turn_off_now().unwrap();
                assert!(crate::lighting::manual_off().unwrap());
                assert!(sync::restore_lights_detailed(false).unwrap().is_none());
                assert!(client.get_controllers().unwrap().iter().all(ControllerInfo::is_off));
                sync::PAUSED.store(true, Ordering::SeqCst);
                sync::LAST_DISPLAY_STATE.store(1, Ordering::SeqCst);
                sync::mark_startup_restore();
                assert!(sync::restore_on_startup().unwrap());
                assert!(client.get_controllers().unwrap().iter().all(ControllerInfo::is_off));
                assert!(crate::lighting::manual_off().unwrap());
                println!("lifecycle: manual Off survives display-on and startup while display sync is paused");

                restore_now().unwrap();
                assert!(!crate::lighting::manual_off().unwrap());
                assert_original(&mut client);
                crate::lighting::capture_startup_lighting("固定灯光验证".into()).unwrap();
                let fixed = fs::read(sync::data_dir().join("startup_lighting.json")).unwrap();
                turn_off_now().unwrap();
                sync::mark_startup_restore();
                assert!(sync::restore_on_startup().unwrap());
                assert_original(&mut client);
                assert!(!crate::lighting::manual_off().unwrap());
                assert_eq!(fs::read(sync::data_dir().join("startup_lighting.json")).unwrap(),fixed);
                println!("lifecycle: fixed startup overrides previous manual Off, independent of display-sync pause");

                crate::lighting::set_startup_lighting("last".into()).unwrap();
                crate::lighting::remember(&before).unwrap();
                crate::lighting::flush().unwrap();
                sync::PAUSED.store(false, Ordering::SeqCst);
                sync::mark_startup_restore();
                sync::LAST_DISPLAY_STATE.store(0, Ordering::SeqCst);
                assert!(!sync::restore_on_startup().unwrap());
                sync::LAST_DISPLAY_STATE.store(1, Ordering::SeqCst);
                assert!(sync::restore_pending_startup().unwrap());
                assert_original(&mut client);
                println!("lifecycle: last-state startup waits for the display and restores unchanged raw output");
                return;
            }
            if std::env::var("STUDIO_HARDWARE_COLOR_PRESERVE_ONLY").as_deref() == Ok("1") {
                let boards: Vec<_> = before.iter().filter(|controller| is_board_controller(controller)).map(|controller| controller.id).collect();
                let rams: Vec<_> = before.iter().filter(|controller| is_ram_controller(controller)).map(|controller| controller.id).collect();
                assert_eq!((boards.len(), rams.len()), (1, 2), "expected one board and two memory devices");
                let request = |device_ids, mode: &str, color: Option<&str>, brightness_pct, preserve| ApplyModeRequest {
                    device_ids, mode_name: Some(mode.into()), mode_index: None,
                    color_hex: color.map(str::to_owned), speed_pct: None, brightness_pct,
                    direction: None, zone_index: None, record_undo: Some(false),
                    preserve_current_color: Some(preserve),
                };
                for (ids, color) in [(boards, "#FFAE82"), (rams, "#C86432")] {
                    let result = apply_mode(request(ids, "Static", Some(color), Some(70), false)).expect("prepare distinct device colors");
                    assert!(result.action_report.as_ref().unwrap().results.iter().all(|result| result.applied), "preparation was partial");
                }
                let prepared = client.get_controllers().expect("read prepared colors");
                let raw_colors = |controller: &ControllerInfo| {
                    let mode = controller.modes.iter().find(|mode| mode.index == controller.active_mode).unwrap();
                    if mode.color_mode == COLOR_MODE_PER_LED { controller.colors.clone() } else { mode.colors.clone() }
                };
                for controller in &prepared {
                    let expected = if is_ram_controller(controller) { color::encode_hex(controller,"#C86432",70) } else { color::encode_hex(controller,"#FFAE82",100) };
                    let colors = raw_colors(controller);
                    assert!(!colors.is_empty() && colors.iter().all(|color| *color == expected), "prepared color differs on {}", controller.name);
                }
                let ids = before.iter().map(|controller| controller.id).collect();
                let switched = apply_mode(request(ids, "Breathing", None, None, true)).expect("switch while preserving each color");
                assert!(switched.action_report.as_ref().unwrap().results.iter().all(|result| result.applied), "mode change was partial");
                let after = client.get_controllers().expect("read preserved colors");
                for controller in &after {
                    let prior = prepared.iter().find(|previous| previous.id == controller.id).unwrap();
                    let active = controller.modes.iter().find(|mode| mode.index == controller.active_mode).unwrap();
                    assert_eq!(active.name, "Breathing", "unexpected mode on {}", controller.name);
                    assert_eq!(raw_colors(controller), raw_colors(prior), "color changed on {}", controller.name);
                }
                assert_eq!(switched.lighting_signature, lighting_signature(&after, &sync::load_prefs()), "reported scene state differs from SDK readback");
                println!("mode switch: three devices retained their distinct colors; lighting signature matched SDK readback");
                return;
            }
            if std::env::var("STUDIO_HARDWARE_GROUP_ONLY").as_deref() == Ok("1") {
                let ids: Vec<u32> = before.iter().filter(|controller| is_ram_controller(controller)).map(|controller| controller.id).collect();
                assert_eq!(ids.len(), 2, "expected exactly two memory devices");
                sync::blink_identify_group(&ids).expect("identify both memory devices");
                let after = client.get_controllers().expect("read after group identify");
                assert_eq!(fingerprint(&before), fingerprint(&after), "group identify did not restore original device state");
                println!("group identify: both memory devices acknowledged and original state was read back");
                return;
            }
            if std::env::var("STUDIO_HARDWARE_CUSTOM_ONLY").as_deref() == Ok("1") {
                let initial = apply_preset("moonlight".into()).expect("prepare scene");
                assert!(initial.action_report.as_ref().unwrap().results.iter().all(|result| result.applied));
                let name = format!("测试{timestamp}");
                let saved = save_custom_preset(name.clone()).expect("save custom scene");
                let scene = saved.prefs.custom_presets.iter().find(|scene| scene.name == name).expect("created scene");
                let id = scene.id.clone();
                let renamed = rename_custom_preset(id.clone(), "自定义验证".into()).expect("rename custom scene");
                assert!(renamed.prefs.custom_presets.iter().any(|scene| scene.id == id && scene.name == "自定义验证"));
                let amber = apply_preset("amber_warm".into()).expect("prepare updated state");
                assert!(amber.action_report.as_ref().unwrap().results.iter().all(|result| result.applied));
                let expected = client.get_controllers().expect("read updated scene");
                update_custom_preset(id.clone()).expect("update custom scene");
                let ocean = apply_preset("ocean_static".into()).expect("change away from custom scene");
                assert!(ocean.action_report.as_ref().unwrap().results.iter().all(|result| result.applied));
                let restored = apply_preset(id.clone()).expect("apply custom scene");
                assert!(restored.action_report.as_ref().unwrap().results.iter().all(|result| result.applied));
                let after = client.get_controllers().expect("read custom scene");
                assert_eq!(fingerprint(&expected), fingerprint(&after), "custom scene did not restore its captured state");
                let removed = delete_custom_preset(id.clone()).expect("delete test scene");
                assert!(removed.prefs.custom_presets.iter().all(|scene| scene.id != id));
                println!("custom: capture, rename, update, apply and delete were verified with isolated settings");
                return;
            }
            if std::env::var("STUDIO_HARDWARE_WATCHER_ONLY").as_deref() == Ok("1") {
                let setup = apply_preset("moonlight".into()).expect("prepare lit state");
                assert!(setup.action_report.as_ref().unwrap().results.iter().all(|result| result.applied));
                let initial = client.get_controllers().expect("read lit state");
                sync::LAST_DISPLAY_STATE.store(0, Ordering::SeqCst);
                crate::power::request_reconcile();
                for _ in 0..300 {
                    if sync::read_turned_off_state() { break; }
                    thread::sleep(Duration::from_millis(5));
                }
                assert!(sync::read_turned_off_state(), "off event did not save recovery state");
                sync::LAST_DISPLAY_STATE.store(1, Ordering::SeqCst);
                crate::power::request_reconcile();
                for _ in 0..300 {
                    if !crate::power::worker_running() {
                        thread::sleep(Duration::from_millis(30));
                        if !crate::power::worker_running() { break; }
                    }
                    thread::sleep(Duration::from_millis(10));
                }
                assert!(!crate::power::worker_running(), "power reconciliation did not finish");
                assert!(!sync::read_turned_off_state(), "on event did not clear recovery state");
                let restored = client.get_controllers().expect("read reconciled state");
                assert_eq!(fingerprint(&initial), fingerprint(&restored), "rapid off/on did not restore the latest state");
                println!("watcher: an on event arriving during off work reconciled back to the captured state");
                return;
            }
            if std::env::var("STUDIO_HARDWARE_STARTUP_ONLY").as_deref() == Ok("1") {
                let first = apply_preset("moonlight".into()).expect("prepare startup default");
                assert!(first.action_report.as_ref().unwrap().results.iter().all(|result| result.applied));
                let default_state = client.get_controllers().expect("read startup default");
                crate::lighting::capture_startup_lighting("启动灯光验证".into()).expect("save startup default");
                let changed = apply_preset("amber_warm".into()).expect("prepare recent state");
                assert!(changed.action_report.as_ref().unwrap().results.iter().all(|result| result.applied));
                assert!(sync::save_current_snapshot().expect("save recent state"));
                let recent = fs::read(sync::snapshot_path()).expect("read recent snapshot");
                sync::mark_startup_restore();
                sync::LAST_DISPLAY_STATE.store(0, Ordering::SeqCst);
                assert!(!sync::restore_on_startup().expect("defer startup default"));
                assert!(sync::startup_restore_pending(), "startup restore should remain pending while the screen is off");
                assert_eq!(fs::read(sync::snapshot_path()).unwrap(), recent, "deferring startup changed the recent snapshot");
                sync::LAST_DISPLAY_STATE.store(1, Ordering::SeqCst);
                crate::power::request_reconcile();
                for _ in 0..300 {
                    if !crate::power::worker_running() {
                        thread::sleep(Duration::from_millis(30));
                        if !crate::power::worker_running() { break; }
                    }
                    thread::sleep(Duration::from_millis(10));
                }
                assert!(!sync::startup_restore_pending(), "startup restore should finish after display wakes");
                let after = client.get_controllers().expect("read startup restore");
                assert_eq!(fingerprint(&default_state), fingerprint(&after), "startup default was not restored");
                assert_eq!(fs::read(sync::snapshot_path()).unwrap(), recent, "startup restore changed the recent snapshot");
                println!("startup: selected default waited for display-on and restored independently of recent state");
                return;
            }
            if std::env::var("STUDIO_HARDWARE_POWER_ONLY").as_deref() == Ok("1") {
                let power_before = if before.iter().all(ControllerInfo::is_off) {
                    let setup = apply_preset("moonlight".into()).expect("create temporary lit state");
                    assert!(setup.action_report.as_ref().unwrap().results.iter().all(|result| result.applied), "could not prepare lit state");
                    client.get_controllers().expect("read temporary lit state")
                } else {
                    before.clone()
                };
                assert!(power_before.iter().any(|controller| !controller.is_off()), "no lit device available for the power test");
                let off = sync::turn_off_lights_detailed(true).expect("turn off").expect("off report");
                assert!(off.iter().all(|result| result.applied), "turn off was partial: {off:?}");
                assert!(sync::read_turned_off_state(), "restore state not persisted");
                let dark = client.get_controllers().expect("read off state");
                assert!(dark.iter().all(ControllerInfo::is_off), "some controllers still report on");
                let restore = sync::restore_lights_detailed(true).expect("restore").expect("restore report");
                assert!(restore.iter().all(|result| result.applied), "restore was partial: {restore:?}");
                assert!(!sync::read_turned_off_state(), "restore state not cleared");
                let after = client.get_controllers().expect("read restored state");
                assert_eq!(fingerprint(&power_before), fingerprint(&after), "power restore differs from captured state");
                println!("power: all devices reported off, then the captured lighting state was restored");
                return;
            }
            let new_only = std::env::var("STUDIO_HARDWARE_NEW_SCENES_ONLY").as_deref() == Ok("1");
            let presets: &[&str] = if new_only {
                &["mist_dawn", "forest_calm", "afterglow", "blue_hour"]
            } else {
                &["moonlight", "amber_warm", "ocean_static", "mist_dawn", "forest_calm", "afterglow", "blue_hour", "wave_rainbow", "prism_wave", "cyber_duo"]
            };
            for &preset in presets {
                let current = client.get_controllers().expect("read before scene");
                assert_eq!(current.len(), before.len(), "device set changed");
                let state = apply_preset(preset.into()).unwrap_or_else(|error| panic!("{preset}: {error}"));
                let report = state.action_report.expect("scene action report");
                assert_eq!(report.results.len(), before.len());
                assert!(report.results.iter().all(|result| result.applied), "scene had failed devices: {:?}", report.results);
                let after = client.get_controllers().expect("read scene state");
                for controller in &after {
                    let active = controller.modes.iter().find(|mode| mode.index == controller.active_mode).expect("active mode");
                    let expected = match preset {
                        "moonlight" | "amber_warm" | "ocean_static" | "mist_dawn" | "forest_calm" | "afterglow" | "blue_hour" => "Static",
                        "wave_rainbow" | "prism_wave" if is_ram_controller(controller) => "Rainbow",
                        "wave_rainbow" => "Wave 1",
                        "prism_wave" => "Wave 2",
                        _ => "Breathing",
                    };
                    assert_eq!(active.name, expected, "unexpected mode on {}", controller.name);
                    assert!(!controller.is_off(), "{} still reports off", controller.name);
                    let color = match preset {
                        "moonlight" => Some(("#D8E6FF", 70)),
                        "amber_warm" if is_ram_controller(controller) => Some(("#FF992C", 75)),
                        "amber_warm" => Some(("#FF861F", 100)),
                        "ocean_static" if is_ram_controller(controller) => Some(("#99D3E8", 75)),
                        "ocean_static" => Some(("#4EA9D6", 100)),
                        "mist_dawn" if is_ram_controller(controller) => Some(("#C9DCEC", 55)),
                        "mist_dawn" => Some(("#B9D2E8", 100)),
                        "forest_calm" if is_ram_controller(controller) => Some(("#8BD6AC", 60)),
                        "forest_calm" => Some(("#56B48B", 100)),
                        "afterglow" if is_ram_controller(controller) => Some(("#C99BD9", 70)),
                        "afterglow" => Some(("#FFAE82", 100)),
                        "blue_hour" if is_ram_controller(controller) => Some(("#8A9DE5", 45)),
                        "blue_hour" => Some(("#526BBC", 100)),
                        "cyber_duo" if is_ram_controller(controller) => Some(("#C99ED8", 100)),
                        "cyber_duo" => Some(("#75BBD8", 100)),
                        _ => None,
                    };
                    if let Some((hex, ram_dim)) = color {
                        let expected_color = color::encode_hex(controller,hex,if is_ram_controller(controller) { ram_dim } else { 100 });
                        let actual_colors = if active.color_mode == COLOR_MODE_PER_LED { &controller.colors } else { &active.colors };
                        assert!(!actual_colors.is_empty() && actual_colors.iter().all(|color| *color == expected_color), "unexpected colors on {}", controller.name);
                    }
                }
                println!("{preset}: {} devices acknowledged; mode and applicable colors read back", after.len());
            }
            if new_only { return; }
            let undo = undo_last().expect("undo the last scene");
            assert!(undo.action_report.as_ref().unwrap().results.iter().all(|result| result.applied), "undo was partial");
            let undone = client.get_controllers().expect("read undo state");
            assert!(undone.iter().all(|controller| {
                let active = controller.modes.iter().find(|mode| mode.index == controller.active_mode).unwrap();
                active.name == if is_ram_controller(controller) { "Rainbow" } else { "Wave 2" }
            }), "undo did not restore the previous scene");
            println!("undo: previous scene acknowledged and read back");
        }));

        let mut restore_errors = Vec::new();
        for original in &before {
            let Some(mode) = original.modes.iter().find(|mode| mode.index == original.active_mode) else {
                restore_errors.push(format!("{}: original mode missing", original.name));
                continue;
            };
            let result = (|| -> Result<(), String> {
                let mut restore_client = OpenRgbClient::connect_with_retry(3, 150)?;
                let current = restore_client.get_controllers()?.into_iter().find(|item| item.id == original.id && item.name == original.name)
                    .ok_or_else(|| "device no longer connected".to_string())?;
                ensure_exit_entire_device(&mut restore_client, &current, mode.flags)?;
                let mode_colors = if mode.color_mode == COLOR_MODE_MODE_SPECIFIC { mode.colors.as_slice() } else { &[] };
                require_ack(restore_client.send_update_mode(original.id, mode, mode.brightness, mode_colors), "restore mode")?;
                if mode.color_mode == COLOR_MODE_PER_LED && !original.colors.is_empty() {
                    require_ack(restore_client.send_update_leds(original.id, &original.colors), "restore LEDs")?;
                }
                Ok(())
            })();
            if let Err(error) = result { restore_errors.push(format!("{}: {error}", original.name)); }
        }
        thread::sleep(Duration::from_millis(150));
        let restored = OpenRgbClient::connect_with_retry(3, 150).and_then(|mut c| c.get_controllers()).expect("read restored state");
        for original in &before {
            let current = restored.iter().find(|item| item.id == original.id).expect("restored device");
            if current.active_mode != original.active_mode || current.is_off() != original.is_off() {
                restore_errors.push(format!("{}: mode or off state differs", original.name));
            }
            let previous_mode = original.modes.iter().find(|mode| mode.index == original.active_mode).unwrap();
            if let Some(current_mode) = current.modes.iter().find(|mode| mode.index == current.active_mode) {
                if previous_mode.speed != current_mode.speed || previous_mode.brightness != current_mode.brightness || previous_mode.direction != current_mode.direction
                    || (previous_mode.color_mode == COLOR_MODE_MODE_SPECIFIC && previous_mode.colors != current_mode.colors)
                    || (previous_mode.color_mode == COLOR_MODE_PER_LED && original.colors != current.colors) {
                    restore_errors.push(format!("{}: saved mode parameters differ", original.name));
                }
            }
        }
        assert!(restore_errors.is_empty(), "hardware restore failed: {}; backup: {}", restore_errors.join("; "), backup.display());
        println!("Original modes and off states restored on {} devices", restored.len());
        if let Err(payload) = run { std::panic::resume_unwind(payload); }
    }
}
