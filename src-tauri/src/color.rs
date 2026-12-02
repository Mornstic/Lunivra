//! Target sRGB and device drive bytes are different types of information.
//! Only explicit target writes enter this module's encoder. SDK snapshots stay raw.
use crate::openrgb::{ControllerInfo, ModeInfo, COLOR_MODE_MODE_SPECIFIC, COLOR_MODE_PER_LED};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Transfer {
    Raw,
    #[default]
    Srgb,
}

fn unit_gains() -> [f64; 3] {
    [1.0; 3]
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DeviceProfile {
    pub device_name: String,
    #[serde(default)]
    pub serial: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub transfer: Transfer,
    #[serde(default = "unit_gains")]
    pub gains: [f64; 3],
    #[serde(default = "unit_gains")]
    pub response_gamma: [f64; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileFile {
    version: u32,
    profiles: Vec<DeviceProfile>,
}

pub struct Encoder {
    lut: [[u16; 256]; 3],
}

impl Encoder {
    fn new(transfer: Transfer, gains: [f64; 3]) -> Self {
        Self::with_response(transfer, gains, [1.0; 3])
    }

    fn with_response(transfer: Transfer, gains: [f64; 3], response_gamma: [f64; 3]) -> Self {
        let mut lut = [[0; 256]; 3];
        for ch in 0..3 {
            for value in 0..256 {
                let encoded = value as f64 / 255.0;
                let light = match transfer {
                    Transfer::Raw => encoded,
                    Transfer::Srgb if encoded <= 0.04045 => encoded / 12.92,
                    Transfer::Srgb => ((encoded + 0.055) / 1.055).powf(2.4),
                };
                // Gain is bounded to attenuation: no clipping-induced hue changes.
                let drive = (light * gains[ch]).powf(1.0 / response_gamma[ch]);
                lut[ch][value] = (drive * 65535.0).round() as u16;
            }
        }
        Self { lut }
    }

    pub fn encode(&self, target: u32, brightness: u8) -> u32 {
        let pct = u64::from(brightness.min(100));
        let mut output = 0;
        for ch in 0..3 {
            let value = ((target >> (ch * 8)) & 255) as usize;
            let light = u64::from(self.lut[ch][value]);
            let byte = (light * pct * 255 + 3_276_750) / 6_553_500;
            output |= (byte as u32) << (ch * 8);
        }
        output
    }
}

struct Profiles {
    raw: Encoder,
    srgb: Encoder,
    custom: Vec<(DeviceProfile, Encoder)>,
}
static PROFILES: OnceLock<Profiles> = OnceLock::new();

fn validate_profiles(text: &str) -> Result<Vec<DeviceProfile>, String> {
    let config: ProfileFile = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if config.version != 1 || config.profiles.len() > 64 {
        return Err("unsupported profile version or count".into());
    }
    for p in &config.profiles {
        if p.device_name.trim().is_empty()
            || p.gains
                .iter()
                .any(|x| !x.is_finite() || *x <= 0.0 || *x > 1.0)
        {
            return Err("profile name/gains invalid (gains must be in (0, 1])".into());
        }
        if p.response_gamma
            .iter()
            .any(|x| !x.is_finite() || !(0.25..=4.0).contains(x))
        {
            return Err("response_gamma must be in [0.25, 4]".into());
        }
    }
    Ok(config.profiles)
}

fn profiles() -> &'static Profiles {
    PROFILES.get_or_init(|| {
        let path = crate::sync::data_dir().join("color_profiles.json");
        let selected = match std::fs::read_to_string(path) {
            Ok(text) => match validate_profiles(&text) {
                Ok(items) => items,
                Err(error) => {
                    crate::sync::log_info(&format!("Color profiles ignored: {error}"));
                    Vec::new()
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(error) => {
                crate::sync::log_info(&format!("Color profiles unavailable: {error}"));
                Vec::new()
            }
        };
        let custom = selected
            .into_iter()
            .map(|p| {
                let encoder = Encoder::with_response(p.transfer, p.gains, p.response_gamma);
                (p, encoder)
            })
            .collect();
        Profiles {
            raw: Encoder::new(Transfer::Raw, unit_gains()),
            srgb: Encoder::new(Transfer::Srgb, unit_gains()),
            custom,
        }
    })
}

pub fn encoder(device: &ControllerInfo) -> &'static Encoder {
    let book = profiles();
    if let Some((_, output)) = book
        .custom
        .iter()
        .filter(|(p, _)| {
            p.device_name == device.name
                && p.serial.as_ref().is_none_or(|v| v == &device.serial)
                && p.location.as_ref().is_none_or(|v| v == &device.location)
        })
        .max_by_key(|(p, _)| usize::from(p.serial.is_some()) + usize::from(p.location.is_some()))
    {
        return output;
    }
    // Reference conversion for the two currently supported controller models.
    // Unity gains are deliberately NOT advertised as measured colour calibration.
    if device.name == "Z890 GAMING X WIFI7" || device.name == "ENE DRAM" {
        &book.srgb
    } else {
        &book.raw
    }
}

pub fn parse_hex(hex: &str) -> Option<u32> {
    let bytes = hex
        .trim()
        .strip_prefix('#')
        .unwrap_or(hex.trim())
        .as_bytes();
    if bytes.len() != 6 || !bytes.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let value = u32::from_str_radix(std::str::from_utf8(bytes).ok()?, 16).ok()?;
    Some(((value >> 16) & 255) | (value & 0xff00) | ((value & 255) << 16))
}

pub fn encode_hex(device: &ControllerInfo, hex: &str, brightness: u8) -> u32 {
    encoder(device).encode(parse_hex(hex).expect("validated target RGB"), brightness)
}

/// Optional metadata. `None` entries are raw colours owned by another application.
/// Do not guess targets by inverting a lossy 8-bit device output.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ColorIntent {
    pub version: u32,
    pub mode_name: String,
    pub color_mode: u32,
    pub raw: Vec<u32>,
    pub targets: Vec<Option<u32>>,
    pub software_brightness: u8,
}

fn identity(device: &ControllerInfo) -> String {
    identity_fields(&device.name, &device.serial, &device.location, device.id)
}

fn identity_fields(name: &str, serial: &str, location: &str, id: u32) -> String {
    let fallback_id = (serial.is_empty() && location.is_empty()).then_some(id);
    serde_json::to_string(&(name, serial, location, fallback_id)).unwrap()
}

static INTENTS: OnceLock<Mutex<HashMap<String, ColorIntent>>> = OnceLock::new();
fn intents() -> &'static Mutex<HashMap<String, ColorIntent>> {
    INTENTS.get_or_init(|| Mutex::new(HashMap::new()))
}

impl ColorIntent {
    pub fn valid(&self, mode: &ModeInfo, raw: &[u32]) -> bool {
        self.version == 1
            && self.mode_name == mode.name
            && self.color_mode == mode.color_mode
            && [COLOR_MODE_PER_LED, COLOR_MODE_MODE_SPECIFIC].contains(&self.color_mode)
            && !raw.is_empty()
            && raw.len() <= 65535
            && self.raw == raw
            && self.targets.len() == raw.len()
            && self.software_brightness <= 100
            && self.targets.iter().flatten().all(|v| *v <= 0x00ff_ffff)
    }
}

pub fn current(device: &ControllerInfo) -> Option<ColorIntent> {
    let mode = device
        .modes
        .iter()
        .find(|m| m.index == device.active_mode)?;
    let raw = match mode.color_mode {
        COLOR_MODE_PER_LED => device.colors.as_slice(),
        COLOR_MODE_MODE_SPECIFIC => mode.colors.as_slice(),
        _ => return None,
    };
    let store = intents().lock().unwrap_or_else(|p| p.into_inner());
    store
        .get(&identity(device))
        .filter(|intent| intent.valid(mode, raw))
        .cloned()
}

pub fn remember(
    device: &ControllerInfo,
    mode: &ModeInfo,
    raw: Vec<u32>,
    targets: Vec<Option<u32>>,
    brightness: u8,
) {
    let intent = ColorIntent {
        version: 1,
        mode_name: mode.name.clone(),
        color_mode: mode.color_mode,
        raw,
        targets,
        software_brightness: brightness,
    };
    install(device, mode, Some(intent));
}

pub fn install(device: &ControllerInfo, mode: &ModeInfo, intent: Option<ColorIntent>) {
    let mut store = intents().lock().unwrap_or_else(|p| p.into_inner());
    let key = identity(device);
    match intent.filter(|v| v.valid(mode, &v.raw)) {
        Some(intent) => {
            if store.len() >= 128 && !store.contains_key(&key) {
                store.clear();
            }
            store.insert(key, intent);
        }
        None => {
            store.remove(&key);
        }
    }
}

pub fn seed_recent_snapshot() {
    if let Some(saved) = crate::sync::load_snapshot_from_disk() {
        let mut store = intents().lock().unwrap_or_else(|p| p.into_inner());
        for snapshot in saved.into_iter().take(128) {
            if let Some(intent) = snapshot.color_intent {
                let key = identity_fields(
                    &snapshot.name,
                    &snapshot.serial,
                    &snapshot.location,
                    snapshot.id,
                );
                store.insert(key, intent);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn standard_transfer_values_and_brightness_order() {
        let output = Encoder::new(Transfer::Srgb, [1.0; 3]);
        assert_eq!(
            output.encode(parse_hex("#804020").unwrap(), 100),
            parse_hex("#370D04").unwrap()
        );
        assert_eq!(
            output.encode(parse_hex("#804020").unwrap(), 50),
            parse_hex("#1C0702").unwrap()
        );
        for target in [0, 0xff, 0xff00, 0xff0000, 0xffffff] {
            assert_eq!(output.encode(target, 100), target);
        }
        assert_eq!(output.encode(0xffffff, 0), 0);
    }
    #[test]
    fn full_precision_lut_is_monotonic_and_does_not_quantize_before_dimming() {
        for transfer in [Transfer::Raw, Transfer::Srgb] {
            let output = Encoder::new(transfer, [1.0, 0.7, 0.25]);
            for ch in 0..3 {
                for pct in [5, 10, 30, 50, 100] {
                    let mut previous = 0;
                    for value in 0..256 {
                        let encoded = (output.encode(value << (8 * ch), pct) >> (8 * ch)) & 255;
                        assert!(encoded >= previous);
                        previous = encoded;
                    }
                }
            }
        }
        let raw = Encoder::new(Transfer::Raw, [1.0; 3]);
        for v in 0..256 {
            for pct in 5..=100 {
                assert_eq!(raw.encode(v, pct), (v * u32::from(pct) + 50) / 100);
            }
        }
    }
    #[test]
    fn profile_and_target_validation_rejects_unsupported_or_invalid_input() {
        for bad in ["#12", "#GG0000", "#😀00", "#0000000"] {
            assert_eq!(parse_hex(bad), None);
        }
        assert!(validate_profiles(r#"{"version":2,"profiles":[]}"#).is_err());
        assert!(validate_profiles(
            r#"{"version":1,"profiles":[{"device_name":"ENE DRAM","gains":[1,1,0]}]}"#
        )
        .is_err());
        assert!(validate_profiles(
            r#"{"version":1,"profiles":[{"device_name":"ENE DRAM","gains":[1,1,0.25]}]}"#
        )
        .is_ok());
        assert!(validate_profiles(
            r#"{"version":1,"profiles":[{"device_name":"ENE DRAM","response_gamma":[0,1,1]}]}"#
        )
        .is_err());
        let corrected = Encoder::with_response(Transfer::Raw, [1.0; 3], [2.0, 1.0, 1.0]);
        assert_eq!(
            corrected.encode(128, 100),
            181,
            "device response inversion is compiled into the LUT"
        );
    }

    #[test]
    fn targets_survive_quantization_and_only_match_their_own_device_and_output() {
        let mode = ModeInfo {
            index: 0,
            name: "Static".into(),
            flags: 0,
            speed_min: 0,
            speed_max: 0,
            brightness_min: 0,
            brightness_max: 0,
            colors_min: 0,
            colors_max: 0,
            speed: 0,
            brightness: 0,
            direction: 0,
            color_mode: COLOR_MODE_PER_LED,
            colors: vec![],
        };
        let mut device = ControllerInfo {
            id: 20,
            device_type: 1,
            name: "ENE DRAM".into(),
            vendor: String::new(),
            description: String::new(),
            version: String::new(),
            serial: "intent-test".into(),
            location: "A2".into(),
            active_mode: 0,
            modes: vec![mode.clone()],
            zones: vec![],
            colors: vec![],
        };
        let target = parse_hex("#C99BD9").unwrap();
        let output = encoder(&device);
        device.colors = vec![output.encode(target, 5); 8];
        remember(
            &device,
            &mode,
            device.colors.clone(),
            vec![Some(target); 8],
            5,
        );
        let intent = current(&device).unwrap();
        assert_eq!(intent.targets, vec![Some(target); 8]);
        assert_eq!(crate::sync::capture_state(&device).ram_dim_pct,Some(5),"snapshot takes acknowledged dimming metadata, even before preference saving");
        for pct in [10, 50, 5, 100, 70, 5, 100] {
            let raw = output.encode(target, pct);
            // A dim/bright cycle uses the original target, never the previous bytes.
            remember(&device, &mode, vec![raw; 8], intent.targets.clone(), pct);
            device.colors.fill(raw);
            assert_eq!(current(&device).unwrap().targets[0], Some(target));
        }
        device.id = 4;
        assert!(
            current(&device).is_some(),
            "enumeration ID is not physical identity"
        );
        device.location = "B2".into();
        assert!(current(&device).is_none());
        device.location = "A2".into();
        device.colors[2] ^= 1;
        assert!(
            current(&device).is_none(),
            "external changes invalidate metadata"
        );
        device.colors[2] ^= 1;
        device.modes[0].name = "Breathing".into();
        assert!(current(&device).is_none());
        let encoded = serde_json::to_string(&intent).unwrap();
        let decoded: ColorIntent = serde_json::from_str(&encoded).unwrap();
        assert!(decoded.valid(&mode, &intent.raw));
    }

    #[test]
    fn reference_conversion_is_limited_to_supported_models() {
        let mut device = ControllerInfo {
            id: 0,
            device_type: 0,
            name: "Unknown board".into(),
            vendor: String::new(),
            description: String::new(),
            version: String::new(),
            serial: String::new(),
            location: String::new(),
            active_mode: 0,
            modes: vec![],
            zones: vec![],
            colors: vec![],
        };
        let target = parse_hex("#804020").unwrap();
        assert_eq!(encoder(&device).encode(target, 100), target);
        device.name = "Z890 GAMING X WIFI7".into();
        assert_eq!(
            encoder(&device).encode(target, 100),
            parse_hex("#370D04").unwrap()
        );
        device.name = "ENE DRAM".into();
        assert_eq!(
            encoder(&device).encode(target, 100),
            parse_hex("#370D04").unwrap()
        );
    }

    #[test]
    fn cached_output_throughput() {
        let output = Encoder::new(Transfer::Srgb, [1.0; 3]);
        let begin = std::time::Instant::now();
        let mut checksum = 0u32;
        for i in 0..1_000_000u32 {
            checksum = checksum.wrapping_add(std::hint::black_box(&output).encode(
                std::hint::black_box(i & 0xffffff),
                std::hint::black_box((i % 96 + 5) as u8),
            ));
        }
        println!(
            "color LUT: 1000000 RGB conversions in {:?}, checksum={checksum}",
            begin.elapsed()
        );
        assert_ne!(checksum, 0);
    }
}
