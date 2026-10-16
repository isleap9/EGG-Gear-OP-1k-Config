# Endgame Gear OP1 8K Configuration Tool (Rust rebuild)

Unofficial cross-platform Rust/egui port of `Endgame_Gear_OP1_8k_Configuration_Tool_V1.12.exe`,
with a dark theme. Features match the original:

* **Info**: firmware version, software version, Factory Reset
* **Basic Settings**: LOD (1mm/2mm), Angle Snapping, Ripple Control, 1–4 CPI levels,
  X/Y Settings (independent X/Y), CPI 50–26000 in steps of 50
* **Advanced Settings**: Motion Sync, Polling Rate (250–8000Hz; 250/500Hz are additions not in the original), Slamclick Filter,
  Motion Jitter Filter, Glass Mode, multiclick filter 0–25 ms per button,
  SPDT mode (OFF / GX Speed / GX Safe) for left/right
* **Button Mapping**: Left-handed Mode; remap Right/Middle/Forward/Back/Wheel Up/Wheel Down
  to mouse buttons, keyboard key + modifiers, CPI LOOP, FIXED CPI, media keys or DISABLE
* **APPLY** is enabled only when settings differ from the mouse; hot-plug is detected.

```
cargo run --release
```

## Protocol (recovered from the V1.12 tool)

* VID/PID `0x3367` / `0x1964`, vendor collection usage page `0xFF01`, usage `2`.
* Command: feature report `0xA1`, 64 bytes `[A1, cmd, 0…]`; read back `[A1, status]`
  (1 = OK, 3 = busy). Commands: `0x02` firmware version, `0x12` read config,
  `0x13` factory reset.
* Config: feature report `0xA0`, 1041 bytes `[A0, 11, 0×14, data[1024]]`.

Config `data` offsets:

| Offset | Meaning |
|---|---|
| 0x05 | polling: 1=8000, 2=4000, 4=2000, 8=1000 Hz (16=500, 32=250 Hz; not offered by the vendor tool) |
| 0x06 | bit0 Slamclick Filter, bit4 Motion Jitter Filter |
| 0x09 | LOD: 1=1mm, 2=2mm |
| 0x0A / 0x0B / 0x0C | Angle Snapping / Ripple Control / Motion Sync |
| 0x0D / 0x0E | active CPI stage / CPI level count |
| 0x23 + 5·i | stage i: `[x≠y, X u16, Y u16]` |
| 0x37 + 7·i | button i (L,R,M,Fwd,Back,CPI,WheelUp,WheelDown): `[type, code, p1 u16, p2 u16, debounce]` |
| 0x6F | Glass Mode |

Button types: `00` mouse mask, `01` wheel (±1), `02` keyboard (code = modifier mask,
p1 = HID usage), `20` consumer usage, `18` AL usage (p1 = high byte), `09 F1` CPI loop,
`0C` fixed CPI (p1 = X, p2 = Y), `FF` disabled. Debounce `F1`/`F0` = SPDT GX Speed/Safe.

## Linux notes

Needs read/write access to the hidraw device: add a udev rule for `3367:1964` or run as root.
