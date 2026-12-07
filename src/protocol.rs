//! OP1 8K configuration protocol, recovered from the V1.12 configuration tool.
//!
//! Transport: HID feature reports on the vendor collection (usage page 0xFF01, usage 2).
//! * Command report `0xA1`, 64 bytes: `[0xA1, cmd, 0...]`. Reading it back returns
//!   `[0xA1, status, ...]` with status 1 = OK, 3 = busy.
//! * Config report `0xA0`, 1041 bytes: `[0xA0, 0x11, 0 x14, data[1024]]` writes the
//!   configuration; after command `0x12` it is read back with the same layout.
//!
//! The first 0x70 bytes of `data` hold every setting. Bytes 1..5 and 0x70.. are never
//! sent by the original; `data[0x0F..0x23]` (apparently per-stage LED colours) and
//! `data[0]`, `data[7]`, `data[8]` are round-tripped without being edited.

pub const VID: u16 = 0x3367;
pub const PID: u16 = 0x1964;
pub const USAGE_PAGE: u16 = 0xFF01;
pub const USAGE: u16 = 0x0002;

pub const CMD_REPORT_ID: u8 = 0xA1;
pub const CMD_REPORT_LEN: usize = 64;
pub const CFG_REPORT_ID: u8 = 0xA0;
pub const CFG_REPORT_LEN: usize = 1041;
pub const CFG_HEADER_LEN: usize = 16;
pub const CFG_DATA_LEN: usize = 1024;

pub const CMD_FIRMWARE_VERSION: u8 = 0x02;
pub const CMD_WRITE_CONFIG: u8 = 0x11;
pub const CMD_READ_CONFIG: u8 = 0x12;
pub const CMD_FACTORY_RESET: u8 = 0x13;

pub const STATUS_OK: u8 = 0x01;
pub const STATUS_BUSY: u8 = 0x03;

/// Bytes compared by the original tool to decide whether APPLY is enabled.
pub const SETTINGS_LEN: usize = 0x70;

pub const CPI_MIN: u16 = 50;
pub const CPI_MAX: u16 = 26000;
pub const CPI_STEP: u16 = 50;
pub const DEBOUNCE_MAX: u8 = 25;
pub const STAGES: usize = 4;

/// RGB colours of the CPI stage indicators (blue, green, yellow, red).
pub const STAGE_COLORS: [[u8; 3]; STAGES] = [[0, 0, 255], [0, 255, 0], [255, 255, 0], [255, 0, 0]];

const OFF_POLLING: usize = 0x05;
const OFF_FILTERS: usize = 0x06;
const OFF_LOD: usize = 0x09;
const OFF_ANGLE_SNAPPING: usize = 0x0A;
const OFF_RIPPLE: usize = 0x0B;
const OFF_MOTION_SYNC: usize = 0x0C;
const OFF_ACTIVE_STAGE: usize = 0x0D;
const OFF_STAGE_COUNT: usize = 0x0E;
const OFF_STAGES: usize = 0x23;
const STAGE_SIZE: usize = 5;
const OFF_BUTTONS: usize = 0x37;
const BUTTON_SIZE: usize = 7;
const OFF_GLASS_MODE: usize = 0x6F;

const FILTER_SLAMCLICK: u8 = 0x01;
const FILTER_MOTION_JITTER: u8 = 0x10;

const DEBOUNCE_SPDT_SPEED: u8 = 0xF1;
const DEBOUNCE_SPDT_SAFE: u8 = 0xF0;

/// Physical buttons in the device's mapping table order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left = 0,
    Right = 1,
    Middle = 2,
    Forward = 3,
    Back = 4,
    /// Bottom CPI button; the original tool does not offer to remap it.
    #[allow(dead_code)]
    Cpi = 5,
    WheelUp = 6,
    WheelDown = 7,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PollingRate {
    /// 250/500 Hz are not offered by the original tool; same 8 kHz divisor scheme (32/16).
    Hz250,
    Hz500,
    Hz1000,
    Hz2000,
    Hz4000,
    Hz8000,
}

impl PollingRate {
    pub const ALL: [PollingRate; 6] = [Self::Hz250, Self::Hz500, Self::Hz1000, Self::Hz2000, Self::Hz4000, Self::Hz8000];

