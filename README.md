<h1 align="center">Plugin Alliance Shadow Hills - Triple Mode Compressor Plugin for Windows 10/11</h1>

<p align="center"><i>A single-window compressor with switchable VCA, discrete Class A and optical stages for drum buses, vocals and mix glue. This page documents requirements, settings files, mode behavior, shortcuts, CLI flags and Windows-specific fixes for audio engineers and mixing IT admins.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-4c9a2a?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Plugin Alliance Shadow Hills on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://reynoldsluis.github.io/plugin-alliance-shadow-hills/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Shadow Hills is a native VST3, VST2 and AAX compressor plugin that runs on Windows 10 and 11 in any VST3 or AAX host. The front panel exposes a mode selector (VCA, discrete, optical) plus independent sidechain and stereo-link controls, so a single instance can cover tracking, bus and mastering duties.

### What It Does

The plugin applies gain reduction through one of three modeled topologies selected by the mode switch. VCA mode gives tight, fast control for punch and transient shaping; discrete mode adds Class A saturation and slower attack for bus glue; optical mode is program-dependent and suits vocals and full mixes. All three share the same threshold, ratio, attack, release and make-up controls.

### Who It Is For

Mixing and mastering engineers, drum-bus specialists and post-production editors who need one compressor with three distinct characters. Studio admins managing multi-seat Windows DAW rigs will also deal with the shared presets folder and license activation covered in Configuration.

### What Ships in the Build

The installer delivers the plugin binaries for each format, the standalone preset library, a license activation helper and the settings folder tree under `%LOCALAPPDATA%`. A helper binary, `shadowhills-cli.exe`, is included for scripted license checks and preset export.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | Intel Core i5-6xxx / AMD Ryzen 5 1600 | Intel Core i7-10xxx / AMD Ryzen 7 5800X |
| RAM | 8 GB | 16 GB or more |
| Display | 1280x800, 100% scaling | 1920x1080, 125% scaling, GPU-accelerated host |
| Storage | 500 MB free on system drive | 2 GB free, SSD |
| Host / format | Any 64-bit VST3 or AAX host | VST3 host with offline rendering support |

## Key Features

* **Triple topology switch** , changes gain-reduction behavior between VCA, discrete Class A and optical stages without reloading the plugin.
* **Drum-bus mode** , applies fast attack and high ratio for glued, punchy transients on kick and snare groups.
* **Program-dependent optical stage** , releases in a musical curve that suits sustained vocal and piano material.
* **Independent sidechain filter** , high-passes the detector so low-frequency energy does not trigger gain reduction.
* **Stereo link control** , blends left and right detection from 0 to 100 percent for asymmetric buses.
* **Mix and make-up trim** , runs parallel compression in a single instance with wet/dry balance.
* **Preset browser** , stores and recalls presets in the shared Plugin Alliance preset tree for all supported formats.
* **Offline-friendly rendering** , produces deterministic output for faster-than-realtime bounce and stem export.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\Plugin Alliance\Shadow Hills\settings.json` | Per-user UI scale, mode memory and last-used preset. |
| `%LOCALAPPDATA%\Plugin Alliance\Shadow Hills\logs\` | Rotating runtime logs, one file per host session. |
| `%APPDATA%\Plugin Alliance\Presets\Shadow Hills\` | User presets, shared across VST3, VST2 and AAX. |
| `%PROGRAMDATA%\Plugin Alliance\Shadow Hills\licenses\` | Machine-wide activation records written by the installer. |
| `%PROGRAMDATA%\Plugin Alliance\Shadow Hills\factory\` | Factory preset library, read-only after install. |
| `%PROGRAMFILES%\Plugin Alliance\Shadow Hills\` | Plugin binaries and `shadowhills-cli.exe`. |

| Setting | Default | Notes |
|---------|---------|-------|
| `ui.scale` | `1.0` | Values 0.75 to 2.0. Applies on next instance load. |
| `ui.modeMemory` | `true` | Remembers the last mode (VCA, discrete, optical) per host project. |
| `audio.oversampling` | `2x` | Options 1x, 2x, 4x. 4x raises CPU load noticeably. |
| `sidechain.defaultHPF` | `80 Hz` | Detector high-pass default when a new instance opens. |
| `updates.channel` | `stable` | Values `stable` or `beta`. Beta receives pre-release builds. |
| `logs.level` | `info` | Values `error`, `info`, `debug`. `debug` writes verbose logs. |
| `telemetry.enabled` | `false` | Opt-in anonymous usage stats. No audio content is captured. |

## Mode Comparison

| Mode | Attack range | Typical ratio | CPU (single instance) | When to pick |
|------|--------------|---------------|------------------------|--------------|
| VCA | 0.1 to 30 ms | 2:1 to 20:1 | ~1.5% | Drum buses, transient punch, fast gain control. |
| Discrete | 0.5 to 60 ms | 2:1 to 10:1 | ~2.0% | Mix-bus glue, Class A color, slower musical attack. |
| Optical | 1 to 100 ms | 1.5:1 to 6:1 | ~2.4% | Vocals, piano, program-dependent leveling. |
| Parallel (mix 50%) | 0.5 to 60 ms | 4:1 | ~2.0% | Bus compression with dry signal retained. |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Toggle bypass | `Ctrl+B` |
| Open preset browser | `Ctrl+P` |
| Cycle mode (VCA, discrete, optical) | `Ctrl+M` |
| Toggle sidechain high-pass | `Ctrl+H` |
| Reset hovered control to default | `Ctrl+Click` |
| Fine-tune hovered control | `Shift+Drag` |
| Save current state as preset | `Ctrl+Shift+S` |
| Copy current settings to clipboard | `Ctrl+Shift+C` |
| Paste settings from clipboard | `Ctrl+Shift+V` |
| Open settings file folder | `Ctrl+Shift+O` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--activate` | license key string | Activates the plugin on the current machine. |
| `--list-presets` | none | Prints all presets in the shared preset tree with format tags. |
| `--export-preset` | preset name | Writes a preset to the current directory as JSON. |
| `--set-mode` | `vca`, `discrete`, `optical` | Sets the default mode for new instances. |
| `--set-oversampling` | `1x`, `2x`, `4x` | Sets the default oversampling factor. |
| `--log-level` | `error`, `info`, `debug` | Overrides `logs.level` for the next host run. |
| `--verify` | none | Validates the activation record and returns an exit code. |
| `--reset-ui` | none | Clears UI scale and mode memory from `settings.json`. |

