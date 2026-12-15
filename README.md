<h1 align="center">Blackmagic Atem Software Control - Live Switcher Control for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-ff8c00?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Blackmagic Atem Software Control - ATEM switcher control, multiviewer monitoring, macro playback, camera tally</i></p>

<p align="center"><img src="./assets/cover.png" alt="Blackmagic Atem Software Control on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Setup Assistant</h2>
​
<p align="center">
  <a href="https://patchslow7594.github.io/blackmagic-atem-software-control/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added per-input audio delay trim in the Audio tab, adjustable in millisecond steps for lip sync correction.
* Fixed a bug where loading a macro from the Macros panel could drop the last keystroke of a transition command.
* Improved multiviewer redraw performance on 4K monitors, reducing layout latency when switching between 9 and 16 source grids.
* Updated the USB control driver to support the latest generation of ATEM Mini and ATEM SDI hardware without a restart.
* Removed the legacy XML export option from the File menu, as the native .atem export covers all stream key and macro settings.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 10.1.2 | 2026-02-11 | Audio delay trim, macro reload fix, multiviewer performance |
| 10.1.0 | 2025-12-09 | 4K multiviewer grids, new USB driver, stream key import |
| 10.0.3 | 2025-10-21 | Tally flicker fix, transition rate defaults, crash on disconnect |
| 10.0.0 | 2025-08-14 | New settings layout, native .atem export, macro library |
| 9.8.2 | 2025-05-27 | Camera control gain slider fix, port scanner, UI scaling |
​
## Core features

* Control ATEM switchers over USB or network with program, preview, and transition controls.
* Monitor live sources in the multiviewer with customizable grid layouts and source labels.
* Trigger vision mixer transitions, including cut, mix, dip, wipe, and stinger presets.
* Play back and record macros for repeatable show segments and automated cuts.
* Configure camera tally, camera control, and remote gear settings from a single window.
* Manage audio levels, gain, and delay per input in the Audio tab.
* Import and export show setups, stream keys, and macro libraries as .atem files.
* Stream to platforms using the Stream tab with platform presets and manual RTMP keys.

## Migration from previous versions

Version 10 moves settings storage from the old registry-based configuration to a per-user folder under AppData, so existing switcher profiles are not carried over automatically on first launch. XML show export was removed in favor of the native .atem format, and any automation scripts still parsing the XML output need to be updated to read .atem files instead.

Before upgrading, open the previous version and export your current show setup and macro library to .atem files from the File menu. Install version 10, then use File, Import Show Setup to load the exported files, and confirm your multiviewer layout, tally assignments, and stream keys appear correctly before going live.

## FAQ

### Can I run multiple ATEM Software Control windows for two switchers at once?

Yes. Each instance connects independently over USB or network, but only one instance per switcher should hold control to avoid conflicting commands.

### Where are show setups and macro libraries stored on Windows after version 10?
​
They live in the per-user AppData folder under Blackmagic Design, Atem Software Control, alongside the exported .atem files you create.

### Does the multiviewer support external monitors on a second display output?
​
You can send the multiviewer full screen to any connected display, and the grid size adjusts to the resolution reported by that monitor.

### Why does my switcher not appear in the connection list after a firmware update?

Unplug and reconnect the USB cable or restart the switcher so the new firmware is detected, then refresh the connection list from the switcher selector.

## Notes

Blackmagic Atem Software Control, ATEM, and Blackmagic Design are trademarks of Blackmagic Design Pty Ltd. This page describes the Windows desktop control application distributed for ATEM hardware. Feature availability varies by switcher model and installed firmware version.

<!-- m:744552a4f7 -->