    pub fn label(self) -> &'static str {
        match self {
            Self::Hz250 => "250Hz",
            Self::Hz500 => "500Hz",
            Self::Hz1000 => "1000Hz",
            Self::Hz2000 => "2000Hz",
            Self::Hz4000 => "4000Hz",
            Self::Hz8000 => "8000Hz",
        }
    }

    /// The device stores the 8 kHz interval divisor.
    fn to_raw(self) -> u8 {
        match self {
            Self::Hz250 => 32,
            Self::Hz500 => 16,
            Self::Hz1000 => 8,
            Self::Hz2000 => 4,
            Self::Hz4000 => 2,
            Self::Hz8000 => 1,
        }
    }

    fn from_raw(raw: u8) -> Self {
        match raw {
            32 => Self::Hz250,
            16 => Self::Hz500,
            8 => Self::Hz1000,
            4 => Self::Hz2000,
            2 => Self::Hz4000,
            _ => Self::Hz8000,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lod {
    Mm1,
    Mm2,
}

impl Lod {
    pub const ALL: [Lod; 2] = [Self::Mm1, Self::Mm2];

    pub fn label(self) -> &'static str {
        match self {
            Self::Mm1 => "1mm",
            Self::Mm2 => "2mm",
        }
    }
}

/// Main-switch mode for the left/right buttons. `Off` uses the debounce time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpdtMode {
    Off,
    GxSpeed,
    GxSafe,
}

impl SpdtMode {
    pub const ALL: [SpdtMode; 3] = [Self::Off, Self::GxSpeed, Self::GxSafe];

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "OFF",
            Self::GxSpeed => "GX Speed Mode",
            Self::GxSafe => "GX Safe Mode",
        }
    }
}

pub const MOUSE_LEFT: u8 = 0x01;
pub const MOUSE_RIGHT: u8 = 0x02;
pub const MOUSE_MIDDLE: u8 = 0x04;
pub const MOUSE_BACK: u8 = 0x08;
pub const MOUSE_FORWARD: u8 = 0x10;

pub const MOD_CTRL: u8 = 0x01;
pub const MOD_SHIFT: u8 = 0x02;
pub const MOD_ALT: u8 = 0x04;
pub const MOD_WIN: u8 = 0x08;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Media {
    PlayPause,
    Next,
    Previous,
    Mute,
    VolumeUp,
    VolumeDown,
    Browser,
    Explorer,
}

