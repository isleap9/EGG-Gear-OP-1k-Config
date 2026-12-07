# Reverse-engineering notes

Sources (not redistributed; `*.exe` is gitignored):

| File | SHA-256 |
|---|---|
| `Endgame_Gear_OP1_8k_Configuration_Tool_V1.12.exe` | `128478d3df9fba11971972aa8beeb8a80592dc31da04546feca6138737127069` |
| `Endgame_Gear_OP1_8k_Firmware_Updater_v1.24.exe` | `54b381fd6ec79eca633b596bda0d017d094250c7be9a49525528905ef690995c` |

Both are 32-bit MFC applications (not installers). Function names below (`FUN_xxxxxxxx`)
are Ghidra 12.1.4 auto-names for the V1.12 configuration tool.

## Reproducing the decompile

```sh
analyzeHeadless <projdir> cfg -import Endgame_Gear_OP1_8k_Configuration_Tool_V1.12.exe \
  -scriptPath tools/ghidra -postScript DumpAll.java out.c -deleteProject
```

`tools/ghidra/DumpAll.java` decompiles every function into one file. Combo-box items are not in the code:
they are in the `RT_DLGINIT` (type 240) resource.

## HID interfaces (from the device's report descriptors)

Interface 1 collections:

| Usage page / usage | Reports | Role |
|---|---|---|
| `0x0001/0x0006` | input ID `0x02` | keyboard (key remaps) |
| `0xFF01/0x0002` | feature `0xA1` (63 B), feature `0xA0` (1040 B) | configuration |
| `0x000C/0x0001` | input ID `0x06` | consumer control (media remaps) |
| `0xFF02/0x0001` | input, no ID, 7 B | vendor input |
| `0xFF02/0x0002` | input, no ID, 63 B | vendor input |

Interface 0 is the mouse (input ID `0x01`).

## Commands

Only four commands exist in the tool: `0x02` firmware version, `0x11` write config (report `0xA0`),
`0x12` read config, `0x13` factory reset. Status byte (index 1) `1` = OK, `3` = busy (poll every
100 ms, up to 1 s). `SetFeature` failures with Win32 errors 0x15/0x17/0x1D/0x57/0x65B are retried 3x
after 50 ms.

* **Write** (`FUN_00404bd0`): the block is rebuilt from the settings struct (`FUN_00404d20`), so only
  `data[0]` and `data[5..0x70]` are sent; everything else is zero. Apply retries up to 3 times with
  sleeps of 300/350/400 ms, then reads report `0xA1` once.
* **Factory reset** (`FUN_004126c0`): send `0x13`, sleep 1100 ms, read `0xA1`, then load the built-in
  defaults (`FUN_00412380`) **without** re-reading the mouse. This port re-reads instead.

## Settings struct ↔ device data

The tool keeps two copies of a 0x7E-byte struct: current (`0x5d0fa0`) and last applied
(`0x5d1a40`). APPLY is enabled when they differ. The UI never writes `data[0]`, `data[7]`,
`data[8]`, `data[0x0D]` (active stage) or `data[0x0F..0x23]`; those are round-tripped. On the test
mouse, `data[0x0F..0x23]` holds four 5-byte entries (`ff ff 00 01 01`, `00 00 ff 01 02`, …),
apparently LED colours per CPI stage.

## UI rules confirmed in the decompile

* LOD template lists `0.7mm / 1mm / 2mm`; `0.7mm` is deleted at start-up, so only 1mm/2mm are offered.
* Motion Sync on: `8000Hz` is removed from the polling list; a selected 8000Hz becomes 4000Hz.
* Glass Mode on: polling list shows `1000Hz` and is disabled; the stored rate is reset to the
  last applied value.
* CPI sliders: positions 1..520 × 50. Stored values are shown rounded to 50, and a remainder of
  exactly 25 rounds **down**.
* Multiclick filter 0..25 ms; values above 25 are shown as 8. SPDT only on left/right.
* Stage X≠Y flag on apply: the original computes stage 4's flag from stage 3's values (a
  copy-paste bug). This port uses each stage's own values.
* Hidden or unused in V1.12: "Surface Calibration", "Apply CPI settings", and a whole LED page
  (LED on/off, effect "Singel color", scroll/logo/DPI LED, RGB). Only three tabs are inserted.

## Unsolicited reports (not needed on the OP1 8K)

A listener thread (`FUN_00411300`) opens the device with `hid_open(0x3367, 0x1964)` (the first
enumerated collection), reads 8-byte input reports, and handles:

* `byte[1] == 0x06`: polling rate changed on the mouse, `byte[2]` = raw rate (1/2/4/8). Both the
  current and applied copies are updated. A raw `1` (8000 Hz) also turns Motion Sync off.
* `byte[1] == 0xB4`: `byte[2]` is formatted into a string and discarded (debug).

Which collection carries these is unconfirmed. The `0xFF02` collections are idle when nothing
changes on the mouse.

**Not implemented on purpose:** the OP1 8K has no on-device way to change the polling rate, so
this message is never triggered on this model; it is probably shared code from another model. The
CPI button changes the active stage, but the original does not listen for that either.

## Firmware updater v1.24

Codename "K26". It carries four encrypted 66,560-byte images as `FWFILE` resources 133/135/137/140.
The flow is: switch to the bootloader ("bldr"), send blocks, then send "complete". The images are
high-entropy, so they are most likely decrypted on the device. Firmware updating is out of scope
for now.
