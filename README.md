<div align="center">
  <img src="docs/images/atk_logo_1024.png" alt="OpenATK Logo" width="110" />
  <h1>OpenATK &amp; vxectl</h1>
  <p><strong>Native, ultra-lightweight desktop suite &amp; CLI for ATK / VXE gaming mice</strong></p>

  <p>
    <a href="https://github.com/LilRaime/open-atk/releases/latest"><img src="https://img.shields.io/github/v/release/LilRaime/open-atk?style=flat-square&label=Release&color=2B303A&labelColor=181B21&logo=github&logoColor=ECEEF2" alt="Latest Release" /></a>
    <a href="https://github.com/LilRaime/open-atk/actions/workflows/ci.yml"><img src="https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/LilRaime/open-atk/badges/ci.json&style=flat-square" alt="CI Status" /></a>
    <img src="https://img.shields.io/badge/Rust-1.87%2B-2B303A?style=flat-square&logo=rust&logoColor=ECEEF2&labelColor=181B21" alt="Rust 1.87+" />
    <img src="https://img.shields.io/badge/Platform-Windows%20%C2%B7%20Linux-2B303A?style=flat-square&labelColor=181B21" alt="Platform Windows · Linux" />
    <img src="https://img.shields.io/badge/License-GPL--3.0-2B303A?style=flat-square&labelColor=181B21" alt="License GPL-3.0" />
    <img src="https://img.shields.io/badge/100%25%20Offline-Zero%20Electron-2B303A?style=flat-square&labelColor=181B21" alt="100% Offline" />
  </p>

  <p>
    <a href="#download">Download</a> •
    <a href="#graphical-desktop-suite-open-atk">Desktop GUI</a> •
    <a href="#vxectl">vxectl CLI</a> •
    <a href="#linux-support">Linux Setup</a> •
    <a href="#building-from-source">Build from Source</a> •
    <a href="#docs">Docs</a>
  </p>
</div>