impl Media {
    pub const ALL: [Media; 8] = [
        Self::PlayPause,
        Self::Next,
        Self::Previous,
        Self::Mute,
        Self::VolumeUp,
        Self::VolumeDown,
        Self::Browser,
        Self::Explorer,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::PlayPause => "PLAY/PAUSE",
            Self::Next => "NEXT",
            Self::Previous => "PREVIOUS",
            Self::Mute => "MUTE",
            Self::VolumeUp => "VOLUME UP",
            Self::VolumeDown => "VOLUME DOWN",
            Self::Browser => "BROWSER",
            Self::Explorer => "EXPLORER",
        }
    }

    /// (type, code, param) as stored in a mapping entry.
    fn encode(self) -> (u8, u8, u16) {
        match self {
            Self::PlayPause => (0x20, 0xCD, 0),
            Self::Next => (0x20, 0xB5, 0),
            Self::Previous => (0x20, 0xB6, 0),
            Self::Mute => (0x20, 0xE2, 0),
            Self::VolumeUp => (0x20, 0xE9, 0),
            Self::VolumeDown => (0x20, 0xEA, 0),
            Self::Browser => (0x18, 0x96, 1),
            Self::Explorer => (0x18, 0x94, 1),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonAction {
    Mouse(u8),
    ScrollUp,
    ScrollDown,
    Keyboard { modifiers: u8, key: u16 },
    Media(Media),
    CpiLoop,
    FixedCpi { x: u16, y: u16 },
    Disable,
    /// An entry this tool does not know how to edit; kept byte-for-byte.
    Raw([u8; 6]),
}

impl ButtonAction {
    fn decode(b: &[u8]) -> Self {
        let p1 = u16::from_le_bytes([b[2], b[3]]);
        let p2 = u16::from_le_bytes([b[4], b[5]]);
        match (b[0], b[1]) {
            (0x00, m @ (MOUSE_LEFT | MOUSE_RIGHT | MOUSE_MIDDLE | MOUSE_BACK | MOUSE_FORWARD)) => {
                Self::Mouse(m)
            }
            (0x01, 0x01) => Self::ScrollUp,
            (0x01, 0xFF) => Self::ScrollDown,
            (0x02, m) => Self::Keyboard { modifiers: m, key: p1 },
            (0x09, 0xF1) => Self::CpiLoop,
            (0x0C, _) => Self::FixedCpi { x: p1, y: p2 },
            (0xFF, _) => Self::Disable,
            (t, c) => Media::ALL
                .into_iter()
                .find(|m| {
                    let (mt, mc, mp) = m.encode();
                    mt == t && mc == c && mp == p1
                })
                .map(Self::Media)
                .unwrap_or_else(|| Self::Raw([b[0], b[1], b[2], b[3], b[4], b[5]])),
        }
    }

    fn encode(self) -> [u8; 6] {
        let (t, c, p1, p2) = match self {
            Self::Mouse(m) => (0x00, m, 0, 0),
            Self::ScrollUp => (0x01, 0x01, 0, 0),
            Self::ScrollDown => (0x01, 0xFF, 0, 0),
            Self::Keyboard { modifiers, key } => (0x02, modifiers, key, 0),
            Self::Media(m) => {
                let (t, c, p) = m.encode();
                (t, c, p, 0)
            }
            Self::CpiLoop => (0x09, 0xF1, 0, 0),
            Self::FixedCpi { x, y } => (0x0C, 0x00, x, y),
            Self::Disable => (0xFF, 0x00, 0, 0),
            Self::Raw(raw) => return raw,
        };
        let [p1l, p1h] = p1.to_le_bytes();
        let [p2l, p2h] = p2.to_le_bytes();
        [t, c, p1l, p1h, p2l, p2h]
    }

    pub fn label(self) -> String {
        match self {
            Self::Mouse(MOUSE_LEFT) => "LEFT CLICK".into(),
            Self::Mouse(MOUSE_RIGHT) => "RIGHT CLICK".into(),
            Self::Mouse(MOUSE_MIDDLE) => "MIDDLE CLICK".into(),
            Self::Mouse(MOUSE_FORWARD) => "FORWARD".into(),
            Self::Mouse(MOUSE_BACK) => "BACK".into(),
            Self::Mouse(m) => format!("MOUSE 0x{m:02X}"),
            Self::ScrollUp => "SCROLL UP".into(),
            Self::ScrollDown => "SCROLL DOWN".into(),
            Self::Keyboard { modifiers, key } => crate::keys::combo_label(modifiers, key),
            Self::Media(m) => m.label().into(),
            Self::CpiLoop => "CPI LOOP".into(),
            Self::FixedCpi { x, y } if x == y => format!("CPI: {x}"),
            Self::FixedCpi { x, y } => format!("X: {x}, Y: {y}"),
            Self::Disable => "DISABLE".into(),
            Self::Raw(raw) => format!("UNKNOWN {:02X} {:02X}", raw[0], raw[1]),
        }
    }
}

/// Snaps a CPI value to the 50-step grid the original sliders use.
/// Like the original (FUN_0040b7d0), only a remainder above 25 rounds up.
pub fn snap_cpi(value: u32) -> u16 {
    let v = value.clamp(CPI_MIN as u32, CPI_MAX as u32);
    let step = CPI_STEP as u32;
    let mut snapped = v / step;
    if v % step > step / 2 {
        snapped += 1;
    }
    (snapped * step).clamp(CPI_MIN as u32, CPI_MAX as u32) as u16
}

/// The 1024-byte configuration block exchanged with report 0xA0.
#[derive(Clone, PartialEq, Eq)]
pub struct Config {
    data: [u8; CFG_DATA_LEN],
}

impl Default for Config {
    /// Defaults from the original tool (FUN_00412380).
    fn default() -> Self {
        let mut c = Config { data: [0; CFG_DATA_LEN] };
        c.data[OFF_POLLING] = 1;
        c.data[OFF_FILTERS] = FILTER_SLAMCLICK | FILTER_MOTION_JITTER;
        c.data[OFF_LOD] = 1;
        c.data[OFF_ACTIVE_STAGE] = 2;
        c.data[OFF_STAGE_COUNT] = 4;
        for (i, cpi) in [400, 800, 1600, 3200].into_iter().enumerate() {
            c.set_stage_cpi(i, cpi, cpi);
        }
        let defaults = [
            ButtonAction::Mouse(MOUSE_LEFT),
            ButtonAction::Mouse(MOUSE_RIGHT),
            ButtonAction::Mouse(MOUSE_MIDDLE),
            ButtonAction::Mouse(MOUSE_FORWARD),
            ButtonAction::Mouse(MOUSE_BACK),
            ButtonAction::CpiLoop,
            ButtonAction::ScrollUp,
            ButtonAction::ScrollDown,
        ];
        for (i, action) in defaults.into_iter().enumerate() {
            let off = OFF_BUTTONS + i * BUTTON_SIZE;
            c.data[off..off + 6].copy_from_slice(&action.encode());
            c.data[off + 6] = 8;
        }
        c
    }
}

impl Config {
    pub fn from_data(data: &[u8]) -> Option<Self> {
        let data: [u8; CFG_DATA_LEN] = data.get(..CFG_DATA_LEN)?.try_into().ok()?;
        Some(Config { data })
    }

    pub fn data(&self) -> &[u8; CFG_DATA_LEN] {
        &self.data
    }

    pub fn settings_eq(&self, other: &Config) -> bool {
        self.data[..SETTINGS_LEN] == other.data[..SETTINGS_LEN]
    }

    fn flag(&self, off: usize) -> bool {
        self.data[off] == 1
    }

    fn set_flag(&mut self, off: usize, on: bool) {
        self.data[off] = on as u8;
    }

    fn u16_at(&self, off: usize) -> u16 {
        u16::from_le_bytes([self.data[off], self.data[off + 1]])
    }

    fn set_u16_at(&mut self, off: usize, v: u16) {
        self.data[off..off + 2].copy_from_slice(&v.to_le_bytes());
    }

    pub fn polling_rate(&self) -> PollingRate {
        PollingRate::from_raw(self.data[OFF_POLLING])
    }
    pub fn set_polling_rate(&mut self, rate: PollingRate) {
        self.data[OFF_POLLING] = rate.to_raw();
    }

    pub fn slamclick_filter(&self) -> bool {
        self.data[OFF_FILTERS] & FILTER_SLAMCLICK != 0
    }
    pub fn set_slamclick_filter(&mut self, on: bool) {
        self.set_filter_bit(FILTER_SLAMCLICK, on);
    }
    pub fn motion_jitter_filter(&self) -> bool {
        self.data[OFF_FILTERS] & FILTER_MOTION_JITTER != 0
    }
    pub fn set_motion_jitter_filter(&mut self, on: bool) {
        self.set_filter_bit(FILTER_MOTION_JITTER, on);
    }
    fn set_filter_bit(&mut self, bit: u8, on: bool) {
        // The original only ever writes these two bits and clears the rest.
        let mut v = self.data[OFF_FILTERS] & (FILTER_SLAMCLICK | FILTER_MOTION_JITTER);
        if on {
            v |= bit;
        } else {
            v &= !bit;
        }
        self.data[OFF_FILTERS] = v;
    }

    pub fn lod(&self) -> Lod {
        if self.data[OFF_LOD] == 2 {
            Lod::Mm2
        } else {
            Lod::Mm1
        }
    }
    pub fn set_lod(&mut self, lod: Lod) {
        self.data[OFF_LOD] = match lod {
            Lod::Mm1 => 1,
            Lod::Mm2 => 2,
        };
    }

    pub fn angle_snapping(&self) -> bool {
        self.flag(OFF_ANGLE_SNAPPING)
    }
    pub fn set_angle_snapping(&mut self, on: bool) {
        self.set_flag(OFF_ANGLE_SNAPPING, on);
    }
    pub fn ripple_control(&self) -> bool {
        self.flag(OFF_RIPPLE)
    }
    pub fn set_ripple_control(&mut self, on: bool) {
        self.set_flag(OFF_RIPPLE, on);
    }
    pub fn motion_sync(&self) -> bool {
        self.flag(OFF_MOTION_SYNC)
    }
    pub fn set_motion_sync(&mut self, on: bool) {
        self.set_flag(OFF_MOTION_SYNC, on);
    }
    pub fn glass_mode(&self) -> bool {
        self.flag(OFF_GLASS_MODE)
    }
    pub fn set_glass_mode(&mut self, on: bool) {
        self.set_flag(OFF_GLASS_MODE, on);
    }

    pub fn active_stage(&self) -> usize {
        self.data[OFF_ACTIVE_STAGE] as usize
    }

    pub fn stage_count(&self) -> usize {
        (self.data[OFF_STAGE_COUNT] as usize).clamp(1, STAGES)
    }
    pub fn set_stage_count(&mut self, n: usize) {
        self.data[OFF_STAGE_COUNT] = n.clamp(1, STAGES) as u8;
    }

    /// (x, y) CPI of a stage, snapped the way the original UI displays it.
    pub fn stage_cpi(&self, stage: usize) -> (u16, u16) {
        let off = OFF_STAGES + stage * STAGE_SIZE;
        (snap_cpi(self.u16_at(off + 1) as u32), snap_cpi(self.u16_at(off + 3) as u32))
    }
    pub fn set_stage_cpi(&mut self, stage: usize, x: u16, y: u16) {
        let off = OFF_STAGES + stage * STAGE_SIZE;
        self.data[off] = (x != y) as u8;
        self.set_u16_at(off + 1, x);
        self.set_u16_at(off + 3, y);
    }
    /// True when any stage stores independent X/Y values.
    pub fn any_stage_split(&self) -> bool {
        (0..STAGES).any(|s| {
            let (x, y) = self.stage_cpi(s);
            x != y
        })
    }

    pub fn button(&self, b: Button) -> ButtonAction {
        let off = OFF_BUTTONS + b as usize * BUTTON_SIZE;
        ButtonAction::decode(&self.data[off..off + 6])
    }
    pub fn set_button(&mut self, b: Button, action: ButtonAction) {
        let off = OFF_BUTTONS + b as usize * BUTTON_SIZE;
        self.data[off..off + 6].copy_from_slice(&action.encode());
    }

    /// Left-handed mode is the right button emitting a left click.
    pub fn left_handed(&self) -> bool {
        self.button(Button::Right) == ButtonAction::Mouse(MOUSE_LEFT)
    }

    fn debounce_raw(&self, b: Button) -> u8 {
        self.data[OFF_BUTTONS + b as usize * BUTTON_SIZE + 6]
    }
    fn set_debounce_raw(&mut self, b: Button, v: u8) {
        self.data[OFF_BUTTONS + b as usize * BUTTON_SIZE + 6] = v;
    }

    pub fn spdt_mode(&self, b: Button) -> SpdtMode {
        match self.debounce_raw(b) {
            DEBOUNCE_SPDT_SPEED => SpdtMode::GxSpeed,
            DEBOUNCE_SPDT_SAFE => SpdtMode::GxSafe,
            _ => SpdtMode::Off,
        }
    }

    /// Debounce (multiclick filter) in milliseconds; out-of-range values show as 8.
    pub fn debounce_ms(&self, b: Button) -> u8 {
        match self.debounce_raw(b) {
            v if v <= DEBOUNCE_MAX => v,
            _ => 8,
        }
    }

    pub fn set_debounce(&mut self, b: Button, mode: SpdtMode, ms: u8) {
        let raw = match mode {
            SpdtMode::Off => ms.min(DEBOUNCE_MAX),
            SpdtMode::GxSpeed => DEBOUNCE_SPDT_SPEED,
            SpdtMode::GxSafe => DEBOUNCE_SPDT_SAFE,
        };
        self.set_debounce_raw(b, raw);
    }
}

/// Builds a 64-byte command report.
pub fn command_report(cmd: u8) -> [u8; CMD_REPORT_LEN] {
    let mut buf = [0u8; CMD_REPORT_LEN];
    buf[0] = CMD_REPORT_ID;
    buf[1] = cmd;
    buf
}

/// Builds the 1041-byte write-config report.
///
/// The original (FUN_00404bd0 via FUN_00404d20) rebuilds the block from its settings
/// struct: only `data[0]` and `data[5..0x70]` are sent, every other byte is zero.
pub fn write_config_report(cfg: &Config) -> Vec<u8> {
    let mut buf = vec![0u8; CFG_REPORT_LEN];
    buf[0] = CFG_REPORT_ID;
    buf[1] = CMD_WRITE_CONFIG;
    let data = &mut buf[CFG_HEADER_LEN..CFG_HEADER_LEN + CFG_DATA_LEN];
    data[0] = cfg.data()[0];
    data[5..SETTINGS_LEN].copy_from_slice(&cfg.data()[5..SETTINGS_LEN]);
    buf
}

/// Parses the firmware version from a command 0x02 response, e.g. `24 01` -> "V1.24".
pub fn parse_firmware_version(resp: &[u8]) -> Option<String> {
    let raw = u16::from_le_bytes([*resp.get(17)?, *resp.get(18)?]);
    // The original prints the value's hex digits as a decimal number / 100.
    let digits: u32 = format!("{raw:x}").parse().ok()?;
    Some(format!("V{:.2}", digits as f32 / 100.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device_snapshot() -> Config {
        let report = include_bytes!("../baseline.bin");
        Config::from_data(&report[CFG_HEADER_LEN..]).unwrap()
    }

    #[test]
    fn decodes_captured_config() {
        let c = device_snapshot();
        assert_eq!(c.polling_rate(), PollingRate::Hz8000);
        assert_eq!(c.lod(), Lod::Mm1);
        assert_eq!(c.stage_count(), 1);
        assert_eq!(c.stage_cpi(0), (1600, 1600));
        assert_eq!(c.stage_cpi(3), (3200, 3200));
        assert_eq!(c.spdt_mode(Button::Left), SpdtMode::GxSpeed);
        assert_eq!(c.debounce_ms(Button::Middle), 8);
        assert_eq!(c.button(Button::Forward), ButtonAction::Mouse(MOUSE_FORWARD));
        assert_eq!(c.button(Button::Cpi), ButtonAction::CpiLoop);
        assert_eq!(c.button(Button::WheelDown), ButtonAction::ScrollDown);
        assert!(!c.left_handed());
    }

    #[test]
    fn actions_round_trip() {
        let mut c = device_snapshot();
        let actions = [
            ButtonAction::Keyboard { modifiers: MOD_CTRL | MOD_SHIFT, key: 0x04 },
            ButtonAction::Media(Media::Browser),
            ButtonAction::Media(Media::Mute),
            ButtonAction::FixedCpi { x: 400, y: 800 },
            ButtonAction::Disable,
        ];
        for a in actions {
            c.set_button(Button::Middle, a);
            assert_eq!(c.button(Button::Middle), a);
        }
    }

    #[test]
    fn stage_split_flag_follows_values() {
        let mut c = Config::default();
        c.set_stage_cpi(1, 800, 1200);
        assert!(c.any_stage_split());
        c.set_stage_cpi(1, 800, 800);
        assert!(!c.any_stage_split());
    }

    #[test]
    fn firmware_version_format() {
        let mut resp = [0u8; 64];
        resp[17] = 0x24;
        resp[18] = 0x01;
        assert_eq!(parse_firmware_version(&resp).as_deref(), Some("V1.24"));
    }

    #[test]
    fn write_report_layout() {
        let r = write_config_report(&Config::default());
        assert_eq!(r.len(), CFG_REPORT_LEN);
        assert_eq!(&r[..2], &[0xA0, 0x11]);
        assert_eq!(r[CFG_HEADER_LEN + OFF_POLLING], 1);
    }

    #[test]
    fn write_report_sends_only_mapped_bytes() {
        let mut data = [0xEEu8; CFG_DATA_LEN];
        data[..SETTINGS_LEN].copy_from_slice(&device_snapshot().data()[..SETTINGS_LEN]);
        let r = write_config_report(&Config::from_data(&data).unwrap());
        let sent = &r[CFG_HEADER_LEN..];
        assert_eq!(&sent[1..5], &[0; 4]);
        assert!(sent[SETTINGS_LEN..].iter().all(|&b| b == 0));
        assert_eq!(&sent[5..SETTINGS_LEN], &data[5..SETTINGS_LEN]);
    }

    #[test]
    fn baseline_write_matches_capture() {
        // baseline.bin is a write report; rebuilding it from its own data must be byte-identical.
        let report = include_bytes!("../baseline.bin");
        assert_eq!(write_config_report(&device_snapshot()), report.to_vec());
    }

    #[test]
    fn low_polling_rates_use_8khz_divisor() {
        let mut c = Config::default();
        for (rate, raw) in [(PollingRate::Hz500, 16), (PollingRate::Hz250, 32)] {
            c.set_polling_rate(rate);
            assert_eq!(c.data()[OFF_POLLING], raw);
            assert_eq!(c.polling_rate(), rate);
        }
    }

    #[test]
    fn snap_cpi_rounds_to_grid() {
        assert_eq!(snap_cpi(0), 50);
        assert_eq!(snap_cpi(1624), 1600);
        assert_eq!(snap_cpi(1625), 1600);
        assert_eq!(snap_cpi(1626), 1650);
        assert_eq!(snap_cpi(60000), 26000);
    }
}