```bash
shadowhills-cli.exe --set-mode discrete --set-oversampling 2x --verify
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success. |
| 1 | Invalid argument or missing value. |
| 2 | Activation record not found or expired. |
| 3 | Preset file not found or unreadable. |
| 4 | Write failure in settings or log folder. |

## Troubleshooting

### Plugin does not appear in the host after install

The VST3 binary is missing from the expected scan path or the host cache is stale.

1. Confirm `%PROGRAMFILES%\Plugin Alliance\Shadow Hills\` contains the VST3 folder.
2. Verify `C:\Program Files\Common Files\VST3\` is present in the host scan paths.
3. Clear the host plugin cache and rescan.
4. If the host is 32-bit only, use a 64-bit bridge or switch to a 64-bit host build.

### UI renders too small or clipped on High-DPI monitors

Windows display scaling conflicts with the plugin's internal scale factor.

1. Open `settings.json` in `%LOCALAPPDATA%\Plugin Alliance\Shadow Hills\`.
2. Set `ui.scale` to a value matching the Windows scale (for example `1.25` at 125%).
3. Reload the host project so the new scale applies.
4. If clipping persists, disable per-monitor DPI override in the host executable properties.

### Activation fails with exit code 2

The activation helper cannot find a machine-wide license record.

1. Run `shadowhills-cli.exe --verify` from an elevated prompt to confirm the error.
2. Check `%PROGRAMDATA%\Plugin Alliance\Shadow Hills\licenses\` for a readable license file.
3. Re-run `shadowhills-cli.exe --activate <key>` from the same elevated prompt.
4. Restart the host so the plugin reloads the license on next scan.

### CPU spikes when 4x oversampling is enabled

Oversampling multiplies per-sample work, especially on multiple instances.

1. Open the plugin and set `audio.oversampling` to `2x` or `1x`.
2. Freeze or print heavy instances before mixing.
3. Confirm the host buffer size is at least 256 samples.
4. Check `logs.level` is not set to `debug`, which adds per-block logging overhead.

## FAQ

### Does Shadow Hills write anything to the registry on Windows?

The installer writes a small set of keys under `HKEY_LOCAL_MACHINE\SOFTWARE\Plugin Alliance` for plugin paths and the uninstaller. Runtime settings, presets and logs live only in the `%LOCALAPPDATA%`, `%APPDATA%` and `%PROGRAMDATA%` folders listed in Configuration.

### Can I share presets between the VST3 and AAX versions?

Yes. All formats read from the same tree under `%APPDATA%\Plugin Alliance\Presets\Shadow Hills\`. Use `shadowhills-cli.exe --export-preset` to move a preset between machines, then drop the JSON into the same folder on the target.

### Why does the mode switch change output level slightly?

Each mode uses a different detector and gain stage, so unity gain is not identical across VCA, discrete and optical. Trim the make-up control after switching modes, or use `--set-mode` to pin a default and rely on a saved preset for level-matched comparisons.

## Notes

Shadow Hills and Plugin Alliance are trademarks of their respective owners. Windows 10 and Windows 11 are trademarks of Microsoft Corporation. This page documents the vendor's Windows build only.