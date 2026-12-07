<p align="center"><img src="assets/AkariLogo-dark.png" width="120" alt="Akari logo"></p>

# Akari Tune

Configuration app for the **Endgame Gear OP1 8K**, for Windows and Linux. It is an unofficial,
independent project and is not affiliated with Endgame Gear. It matches the behaviour of the
vendor's `Endgame_Gear_OP1_8k_Configuration_Tool_V1.12.exe`, adds Akari branding and a dark theme,
and shows an explanation for every option when you hover over it. Features:

* **Info**: firmware version, software version, Factory Reset
* **Basic Settings**: LOD (1mm/2mm), Angle Snapping, Ripple Control, 1–4 CPI levels,
  X/Y Settings (independent X/Y), CPI 50–26000 in steps of 50
* **Advanced Settings**: Motion Sync, Polling Rate (250–8000Hz; 250/500Hz are additions not in the original), Slamclick Filter,
  Motion Jitter Filter, Glass Mode, multiclick filter 0–25 ms per button,
  SPDT mode (OFF / GX Speed / GX Safe) for left/right
* **Button Mapping**: Left-handed Mode; remap Right/Middle/Forward/Back/Wheel Up/Wheel Down
  to mouse buttons, keyboard key + modifiers, CPI LOOP, FIXED CPI, media keys or DISABLE
* **APPLY** is enabled only when settings differ from the mouse; hot-plug is detected.

## Download

<p align="center">
  <a href="https://github.com/isleap9/akari-tune/releases/latest/download/akari-tune-windows-x64-setup.exe"><img src="https://img.shields.io/badge/Download-Windows%20Installer-E81E2A?style=for-the-badge&logo=windows" alt="Download the Windows installer"></a>
  <a href="https://github.com/isleap9/akari-tune/releases/latest/download/akari-tune-windows-x64.zip"><img src="https://img.shields.io/badge/Download-Windows%20Portable-3A3B40?style=for-the-badge&logo=windows" alt="Download the portable Windows zip"></a>
  <a href="https://github.com/isleap9/akari-tune/releases/latest/download/akari-tune-linux-x64.tar.gz"><img src="https://img.shields.io/badge/Download-Linux-3A3B40?style=for-the-badge&logo=linux&logoColor=white" alt="Download for Linux"></a>
</p>

### Windows

* **Installer (recommended)**: run `akari-tune-windows-x64-setup.exe`. It installs for your
  user only, so it needs no admin rights. It adds a Start Menu shortcut (and optionally a desktop
  one) and shows up in *Settings → Apps* for uninstalling.
* **Portable**: extract `akari-tune-windows-x64.zip` and run `AkariTune.exe`. Nothing is installed.

> **"Windows protected your PC"?** Akari Tune isn't code-signed yet, so Windows SmartScreen
> warns about new downloads. Click **More info**, then **Run anyway**. The app is open source and
> every release is built by GitHub Actions directly from this repository.

### Linux

Extract `akari-tune-linux-x64.tar.gz`, then run `sudo ./install.sh` in that folder. It installs
the app, a udev rule so it works without root, and a menu entry.

All versions are on the [Releases](https://github.com/isleap9/akari-tune/releases) page.

## Build from source

```
cargo run --release
```

On Linux, first install `libudev-dev libxkbcommon-dev libgl1-mesa-dev libxcursor-dev libxrandr-dev
libxi-dev libwayland-dev` (Debian/Ubuntu names).

A release is published automatically when a `v*` tag is pushed (for example `git tag v0.1.0 && git push --tags`).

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

Full notes (HID interfaces, UI rules, unsolicited reports, firmware updater):
[docs/reverse-engineering.md](docs/reverse-engineering.md).

## Linux notes

The app needs read/write access to the mouse's hidraw device. `install.sh` installs
[`packaging/linux/70-akari-tune.rules`](packaging/linux/70-akari-tune.rules), which grants it to
the logged-in user. To install the rule by hand:

```
sudo cp packaging/linux/70-akari-tune.rules /etc/udev/rules.d/
sudo udevadm control --reload && sudo udevadm trigger
```
