//! HID keyboard usages, their display names and mapping from egui keys.

use crate::protocol::{MOD_ALT, MOD_CTRL, MOD_SHIFT, MOD_WIN};

/// (HID usage, name) for every key the original tool could assign.
pub const KEYS: &[(u16, &str)] = &[
    (0x04, "A"), (0x05, "B"), (0x06, "C"), (0x07, "D"), (0x08, "E"), (0x09, "F"),
    (0x0A, "G"), (0x0B, "H"), (0x0C, "I"), (0x0D, "J"), (0x0E, "K"), (0x0F, "L"),
    (0x10, "M"), (0x11, "N"), (0x12, "O"), (0x13, "P"), (0x14, "Q"), (0x15, "R"),
    (0x16, "S"), (0x17, "T"), (0x18, "U"), (0x19, "V"), (0x1A, "W"), (0x1B, "X"),
    (0x1C, "Y"), (0x1D, "Z"),
    (0x1E, "1"), (0x1F, "2"), (0x20, "3"), (0x21, "4"), (0x22, "5"), (0x23, "6"),
    (0x24, "7"), (0x25, "8"), (0x26, "9"), (0x27, "0"),
    (0x28, "Enter"), (0x29, "Esc"), (0x2A, "Back"), (0x2B, "Tab"), (0x2C, "Space"),
    (0x2D, "-"), (0x2E, "="), (0x2F, "["), (0x30, "]"), (0x31, "\\"), (0x33, ";"),
    (0x34, "'"), (0x35, "`"), (0x36, ","), (0x37, "."), (0x38, "/"), (0x39, "Caps Lock"),
    (0x3A, "F1"), (0x3B, "F2"), (0x3C, "F3"), (0x3D, "F4"), (0x3E, "F5"), (0x3F, "F6"),
    (0x40, "F7"), (0x41, "F8"), (0x42, "F9"), (0x43, "F10"), (0x44, "F11"), (0x45, "F12"),
    (0x46, "Print Screen"), (0x47, "Scroll Lock"), (0x48, "Pause"), (0x49, "Ins"),
    (0x4A, "Home"), (0x4B, "Page Up"), (0x4C, "Del"), (0x4D, "End"), (0x4E, "Page Down"),
    (0x4F, "Right Arrow"), (0x50, "Left Arrow"), (0x51, "Down Arrow"), (0x52, "Up Arrow"),
    (0x53, "Num Lock"), (0x54, "Num /"), (0x55, "Num *"), (0x56, "Num -"), (0x57, "Num +"),
    (0x59, "Num 1"), (0x5A, "Num 2"), (0x5B, "Num 3"), (0x5C, "Num 4"), (0x5D, "Num 5"),
    (0x5E, "Num 6"), (0x5F, "Num 7"), (0x60, "Num 8"), (0x61, "Num 9"), (0x62, "Num 0"),
    (0x63, "Num ."), (0x65, "Application"),
    (0x68, "F13"), (0x69, "F14"), (0x6A, "F15"), (0x6B, "F16"), (0x6C, "F17"), (0x6D, "F18"),
    (0x6E, "F19"), (0x6F, "F20"), (0x70, "F21"), (0x71, "F22"), (0x72, "F23"), (0x73, "F24"),
    (0x80, "Volume Up"), (0x81, "Volume Down"),
    (0xE0, "Left Control"), (0xE1, "Left Shift"), (0xE2, "Left Alt"), (0xE3, "Left Window"),
    (0xE4, "Right Control"), (0xE5, "Right Shift"), (0xE6, "Right Alt"), (0xE7, "Right Window"),
];

pub fn key_name(usage: u16) -> String {
    KEYS.iter()
        .find(|(u, _)| *u == usage)
        .map(|(_, n)| n.to_string())
        .unwrap_or_else(|| format!("Key 0x{usage:02X}"))
}

pub fn combo_label(modifiers: u8, key: u16) -> String {
    let mut s = String::new();
    for (bit, name) in [(MOD_SHIFT, "Shift+"), (MOD_CTRL, "Ctrl+"), (MOD_WIN, "Win+"), (MOD_ALT, "Alt+")] {
        if modifiers & bit != 0 {
            s.push_str(name);
        }
    }
    if key != 0 {
        s.push_str(&key_name(key));
    }
    s
}

/// Maps a key pressed in the UI to its HID usage.
pub fn usage_from_egui(key: egui::Key) -> Option<u16> {
    let name = key.name();
    if name.len() == 1 {
        let c = name.as_bytes()[0];
        match c {
            b'A'..=b'Z' => return Some(0x04 + (c - b'A') as u16),
            b'1'..=b'9' => return Some(0x1E + (c - b'1') as u16),
            b'0' => return Some(0x27),
            _ => {}
        }
    }
    if let Some(n) = name.strip_prefix('F').and_then(|n| n.parse::<u16>().ok()) {
        return match n {
            1..=12 => Some(0x3A + n - 1),
            13..=24 => Some(0x68 + n - 13),
            _ => None,
        };
    }
    Some(match name {
        "Enter" => 0x28,
        "Escape" => 0x29,
        "Backspace" => 0x2A,
        "Tab" => 0x2B,
        "Space" => 0x2C,
        "Minus" => 0x2D,
        "Equals" | "Plus" => 0x2E,
        "OpenBracket" => 0x2F,
        "CloseBracket" => 0x30,
        "Backslash" | "Pipe" => 0x31,
        "Semicolon" | "Colon" => 0x33,
        "Quote" => 0x34,
        "Backtick" => 0x35,
        "Comma" => 0x36,
        "Period" => 0x37,
        "Slash" | "Questionmark" => 0x38,
        "Insert" => 0x49,
        "Home" => 0x4A,
        "PageUp" => 0x4B,
        "Delete" => 0x4C,
        "End" => 0x4D,
        "PageDown" => 0x4E,
        "Right" => 0x4F,
        "Left" => 0x50,
        "Down" => 0x51,
        "Up" => 0x52,
        _ => return None,
    })
}
