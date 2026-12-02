use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::thread;
use std::time::Duration;

const PROTOCOL_VERSION: u32 = 6;
const PKT_CONTROLLER_COUNT: u32 = 0;
const PKT_CONTROLLER_DATA: u32 = 1;
const PKT_ACK: u32 = 10;
const PKT_PROTOCOL_VERSION: u32 = 40;
const PKT_SET_CLIENT_NAME: u32 = 50;
const PKT_SET_CLIENT_FLAGS: u32 = 52;
const PKT_PROFILE_LIST: u32 = 150;
const PKT_UPDATE_LEDS: u32 = 1050;
const PKT_UPDATE_MODE: u32 = 1101;

pub const MODE_FLAG_HAS_SPEED: u32 = 1 << 0;
pub const MODE_FLAG_HAS_DIRECTION_LR: u32 = 1 << 1;
pub const MODE_FLAG_HAS_BRIGHTNESS: u32 = 1 << 4;

pub const COLOR_MODE_PER_LED: u32 = 1;
pub const COLOR_MODE_MODE_SPECIFIC: u32 = 2;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModeInfo {
    pub index: i32,
    pub name: String,
    pub flags: u32,
    pub speed_min: u32,
    pub speed_max: u32,
    pub brightness_min: u32,
    pub brightness_max: u32,
    pub colors_min: u32,
    pub colors_max: u32,
    pub speed: u32,
    pub brightness: u32,
    pub direction: u32,
    pub color_mode: u32,
    pub colors: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneInfo {
    pub index: usize,
    pub name: String,
    pub zone_type: i32,
    pub leds_min: u32,
    pub leds_max: u32,
    pub leds_count: u32,
    pub start_led: usize,
    pub flags: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControllerInfo {
    pub id: u32,
    pub device_type: i32,
    pub name: String,
    pub vendor: String,
    pub description: String,
    pub version: String,
    pub serial: String,
    pub location: String,
    pub active_mode: i32,
    pub modes: Vec<ModeInfo>,
    pub zones: Vec<ZoneInfo>,
    pub colors: Vec<u32>,
}

impl ControllerInfo {
    pub fn is_off(&self) -> bool {
        let Some(m) = self.modes.iter().find(|mode| mode.index == self.active_mode) else {
            return true;
        };
        let mname = m.name.trim();
        if mname.eq_ignore_ascii_case("Off") {
            return true;
        }
        if (m.flags & MODE_FLAG_HAS_BRIGHTNESS) != 0 && m.brightness == 0 {
            return true;
        }
        if mname.eq_ignore_ascii_case("Static") || mname.eq_ignore_ascii_case("Direct") {
            if m.color_mode == COLOR_MODE_MODE_SPECIFIC {
                return m.colors.iter().all(|&c| (c & 0x00FF_FFFF) == 0);
            }
            if m.color_mode == COLOR_MODE_PER_LED {
                return self.colors.iter().all(|&c| (c & 0x00FF_FFFF) == 0);
            }
        }
        false
    }
}

struct Packet {
    _dev_id: u32,
    pkt_id: u32,
    data: Vec<u8>,
}

pub struct OpenRgbClient {
    stream: TcpStream,
}

impl OpenRgbClient {
    #[cfg(test)]
    pub(crate) fn from_test_stream(stream: TcpStream) -> Self {
        Self { stream }
    }

    pub fn connect_with_retry(retries: usize, delay_ms: u64) -> Result<Self, String> {
        let addr: SocketAddr = "127.0.0.1:6742".parse().unwrap();
        let mut last_err = String::new();
        for attempt in 0..retries {
            match TcpStream::connect_timeout(&addr, Duration::from_millis(1200)) {
                Ok(stream) => {
                    let _ = stream.set_nodelay(true);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
                    let mut client = Self { stream };
                    match client.handshake() {
                        Ok(()) => return Ok(client),
                        Err(e) => last_err = e,
                    }
                }
                Err(e) => last_err = e.to_string(),
            }
            if attempt + 1 < retries {
                thread::sleep(Duration::from_millis(delay_ms));
            }
        }
        Err(format!("无法连接 OpenRGB 服务 (127.0.0.1:6742): {last_err}"))
    }

    fn handshake(&mut self) -> Result<(), String> {
        self.send_packet(0, PKT_PROTOCOL_VERSION, &PROTOCOL_VERSION.to_le_bytes())?;
        self.wait_ack(PKT_PROTOCOL_VERSION)?;

        let flags: u32 = (1 << 0) | (1 << 2) | (1 << 4) | (1 << 16);
        self.send_packet(0, PKT_SET_CLIENT_FLAGS, &flags.to_le_bytes())?;
        self.wait_ack(PKT_SET_CLIENT_FLAGS)?;

        self.send_packet(0, PKT_SET_CLIENT_NAME, b"OpenRGBStudio\0")?;
        Ok(())
    }

    pub fn get_profile_list(&mut self) -> Result<Vec<String>, String> {
        self.send_packet(0, PKT_PROFILE_LIST, &[])?;
        let (status, pkts) = self.wait_ack(PKT_PROFILE_LIST)?;
        let Some(pkt) = pkts.iter().rev().find(|p| p.pkt_id == PKT_PROFILE_LIST) else {
            return Ok(Vec::new());
        };
        if status != 0 || pkt.data.len() < 6 {
            return Ok(Vec::new());
        }
        let d = &pkt.data;
        let mut off = 4usize;
        let count = read_u16(d, &mut off)? as usize;
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            out.push(read_str(d, &mut off)?);
        }
        Ok(out)
    }

    pub fn profile_automation(&mut self) -> Result<serde_json::Value, String> {
        self.send_packet(0, 250, b"ProfileManager\0")?;
        let (status, packets) = self.wait_ack(250)?;
        let packet = packets.iter().rev().find(|p| p.pkt_id == 250)
            .filter(|_| status == 0).ok_or("OpenRGB 不支持自动灯光交接")?;
        let bytes = packet.data.strip_suffix(&[0]).unwrap_or(&packet.data);
        serde_json::from_slice(bytes).map_err(|_| "OpenRGB 自动灯光配置无效".into())
    }

    pub fn modify_profile_automation(&mut self, patch: &serde_json::Value) -> Result<(), String> {
        let mut bytes = serde_json::to_vec(&serde_json::json!({"ProfileManager": patch})).map_err(|e| e.to_string())?;
        bytes.push(0);
        self.send_packet(0, 252, &bytes)?;
        if self.wait_ack(252)?.0 != 0 { return Err("OpenRGB 拒绝自动灯光交接".into()); }
        self.send_packet(0, 254, &[])?;
        if self.wait_ack(254)?.0 != 0 { return Err("OpenRGB 自动灯光交接未保存".into()); }
        let actual = self.profile_automation()?;
        if patch.as_object().is_none_or(|items| items.iter().any(|(key, value)| actual[key]["enabled"] != value["enabled"])) {
            return Err("OpenRGB 自动灯光交接未确认".into());
        }
        Ok(())
    }

    pub fn get_controllers(&mut self) -> Result<Vec<ControllerInfo>, String> {
        self.send_packet(0, PKT_CONTROLLER_COUNT, &[])?;
        let (status, pkts) = self.wait_ack(PKT_CONTROLLER_COUNT)?;
        let Some(cpkt) = pkts.iter().rev().find(|p| p.pkt_id == PKT_CONTROLLER_COUNT) else {
            return Ok(Vec::new());
        };
        if status != 0 || cpkt.data.len() < 4 {
            return Ok(Vec::new());
        }
        let cdata = &cpkt.data;
        let count = u32::from_le_bytes(cdata[0..4].try_into().unwrap()) as usize;
        let mut ids = Vec::with_capacity(count);
        if cdata.len() >= 4 + count * 4 {
            for i in 0..count {
                let s = 4 + i * 4;
                ids.push(u32::from_le_bytes(cdata[s..s + 4].try_into().unwrap()));
            }
        } else {
            for i in 0..count {
                ids.push(i as u32);
            }
        }

        let mut list = Vec::with_capacity(ids.len());
        for id in ids {
            self.send_packet(id, PKT_CONTROLLER_DATA, &PROTOCOL_VERSION.to_le_bytes())?;
            let (dst, dp) = self.wait_ack(PKT_CONTROLLER_DATA)?;
            if dst != 0 {
                continue;
            }
            if let Some(dpkt) = dp.iter().rev().find(|p| p.pkt_id == PKT_CONTROLLER_DATA) {
                if dpkt.data.len() >= 12 {
                    list.push(parse_controller_v6(id, &dpkt.data)?);
                }
            }
        }
        Ok(list)
    }

    pub fn turn_controller_off(&mut self, c: &ControllerInfo) -> Result<bool, String> {
        if let Some(m) = c.modes.iter().find(|m| m.name.trim().eq_ignore_ascii_case("Off")) {
            return self.send_update_mode(c.id, m, 0, &[]);
        }
        if let Some(m) = c
            .modes
            .iter()
            .find(|m| m.name.trim().eq_ignore_ascii_case("Static") && m.color_mode == COLOR_MODE_MODE_SPECIFIC)
        {
            let cols = vec![0u32; m.colors_min.max(1) as usize];
            return self.send_update_mode(c.id, m, m.brightness_min, &cols);
        }
        if let Some(m) = c
            .modes
            .iter()
            .find(|m| m.name.trim().eq_ignore_ascii_case("Direct") || m.color_mode == COLOR_MODE_PER_LED)
        {
            if !self.send_update_mode(c.id, m, m.brightness_min, &[])? {
                return Ok(false);
            }
            return self.send_update_leds(c.id, &vec![0u32; c.colors.len()]);
        }
        Ok(false)
    }

    pub fn send_update_mode(
        &mut self,
        dev_id: u32,
        m: &ModeInfo,
        brightness: u32,
        override_colors: &[u32],
    ) -> Result<bool, String> {
        let mut payload = Vec::with_capacity(96 + override_colors.len() * 4);
        payload.extend_from_slice(&0u32.to_le_bytes()); // data_size placeholder
        payload.extend_from_slice(&m.index.to_le_bytes());

        let mut name_bytes = m.name.as_bytes().to_vec();
        name_bytes.push(0);
        payload.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        payload.extend_from_slice(&name_bytes);

        payload.extend_from_slice(&m.flags.to_le_bytes());
        payload.extend_from_slice(&m.speed_min.to_le_bytes());
        payload.extend_from_slice(&m.speed_max.to_le_bytes());
        payload.extend_from_slice(&m.brightness_min.to_le_bytes());
        payload.extend_from_slice(&m.brightness_max.to_le_bytes());
        payload.extend_from_slice(&m.colors_min.to_le_bytes());
        payload.extend_from_slice(&m.colors_max.to_le_bytes());
        payload.extend_from_slice(&m.speed.to_le_bytes());
        payload.extend_from_slice(&brightness.to_le_bytes());
        payload.extend_from_slice(&m.direction.to_le_bytes());
        payload.extend_from_slice(&m.color_mode.to_le_bytes());
        payload.extend_from_slice(&(override_colors.len() as u16).to_le_bytes());
        for &col in override_colors {
            payload.extend_from_slice(&col.to_le_bytes());
        }

        let total = (payload.len() as u32).to_le_bytes();
        payload[0..4].copy_from_slice(&total);

        self.send_packet(dev_id, PKT_UPDATE_MODE, &payload)?;
        let (st, _) = self.wait_ack(PKT_UPDATE_MODE)?;
        Ok(st == 0)
    }

    pub fn send_update_leds(&mut self, dev_id: u32, colors: &[u32]) -> Result<bool, String> {
        let total_size = 4u32 + 2u32 + (colors.len() as u32) * 4u32;
        let mut payload = Vec::with_capacity(total_size as usize);
        payload.extend_from_slice(&total_size.to_le_bytes());
        payload.extend_from_slice(&(colors.len() as u16).to_le_bytes());
        for &col in colors {
            payload.extend_from_slice(&col.to_le_bytes());
        }
        self.send_packet(dev_id, PKT_UPDATE_LEDS, &payload)?;
        let (st, _) = self.wait_ack(PKT_UPDATE_LEDS)?;
        Ok(st == 0)
    }

    fn send_packet(&mut self, dev_id: u32, pkt_id: u32, data: &[u8]) -> Result<(), String> {
        let mut buf = Vec::with_capacity(16 + data.len());
        buf.extend_from_slice(b"ORGB");
        buf.extend_from_slice(&dev_id.to_le_bytes());
        buf.extend_from_slice(&pkt_id.to_le_bytes());
        buf.extend_from_slice(&(data.len() as u32).to_le_bytes());
        buf.extend_from_slice(data);
        self.stream
            .write_all(&buf)
            .map_err(|e| format!("SDK 写入失败: {e}"))
    }

    fn recv_packet(&mut self) -> Result<Packet, String> {
        let mut hdr = [0u8; 16];
        self.stream
            .read_exact(&mut hdr)
            .map_err(|e| format!("SDK 读取包头失败: {e}"))?;
        if &hdr[0..4] != b"ORGB" {
            return Err("OpenRGB 协议魔数不匹配".into());
        }
        let dev_id = u32::from_le_bytes(hdr[4..8].try_into().unwrap());
        let pkt_id = u32::from_le_bytes(hdr[8..12].try_into().unwrap());
        let len = u32::from_le_bytes(hdr[12..16].try_into().unwrap()) as usize;
        if len > 8 * 1024 * 1024 { return Err("SDK 数据包过长".into()); }
        let mut data = vec![0u8; len];
        if len > 0 {
            self.stream
                .read_exact(&mut data)
                .map_err(|e| format!("SDK 读取包体失败: {e}"))?;
        }
        Ok(Packet {
            _dev_id: dev_id,
            pkt_id,
            data,
        })
    }

    fn wait_ack(&mut self, expected_pkt: u32) -> Result<(u32, Vec<Packet>), String> {
        let mut pkts = Vec::new();
        loop {
            let p = self.recv_packet()?;
            if p.pkt_id == PKT_ACK && p.data.len() >= 8 {
                let acked = u32::from_le_bytes(p.data[0..4].try_into().unwrap());
                let st = u32::from_le_bytes(p.data[4..8].try_into().unwrap());
                if acked == expected_pkt {
                    return Ok((st, pkts));
                }
            } else {
                pkts.push(p);
            }
        }
    }
}

fn read_u16(d: &[u8], off: &mut usize) -> Result<u16, String> {
    if *off + 2 > d.len() {
        return Err("SDK 数据越界 (u16)".into());
    }
    let v = u16::from_le_bytes(d[*off..*off + 2].try_into().unwrap());
    *off += 2;
    Ok(v)
}

fn read_u32(d: &[u8], off: &mut usize) -> Result<u32, String> {
    if *off + 4 > d.len() {
        return Err("SDK 数据越界 (u32)".into());
    }
    let v = u32::from_le_bytes(d[*off..*off + 4].try_into().unwrap());
    *off += 4;
    Ok(v)
}

fn read_i32(d: &[u8], off: &mut usize) -> Result<i32, String> {
    if *off + 4 > d.len() {
        return Err("SDK 数据越界 (i32)".into());
    }
    let v = i32::from_le_bytes(d[*off..*off + 4].try_into().unwrap());
    *off += 4;
    Ok(v)
}

fn read_str(d: &[u8], off: &mut usize) -> Result<String, String> {
    let len = read_u16(d, off)? as usize;
    if *off + len > d.len() {
        return Err("SDK 字符串越界".into());
    }
    let slice = &d[*off..*off + len];
    *off += len;
    let trimmed = slice.strip_suffix(&[0]).unwrap_or(slice);
    Ok(String::from_utf8_lossy(trimmed).into_owned())
}

fn read_mode_v6(d: &[u8], index: i32, off: &mut usize) -> Result<ModeInfo, String> {
    let name = read_str(d, off)?;
    let flags = read_u32(d, off)?;
    let speed_min = read_u32(d, off)?;
    let speed_max = read_u32(d, off)?;
    let brightness_min = read_u32(d, off)?;
    let brightness_max = read_u32(d, off)?;
    let colors_min = read_u32(d, off)?;
    let colors_max = read_u32(d, off)?;
    let speed = read_u32(d, off)?;
    let brightness = read_u32(d, off)?;
    let direction = read_u32(d, off)?;
    let color_mode = read_u32(d, off)?;
    let n_cols = read_u16(d, off)? as usize;
    let mut colors = Vec::with_capacity(n_cols);
    for _ in 0..n_cols {
        colors.push(read_u32(d, off)?);
    }
    Ok(ModeInfo {
        index,
        name,
        flags,
        speed_min,
        speed_max,
        brightness_min,
        brightness_max,
        colors_min,
        colors_max,
        speed,
        brightness,
        direction,
        color_mode,
        colors,
    })
}

fn parse_controller_v6(id: u32, d: &[u8]) -> Result<ControllerInfo, String> {
    let mut off = 4usize; // skip data_size
    let device_type = read_i32(d, &mut off)?;
    let name = read_str(d, &mut off)?;
    let vendor = read_str(d, &mut off)?;
    let description = read_str(d, &mut off)?;
    let version = read_str(d, &mut off)?;
    let serial = read_str(d, &mut off)?;
    let location = read_str(d, &mut off)?;

    let num_modes = read_u16(d, &mut off)? as usize;
    let active_mode = read_i32(d, &mut off)?;
    let mut modes = Vec::with_capacity(num_modes);
    for i in 0..num_modes {
        modes.push(read_mode_v6(d, i as i32, &mut off)?);
    }

    let num_zones = read_u16(d, &mut off)? as usize;
    let mut zones = Vec::with_capacity(num_zones);
    let mut start_led = 0usize;
    for z in 0..num_zones {
        let zname = read_str(d, &mut off)?;
        let ztype = read_i32(d, &mut off)?;
        let leds_min = read_u32(d, &mut off)?;
        let leds_max = read_u32(d, &mut off)?;
        let leds_count = read_u32(d, &mut off)?;
        let mat_len = read_u16(d, &mut off)? as usize;
        off = off.saturating_add(mat_len);
        let num_seg = read_u16(d, &mut off)? as usize;
        for _ in 0..num_seg {
            let _ = read_str(d, &mut off)?;
            off = off.saturating_add(12);
            let smat_len = read_u16(d, &mut off)? as usize;
            off = off.saturating_add(smat_len + 4);
        }
        let zflags = read_u32(d, &mut off)?;
        let _z_active_mode = read_i32(d, &mut off)?;
        let zn_modes = read_u16(d, &mut off)? as usize;
        for zm in 0..zn_modes {
            let _ = read_mode_v6(d, zm as i32, &mut off)?;
        }
        let _disp = read_str(d, &mut off)?;

        zones.push(ZoneInfo {
            index: z,
            name: zname,
            zone_type: ztype,
            leds_min,
            leds_max,
            leds_count,
            start_led,
            flags: zflags,
        });
        start_led += leds_count as usize;
    }

    let num_leds = read_u16(d, &mut off)? as usize;
    for _ in 0..num_leds {
        let _ = read_str(d, &mut off)?;
    }

    let num_cols = read_u16(d, &mut off)? as usize;
    let mut colors = Vec::with_capacity(num_cols);
    for _ in 0..num_cols {
        colors.push(read_u32(d, &mut off)?);
    }

    Ok(ControllerInfo {
        id,
        device_type,
        name,
        vendor,
        description,
        version,
        serial,
        location,
        active_mode,
        modes,
        zones,
        colors,
    })
}