> [!IMPORTANT]
> **Disclaimer:** This project is an independent, community-driven open-source software suite and is **NOT an official product of ATK or VXE**. This project has **no affiliation, sponsorship, endorsement, or association whatsoever** with [https://hub.atk.pro/](https://hub.atk.pro/) or [https://www.atk.store/](https://www.atk.store/). All trademarks, product names, logos, and brands belong exclusively to their respective owners.

A cross-platform (Windows & Linux), lightweight configuration suite for **ATK**, **VXE**, and **VGN** gaming mice (Compx / Nordic nRF MCU family) written natively in Rust using userspace USB HID.

The desktop interface uses a monochrome dark-grey visual system with embedded **Inter** typography, adaptive monochrome concentric key hotspots, verified EEPROM writes with automatic retries, multi-device wired USB-C & 2.4 GHz management, and a comprehensive macro editor with system-wide Windows input reproduction.

---

<a id="download"></a>
## Download

Prebuilt archives are published automatically on [GitHub Releases](https://github.com/LilRaime/open-atk/releases/latest):

| Platform | Archive | Quick Install |
| :--- | :--- | :--- |
| **Windows (x64)** | `open-atk-windows-x64.zip` | Extract and run `.\install.ps1` (installs to `%LOCALAPPDATA%\OpenATK\bin`, adds to `PATH`, creates Start Menu shortcut) |
| **Linux (x64)** | `open-atk-linux-x64.tar.gz` | Extract, run `open-atk` / `vxectl` directly, or grant rootless HID access via `sudo ./vxectl install-udev` (see [Linux Setup](#linux-support)) |

### Supported Hardware Families

| Family | Models | Sensor | Connection | Status |
| :--- | :--- | :--- | :--- | :--- |
| **VXE R1 Series** | R1, R1 SE, R1 SE+, R1 Pro, R1 Pro Max, R1 Ultra | PAW3395SE / PAW3395 | USB-C & 2.4 GHz | **Verified** (`R1SE+`, `R1 Pro Max`) |
| **VGN Dragonfly F1** | F1, F1 Pro, F1 Pro Max, F1 MOBA | PAW3395 | USB-C & 2.4 GHz | Compatible (Compx V1) |
| **ATK Mad R Series** | Mad R, Mad R+, Mad R Major, Mad R Major+ | PAW3395 / PAW3950 | USB-C & 2.4 GHz | Compatible (Compx V1) |
| **ATK Blazing Sky F1 / X1** | F1 / X1 (Pro, Pro Max, Ultra, Ultimate, Extreme) | PAW3950 / Ultra | USB-C & 2.4 GHz | Experimental (Compx V1, `nRF52840`) |
| **ATK Dragonfly A9** | A9 Ultimate / Ultra / Plus | PAW3950Ultra | USB-C & 2.4 GHz | Experimental (`0xFF05` / `nRF54L15` caveat*) |

*\*Newer `nRF54L15` / Hub V3 revisions (including some A9 Ultimate batches and F1/X1 V2 mice) may expose 64-byte Protocol V2 (`0xFF05`) instead of Compx V1 (`0xFF02`). Run `vxectl probe --json` to check your device safely without writing to EEPROM.*

See [Device Notes & Registers](docs/device-notes.md) for the complete VID/PID, CID/MID, and EEPROM register matrix.

---

## Graphical Desktop Suite: `open-atk`

An ultra-fast, native Rust GUI powered by `egui` / `eframe`: instant startup (< 50 ms), tiny RAM footprint (~30 MB), zero Electron/browser overhead, and 100% offline functionality.

<p align="center">
  <img src="docs/images/open-atk-r1se-black.png" alt="OpenATK Linux Desktop Suite" width="49%" />
  <img src="docs/images/open-atk-r1pm-white.png" alt="OpenATK Windows Suite" width="49%" />
</p>
<p align="center">
  <em>OpenATK running natively on Linux (GNOME desktop integration, VXE R1SE+) and Windows (VXE R1 Pro Max).</em>
</p>

### Quick Start

```bash
# Run GUI directly via Cargo (or specify `--bin open-atk`):
cargo run --release --bin open-atk
# (or simply `cargo run --release`, configured as the default workspace member)
```

Or launch the compiled executable:
- **Windows** (see [Windows Build Guide](#windows)):
  ```powershell
  .\target\release\open-atk.exe
  ```
- **Linux** (see [Linux Build Guide & Dependencies](#linux)):
  ```bash
  ./target/release/open-atk
  ```

> [!TIP]
> Prefer terminal scripts, hotkeys, or headless servers? Run the CLI with `cargo run --release -p vxectl` or explore the [**`vxectl` Command-Line Utility**](#vxectl) section below.

### Key Capabilities

1. **Key Change**
   - Monochrome dark-grey layout with White and Black chassis themes.
   - Adaptive monochrome concentric hotspots (`#14161A` on White, `#E6E7EA` on Black) with direct interactive callout badges for all 6 buttons (Left Button, Middle Key, Right Click, Advance, Back, DPI Cycle).
   - Remapping modal for native mouse actions, **hardware keyboard keys & shortcuts** (USB HID Usage Page `0x07` + modifiers + `"Capture key"`, e.g. `Key: Ctrl+C`, `F13`, `Alt+Tab`, `Win+D`), DPI controls, media utilities (`Vol +/-`, `Mute`, `Play/Pause`, `Next/Prev Track`), or **custom macros**.
   - Button-only `Restore default` with a floating **Undo** toast notification.
2. **Macro Settings & Automation**
   - Real-time sequence recorder (`● Record sequence`) capturing keys, modifiers (`Ctrl`/`Shift`/`Alt`), mouse clicks, and real elapsed delays with inline `WAIT` editing.
   - Add custom keys (`A-Z`, `0-9`, `F1-F12`, `Space`, `Enter`, `Tab`, `Shift`, `Ctrl`, `Alt`, etc.) with customizable down/up events, mouse actions, and millisecond delays.
   - **Trigger Modes**: `Once` (single run), `Hold` (repeat while pressed), and `Toggle` (background loop until clicked again).
   - Automatic local persistence of macros and macro-to-button bindings (`macros.json` in `%APPDATA%\open-atk` / `~/.config/open-atk`) plus native OS file dialogs for `.json` import/export.
   - **System-wide background execution on Windows:** Built-in low-level hook (`WH_MOUSE_LL` + `SendInput`) ensures bound macros trigger reliably in games and apps without locking physical buttons.
3. **DPI Settings**
   - Up to **6 configurable sensitivity stages** (`Add DPI file` / `Delete stage`).
   - Full **50–30,000 DPI** range in 50 DPI steps (and **10–42,000 DPI** with 10-DPI step up to 10,000 on `PAW3950Ultra` sensors) with **separate X / Y axes**.
   - Logarithmic sensitivity slider with per-stage color markers and quick presets (`400`, `800`, `1600`, `3200`).
   - Per-stage indicator color swatches plus a floating custom color picker.
4. **Performance Settings**
   - Receiver polling frequency selection (`125–1000 Hz` on standard 1K dongles and wired USB-C, automatically unlocking `2000 / 4000 / 8000 Hz` on compatible 4K/8K wireless receivers) with latency interval details.
5. **Parameter Settings**
   - **Sensor**: Movement Synchronization, Lift-off Distance (`0.7 mm` on PAW3950, `1 mm`, `2 mm`), optional Sensor Angle Rotation (`-30°..+30°` when supported by firmware), Straight Line Correction, and Ripple Correction.
   - **Buttons**: Key Debounce Delay pills (`0`, `1`, `2`, `4`, `8`, `15`, `20 ms`).
   - **Power & Wireless**: Sleep Time (`30s`, `1m`, `2m`, `3m`, `5m`, `20m`, `25m`, `30m`) and Ultra Long Range mode.
   - **Lighting**: DPI Light Effect (`Close`, `Always on`, `Breathing`) with brightness and speed controls.
6. **Configuration Management**
   - Live summary of onboard parameters loaded from the active mouse.
   - **Onboard Profiles** (`P1`–`P4` + `"Save to flash"`) when reported by the connected mouse.
   - Full profile backup and restore via native OS file dialogs using portable JSON files (100% compatible with `vxectl`).
   - **Factory Reset** for all hardware settings (DPI stages, polling rate, sensor/power, LED, and button bindings) guarded by a confirmation dialog.
7. **System Tray, Diagnostics & Preferences**
   - Single-instance lock (relaunching activates the existing window instead of opening a duplicate process).
   - Smart system tray with live battery tooltip and right-click quick-switch submenus for **DPI Stage** and **Onboard Profile**.
   - Non-blocking autostart on login (`--minimized`) via native Win32 Registry API on Windows and desktop entry support on Linux.
   - Low-battery desktop toast alerts (< 15%).
   - Live diagnostics: battery voltage (mV), charge state, firmware version, CID/MID identity, wireless receiver RF ID, and USB VID/PID.

<details>
<summary><strong>Preview flags for hardware-gated features</strong></summary>

To inspect UI layouts for hardware features your mouse or receiver does not support (preview clicks show a toast and never write unsupported commands to EEPROM):

```powershell
# All features at once (8K + onboard profiles + sensor angle + 0.7mm LOD + PAW3950Ultra)
cargo run --release -- --preview-all

# Individual views
cargo run --release -- --preview-4k
cargo run --release -- --preview-8k
cargo run --release -- --preview-profiles
cargo run --release -- --preview-angle
cargo run --release -- --preview-lod
cargo run --release -- --preview-ultra
```

</details>

<p align="center">
  <img src="docs/images/dpi-settings.png" alt="OpenATK DPI Settings" width="49%" />
  <img src="docs/images/parameters.png" alt="OpenATK Parameter Settings" width="49%" />
</p>
<p align="center">
  <img src="docs/images/config-management.png" alt="OpenATK Configuration Management" width="49%" />
  <img src="docs/images/other-settings.png" alt="OpenATK Other Settings & Diagnostics" width="49%" />
</p>
<p align="center">
  <em>DPI Settings, Parameter Settings, Configuration Management, and Hardware Diagnostics views.</em>
</p>

---

<a id="vxectl"></a>
## Command-Line Utility: `vxectl`

For headless servers, competitive gaming scripts, and terminal power users with multi-device support, styled Unicode cards, ANSI colors, and structured JSON automation.

### 1. List Connected Devices

```bash
vxectl list
```
Displays all connected mice (wired USB-C or 2.4 GHz wireless), their index numbers, connection modes, battery telemetry, and short aliases in styled Unicode cards:
```text
╭── [0] VXE R1SE+ (1 of 2) ───────────────────────── ● Wired USB-C ──╮
│                                                                    │
│  Hardware Identity   : CID 2, MID 32                               │
│  Firmware Version    : v3.15                                       │
│  Battery Telemetry   : [██████████] 100% (Charging)  (4.24 V)      │
│  Target Aliases      : r1se+, r1, r1sep, se+, sep                  │
│                                                                    │
╰────────────────────────────────────────────────────────────────────╯

╭── [1] VXE R1 Pro Max (2 of 2) ─────────────── ● 2.4 GHz Wireless ──╮
│                                                                    │
│  Hardware Identity   : CID 2, MID 27                               │
│  Firmware Version    : v1.21                                       │
│  Battery Telemetry   : [████████░░] 85% (Discharging)  (4.04 V)    │
│  Target Aliases      : r1, r1pm, r1-pm, pm, promax                 │
│                                                                    │
╰────────────────────────────────────────────────────────────────────╯
```

Or query machine-readable device listings in JSON format:
```bash
vxectl list --json
```

### 2. Multi-Device Targeting (`-d` / `--device`)

Target devices by index (`0`, `1`...), model substring, or fast short abbreviations:

```bash
# Query status using short alias:
vxectl -d r1pm battery
vxectl -d r1p status
vxectl -d r1sep set-stage 2
vxectl -d f1pm battery
vxectl -d madr set-polling 1000

# Target by index:
vxectl -d 0 status
vxectl -d 1 battery
```

<details>
<summary><strong>Supported model aliases (<code>-d &lt;ALIAS&gt;</code>)</strong></summary>

| Device Model | Short Aliases (`-d <ALIAS>`) | Additional Aliases | Example Command |
| :--- | :--- | :--- | :--- |
| **VXE R1 Pro Max** | `r1pm`, `pm` | `r1promax`, `r1-pm` | `vxectl -d r1pm battery` |
| **VXE R1 Pro** | `r1p`, `pro` | `r1pro`, `r1-p` | `vxectl -d r1p status` |
| **VXE R1 SE+** | `r1sep`, `sep`, `r1se+`, `se+` | `r1seplus`, `seplus` | `vxectl -d r1sep set-stage 2` |
| **VXE R1 SE** | `r1se`, `se` | `vxer1se` | `vxectl -d r1se status` |
| **VGN Dragonfly F1 Pro Max** | `f1pm` | `f1promax`, `f1-pm`, `dragonfly` | `vxectl -d f1pm battery` |
| **VGN Dragonfly F1 Pro** | `f1p` | `f1pro`, `f1-p`, `dragonfly` | `vxectl -d f1p status` |
| **VGN Dragonfly F1 MOBA** | `f1m`, `moba` | `f1moba` | `vxectl -d f1m status` |
| **ATK Mad R** | `madr`, `mad` | `mad-r`, `atkmadr` | `vxectl -d madr set-polling 1000` |
| **ATK Mad R Major** | `madrm`, `major` | `madrmajor`, `madr-m` | `vxectl -d madrm status` |
| **ATK Mad R+ / Major+** | `madrp`, `madr+` | `madrplus` | `vxectl -d madrp battery` |
| **ATK X1 Pro Max** | `x1pm` | `x1promax`, `atkx1promax` | `vxectl -d x1pm status` |
| **ATK X1 Pro** | `x1p` | `x1pro`, `atkx1pro` | `vxectl -d x1p status` |
| **ATK X1 Ultra / Ultimate** | `x1u` | `x1ultra`, `x1ultimate`, `atkx1ultra` | `vxectl -d x1u battery` |
| **ATK Blazing Sky F1 Ultimate** | `f1u` | `f1ult`, `f1ultimate`, `f1` | `vxectl -d f1u status` |
| **ATK Dragonfly A9 Ultimate** | `a9u`, `a9` | `a9ult`, `a9ultimate`, `dragonfly` | `vxectl -d a9u status` |
| *(Any Device by Index)* | `0`, `1`, `2`... | Slot order in `vxectl list` | `vxectl -d 0 battery` |

</details>

### 3. Comprehensive Device Status

```bash
vxectl status
# Or default shorthand:
vxectl
```
Inspects all connected mice simultaneously with full sensor configuration, active stage markers (`★`), and ANSI color highlights:
```text
╭── [0] VXE R1SE+ (1 of 2) ───────────────────────── ● Wired USB-C ──╮
│                                                                    │
│  Hardware Identity   : CID 2, MID 32                               │
│  USB VID / PID       : 0x3554 / 0xF58F (VXE R1SE+ Wired)           │
│  Firmware Version    : v3.15                                       │
│  Battery Telemetry   : [██████████] 100% (Charging)  (4.25 V)      │
│  Target Aliases      : r1se+, r1, r1sep, se+, sep                  │
│                                                                    │
├─ Performance & Sensor ─────────────────────────────────────────────┤
│  Polling Frequency   : 1000 Hz  (1.0 ms interval)                  │
│  Active DPI Stage    : Stage 2 of 4                                │
│  DPI Stage Table     : [● 800]  [● 800 ★]  [● 800]  [● 950]        │
│  Lift-off Distance   : 1.0 mm (Low / Standard)                     │
│                                                                    │
├─ Advanced Switch & Radio Tuning ───────────────────────────────────┤
│  Debounce Delay      : 8 ms                                        │
│  Movement Sync       : Enabled                                     │
│  Straight Line       : Disabled                                    │
│  Ripple Control      : Disabled                                    │
│  Ultra Long Range    : Disabled                                    │
│  Sleep Timeout       : 1 min                                       │
│  DPI Indicator LED   : Off (Closed)                                │
│                                                                    │
╰───────────────────────────────────────────────── vxectl v0.3.0 ────╯

╭── [1] VXE R1 Pro Max (2 of 2) ─────────────── ● 2.4 GHz Wireless ──╮
│                                                                    │
│  Hardware Identity   : CID 2, MID 27                               │
│  USB VID / PID       : 0x3554 / 0xF58A (Compx Nordic 1K)           │
│  Receiver RF ID      : 01 0F 6B                                    │
│  Firmware Version    : v1.21                                       │
│  Battery Telemetry   : [████████░░] 85% (Discharging)  (4.05 V)    │
│  Target Aliases      : r1, r1pm, r1-pm, pm, promax                 │
│                                                                    │
├─ Performance & Sensor ─────────────────────────────────────────────┤
│  Polling Frequency   : 1000 Hz  (1.0 ms interval)                  │
│  Active DPI Stage    : Stage 3 of 4                                │
│  DPI Stage Table     : [● 800]  [● 800]  [● 800 ★]  [● 800]        │
│  Lift-off Distance   : 1.0 mm (Low / Standard)                     │
│                                                                    │
├─ Advanced Switch & Radio Tuning ───────────────────────────────────┤
│  Debounce Delay      : 8 ms                                        │
│  Movement Sync       : Enabled                                     │
│  Straight Line       : Disabled                                    │
│  Ripple Control      : Disabled                                    │
│  Ultra Long Range    : Disabled                                    │
│  Sleep Timeout       : 1 min                                       │
│  DPI Indicator LED   : Off (Closed)                                │
│                                                                    │
╰───────────────────────────────────────────────── vxectl v0.3.0 ────╯
```

If a wireless mouse is in power-saving sleep mode, `vxectl` detects receiver presence and outputs a standby card:
```text
╭── [1] VXE R1 Pro Max (2 of 2) ───────── ⏾ Standby (Mouse Asleep) ──╮
│                                                                    │
│  Hardware Identity   : CID 2, MID 27                               │
│  Receiver Status     : 2.4 GHz Dongle Online                       │
│  Receiver RF ID      : 01 0F 6B                                    │
│  Device Status       : Deep Sleep / Power Standby                  │
│                                                                    │
│  Note: Move or click the mouse to wake sensor telemetry.           │
│                                                                    │
╰───────────────────────────────────────────────── vxectl v0.3.0 ────╯
```

### 4. Structured JSON Telemetry & Automation (`--json`)

Export full device telemetry in structured JSON for automation scripts, Waybar / Polybar status bars, or Home Assistant integration:

```bash
# Full telemetry of all connected devices:
vxectl status --json

# Telemetry for a specific target device:
vxectl -d r1pm status --json
```

<details>
<summary><strong>View example JSON telemetry output</strong></summary>

```json
[
  {
    "index": 1,
    "model": "VXE R1 Pro Max",
    "connection_mode": "2.4 GHz Wireless",
    "firmware_version": "v1.21",
    "usb_vid": "0x3554",
    "usb_pid": "0xF58A",
    "usb_device": "0x3554 / 0xF58A (Compx Nordic 1K)",
    "receiver_rf_id": "01 0F 6B",
    "is_sleeping": false,
    "hardware_identity": {
      "cid": 2,
      "mid": 27
    },
    "battery": {
      "percentage": 85,
      "charging": false,
      "voltage_mv": 4051,
      "voltage_v": 4.051
    },
    "aliases": ["r1", "r1pm", "r1-pm", "pm", "promax"],
    "polling_rate_hz": 1000,
    "active_stage": 3,
    "stage_count": 4,
    "dpi_stages": [
      { "stage": 1, "dpi_x": 800, "dpi_y": 800, "rgb": "#9B5DE5", "active": false },
      { "stage": 2, "dpi_x": 800, "dpi_y": 800, "rgb": "#FFFFFF", "active": false },
      { "stage": 3, "dpi_x": 800, "dpi_y": 800, "rgb": "#0084FF", "active": true },
      { "stage": 4, "dpi_x": 800, "dpi_y": 800, "rgb": "#FF00FF", "active": false }
    ],
    "tuning": {
      "lod_mm": 1.0,
      "debounce_ms": 8,
      "motion_sync": true,
      "straight_line": false,
      "ripple_control": false,
      "ultra_long_range": false,
      "dpi_light_effect": "Off (Closed)",
      "sleep_timeout_sec": 60
    }
  }
]
```

</details>

### 5. Battery Telemetry

```bash
vxectl battery
# 85% (Discharging, 4.05 V)

vxectl battery --json
# {"model": "VXE R1 Pro Max", "percentage": 85, "charging": false, "voltage_mv": 4051}
```

### 6. Switch DPI Stage

```bash
# Query active stage:
vxectl set-stage

# Activate Stage 2:
vxectl set-stage 2
```

### 7. Configure Stage DPI

```bash
# Set 1600 DPI on Stage 2:
vxectl set-dpi 2 1600

# Set independent X and Y axis DPI:
vxectl set-dpi 2 1600 --y 1200
```

### 8. Polling Rate

```bash
# Query current polling frequency:
vxectl set-polling

# Set 1000 Hz:
vxectl set-polling 1000
```

### 9. Sensor & Switch Advanced Tuning

```bash
# Query or set Lift-off Distance (0.7 on PAW3950, 1 = 1.0mm, 2 = 2.0mm):
vxectl set-lod
vxectl set-lod 1
vxectl set-lod 0.7

# Switch active onboard memory profile (1..4) and flush to flash:
vxectl set-profile 2
vxectl commit

# Query or set Sensor Angle Rotation (-30..+30 deg, or on/off):
vxectl set-angle -10
vxectl set-angle off

# Remap a mouse button to a standard action, media key, or hardware keyboard shortcut:
vxectl set-button back "Key: Ctrl+C"
vxectl set-button forward "Key: F13"
vxectl set-button dpi "Next Track"
vxectl set-button back default

# Query or set Debounce Delay (0 to 20 ms):
vxectl set-debounce
vxectl set-debounce 4

# Toggle or set Motion Sync (on / off / true / false):
vxectl set-motionsync
vxectl set-motionsync on

# Toggle Straight Line correction:
vxectl set-straightline on

# Toggle Ripple Control:
vxectl set-ripple on

# Toggle Ultra Long Range wireless mode:
vxectl set-longrange on

# Set Sleep Timeout (30s, 1m, 2m, 3m, 5m, 20m, 25m, 30m):
vxectl set-sleep 5m

# Set DPI Indicator LED (off, steady, breathing):
vxectl set-dpilight breathing

# Live terminal monitor (refreshes every 2s by default):
vxectl watch
vxectl watch --interval 5
```

### 10. Profile Backup & Restore (`export` / `import`)

```bash
# Export active onboard configuration to a portable JSON file:
vxectl export my_mouse_backup.json

# Restore configuration to the mouse:
vxectl import my_mouse_backup.json
```

### 11. Hardware Diagnostics (`probe`)

Inspect all enumerated `0x3554` / `0x373B` USB HID collections (including unsupported `0xFF05` Protocol V2 candidates) and read raw Compx V1 telemetry without writing a single byte to device EEPROM:

```bash
# Styled 70-column diagnostic cards:
vxectl probe

# Machine-readable JSON report (attach to GitHub Issues for new mouse support):
vxectl probe --json
```

### 12. Disable ANSI Styling (`--no-color`)

For plain ASCII output or automated log capture without escape codes, pass `--no-color` or define the `NO_COLOR=1` standard environment variable:
```bash
vxectl --no-color status
```

### 13. Shell Autocompletions (`completions` / `setup`)

#### Automatic 1-Click Setup

You don't need to manually edit shell profiles. Run:
```bash
vxectl install-completions
# or simply:
vxectl setup
```
This automatically locates your shell profile (PowerShell `$PROFILE` on Windows, or `/usr/share/bash-completion` / `~/.bashrc` on Linux) and configures Tab autocompletions for you.

#### Manual Configuration

```bash
# PowerShell:
vxectl completions powershell | Out-String | Invoke-Expression

# Bash:
source <(vxectl completions bash)

# Zsh:
source <(vxectl completions zsh)

# Fish:
vxectl completions fish | source
```

---

<a id="linux-support"></a>
## Linux Support & Installation

OpenATK and `vxectl` are fully functional under Linux with userspace USB HID (`libudev`).

### One-Command Installer

From the project root on Linux:
```bash
sudo ./packaging/install.sh
```
This automatically:
- Installs `open-atk` and `vxectl` into `/usr/local/bin`
- Deploys the udev rules to `/etc/udev/rules.d/71-open-atk.rules`
- Reloads and triggers `udevadm`
- Installs the high-resolution desktop application icon and desktop launcher entry into system menus

### Quick udev Setup via CLI

```bash
sudo vxectl install-udev
```

---

## Building from Source

### Prerequisites

- Rust 1.87+ (`rustup default stable`)
- On Windows: MinGW (`x86_64-pc-windows-gnu`) or MSVC (`x86_64-pc-windows-msvc`)
- On Linux: `libudev-dev` and `pkg-config`

### Windows

```powershell
cargo build --release --workspace
```
Binaries will be placed in `target/release/open-atk.exe` and `target/release/vxectl.exe`.

To install to your user `PATH` and create a Start Menu shortcut automatically:
```powershell
.\packaging\install.ps1
```

### Linux

```bash
# Install core build & USB HID libraries
sudo apt update && sudo apt install -y build-essential pkg-config libudev-dev

# Install GUI window dependencies (for egui / eframe desktop window)
sudo apt install -y libxkbcommon-dev libx11-dev libwayland-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev

# Build both GUI and CLI binaries
cargo build --release --workspace
```
Binaries will be placed in `target/release/open-atk` and `target/release/vxectl`.

---

<a id="docs"></a>
## Technical Documentation

Deep-dive engineering references for contributors and hardware researchers:

- **[System Architecture](docs/architecture.md)** — Workspace crate breakdown, non-blocking worker threads, and platform integration.
- **[HID Wire Protocol Specification](docs/protocol.md)** — 17-byte Compx report framing, opcodes, Modulo-256 checksums, and EEPROM register layouts.
- **[Device Notes & Registers](docs/device-notes.md)** — Supported Vendor/Product IDs, hardware model identifiers (CID/MID), and sensor capabilities.

---

## License & Trademarks

Licensed under the [GNU General Public License v3.0](LICENSE) (GPL-3.0-or-later).

All trademarks, product names, logos, and brands (including "ATK", "VXE", "Dragonfly", "R1 Pro Max", and "MAD R") are property of their respective owners. Their mention in this repository is solely for hardware compatibility and interoperability purposes under fair use.
