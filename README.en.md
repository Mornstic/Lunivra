<p align="center">
  <img src="docs/images/brand.svg" alt="Lunivra — Light, at ease." width="100%" />
</p>

<h3 align="center">A calmer way to light your PC.</h3>

<p align="center">
  <a href="#get-started"><img src="docs/images/badges/platform.svg" alt="Platform: Windows x64" /></a>
  <a href="src-tauri/Cargo.toml"><img src="docs/images/badges/stack.svg" alt="Built with Rust and Tauri" /></a>
  <a href="#get-started"><img src="docs/images/badges/sdk.svg" alt="OpenRGB SDK v6" /></a>
  <a href="LICENSE"><img src="docs/images/badges/license.svg" alt="MIT license" /></a>
  <a href="https://github.com/Mornstic/Lunivra/actions/workflows/windows.yml"><img src="https://github.com/Mornstic/Lunivra/actions/workflows/windows.yml/badge.svg?branch=main" alt="Windows build" /></a>
  <a href="https://github.com/Mornstic/Lunivra/releases/tag/v1.0.0-beta.11"><img src="docs/images/badges/status.svg" alt="Beta release" /></a>
</p>

<p align="center">
  <a href="https://github.com/Mornstic/Lunivra/releases/tag/v1.0.0-beta.11">Download Windows Beta</a> ·
  <a href="#get-started">Get started</a> ·
  <a href="docs/FAQ.en.md">FAQ</a> ·
  <a href="docs/SCENES.md">Scenes</a> ·
  <a href="docs/PERFORMANCE.md">Performance</a> ·
  <a href="CONTRIBUTING.md">Contribute</a> ·
  <a href="README.md">简体中文</a>
</p>

Lunivra controls compatible lighting through a local OpenRGB SDK server. Choose a scene for your motherboard, fans and memory, fine-tune when needed, and let the lights follow your display.

<table>
  <tr>
    <td width="50%"><img src="docs/images/light.png?v=beta11" alt="Lunivra light appearance with scenes, device groups and brightness" width="100%" /></td>
    <td width="50%"><img src="docs/images/dark.png?v=beta11" alt="Lunivra dark appearance with the same controls" width="100%" /></td>
  </tr>
  <tr><td align="center">Light</td><td align="center">Dark</td></tr>
</table>

<p align="center"><sub>Beta 11 UI shown with fixed example data. The case and lighting are illustrative; physical fan RPM is not read. The application UI is in Simplified Chinese.</sub></p>

> **1.0.0-beta.11** · A portable Windows x64 Beta. OpenRGB SDK v6 and WebView2 Runtime are required separately. Local visual adjustment has been retained; other hardware remains unverified.

## A scene for the moment

Try scenes in place, undo the last change, or dim one memory module while keeping its gradient. Beta 11 also retries [boot recovery](docs/STARTUP.md) when OpenRGB detects the motherboard and fans after memory.

<table>
  <tr>
    <td width="50%"><img src="docs/images/scenes-light-beta11.png" alt="Light scene collection with mood filters and favorites" width="100%" /></td>
    <td width="50%"><img src="docs/images/scenes-dark-beta11.png" alt="Dark scene collection with the active lighting scene" width="100%" /></td>
  </tr>
  <tr><td align="center">Browse by mood</td><td align="center">Keep your favorites</td></tr>
</table>

Covers express atmosphere; color dots show motherboard and memory target colors. Physical appearance depends on the LEDs, device and calibration.

## Everyday lighting, fewer steps

- **One-click scenes.** Explore 34 atmospheres, including eight static RAM gradients and four native breathing palettes, or save your own lighting. See the [scene collection](docs/SCENES.md).
- **Keep your favorites.** Browse by mood, keep switching without leaving the collection, and retain favorites after reopening the window.
- **Grouped controls.** Link the whole case or adjust motherboard/fans and memory separately, using the modes and parameters your devices expose.
- **Find the right interface.** Flash to identify it, rename it, or hide unused interfaces from the control page.
- **Display-linked lighting.** Save and switch off on Windows display-off notifications; restore when the display returns, or pause the automation.
- **Recover lighting at boot.** An optional Windows service restores lighting and follows display power. The UI only needs to run when adjusting lights.
- **Open the UI when needed.** The system service needs no window or tray; standalone mode retains a lightweight tray. Light, dark and system appearance are supported.

<a id="get-started"></a>

## Get started

### 1. Prepare OpenRGB

Get the Windows 64-bit installer from [OpenRGB releases](https://openrgb.org/releases.html). For automatic recovery, choose **Install System Service** in its installer. Memory and some motherboards also require PawnIO as described by OpenRGB. See the [upstream installer source](https://github.com/CalcProgrammer1/OpenRGB/blob/master/scripts/build-msi.ps1) for these options.

Confirm that OpenRGB detects your lighting devices and provides its local SDK:

```text
Host       127.0.0.1
Port       6742
Protocol   OpenRGB SDK v6
```

OpenRGB, drivers and the SDK service are not bundled. The server must support protocol v6; the OpenRGB version name alone is not a compatibility check.

### 2. Download and open Lunivra

Download `Lunivra-1.0.0-beta.11-windows-x64.zip` from the [release page](https://github.com/Mornstic/Lunivra/releases/tag/v1.0.0-beta.11), extract it and run `Lunivra.exe`. This is an unsigned portable package; keep the included license notices with it. If needed, install the [Microsoft WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).

<details>
<summary>Build from source</summary>

Prepare Rust, Visual Studio C++ build tools and WebView2 Runtime using the [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/#windows). From the repository root:

```powershell
cargo build --locked --release --features tauri/custom-protocol --manifest-path .\src-tauri\Cargo.toml
.\src-tauri\target\release\openrgb-studio.exe
```

The frontend is packaged static source: **no Node or npm build step is required**. Optionally, `./deploy.ps1 -Run` installs into the current user's local program directory and retains a backup. Add `-Background` to start only the tray.

</details>

### 3. Choose a scene, or adjust a device

Use the scene picker on the main screen. With system recovery enabled, closing the window exits the UI while the service continues. Standalone mode retains the tray for display sync. If disconnected, start the SDK server and use the retry action.

### 4. Recommended: enable system recovery

Open **Settings → 开机恢复灯光** and accept the Windows administrator prompt. Leave **启动时灯光 → 恢复上次** selected to keep the last lighting choice. Capture a fixed setup only if you want the same lighting at each start.

When Settings says **系统后台已启用，无需打开界面**, setup is complete. Open Lunivra only when adjusting lights; no UI login-startup entry is needed. The first handoff requires an online OpenRGB SDK. Lunivra backs up and disables OpenRGB's boot/resume/suspend automatic profile triggers to prevent conflicting restores. Disabling recovery restores those flags while retaining scene files and respecting later changes to profile selections.

<table>
  <tr>
    <td width="50%"><img src="docs/images/settings-recovery-beta9.png" alt="Beta 9 example Settings: system recovery enabled, last-state startup lighting and display sync" width="100%" /></td>
    <td width="50%"><img src="docs/images/settings-menu-beta9.png" alt="Beta 9 example dark Settings with the shared Light, Dark and System appearance menu" width="100%" /></td>
  </tr>
  <tr><td align="center">System recovery · No UI login startup</td><td align="center">Shared menus · Light, dark and system</td></tr>
</table>

## What happens at boot or when I close the app?

| Moment or action | What controls the lights |
| --- | --- |
| Power on, before Windows is ready | Hardware controls its initial lighting; Lunivra cannot act yet |
| Windows services ready, recovery enabled | The system service restores lighting through OpenRGB; the UI need not start |
| Close the Lunivra window, recovery enabled | The UI exits; background recovery and display sync continue |
| Recovery disabled | Lunivra runs when opened manually; closing retains the tray, and exiting the tray stops its automation |

**Saving a choice is different from saving to hardware.** Lunivra stores lighting on the PC and restores it once Windows is ready. This Beta does not write device nonvolatile storage or promise the same colour immediately after power is restored. Exiting does not actively turn off or reset devices, but a stopped app cannot follow display power.

The last-state policy remembers manual Off. A fixed setup overrides the previous choice at the next startup. Display Off is temporary and does not overwrite either policy.

[Daily behaviour →](docs/STARTUP.md) · [FAQ and troubleshooting →](docs/FAQ.en.md) · [Service architecture →](docs/SERVICE.md)

## Compatibility and colour

| Area | Current evidence |
| --- | --- |
| Platform | Windows x64; tested on Windows 11 |
| Motherboard/fans | Lighting interfaces on Gigabyte Z890 GAMING X WIFI7 |
| Memory | Two ENE DRAM controllers |
| Other hardware | Not systematically verified; depends on the OpenRGB driver and exposed capabilities |

Scene swatches show intended sRGB colours. Supported models convert them through a shared colour output layer before sending device values. Screen RGB and physical LEDs do not inherently match; local visual adjustment is retained, without promoting machine-specific profiles to universal defaults. A successful device acknowledgement does not prove optical accuracy. The case layout and animation are UI illustrations. [Scene notes →](docs/SCENES.md) · [Colour output →](docs/COLOR.md)

## Lightweight background, UI on demand

The system service uses Windows power notifications without continuous device polling. It creates no WebView, desktop window or tray. Closing the managed UI exits its process; standalone mode retains a lightweight tray and destroys the WebView.

Earlier native UI measurements cover window lifecycle, interaction pressure and a ten-minute run on the current machine. **An open WebView2 UI still has a memory cost.** Conditions, results and limits are recorded in [performance notes](docs/PERFORMANCE.md); they are not a guarantee for every Windows setup.

<details>
<summary><strong>Launch flags and local data</strong></summary>

- `--background`: start the tray without opening a window or implying startup-scene restoration.
- `--startup`: legacy login-launch compatibility. With system recovery enabled it never performs a second restore.
- Standalone data: `%LOCALAPPDATA%\OpenRGBDisplaySync`. Active service data: `%PROGRAMDATA%\Lunivra\data`. Setup retains originals and backups; disabling recovery hands the latest data back to the user directory.
- The optional service-restart tray action requests elevation and targets a Windows service named `OpenRGB`; it does not install that service.

</details>

## Develop and contribute

```powershell
node --check dist/app.js
node --check dist/glass-optics.js
cargo test --locked --features tauri/custom-protocol --manifest-path .\src-tauri\Cargo.toml
python tools/check_release.py
```

Node is only needed for the optional JavaScript syntax checks. Ordinary Rust tests use isolated temporary data; ignored hardware tests do not run by default.

- [Contributing](CONTRIBUTING.md) — workflow, validation and hardware reports.
- [Design](docs/DESIGN.md) — materials, interaction and performance choices.
- [Release process](docs/RELEASING.md) — versions, builds and distribution checks.
- [Security](SECURITY.md) · [Changelog](CHANGELOG.md).

Reports from real hardware are welcome. Remove serial numbers, private paths and sensitive data before sharing screenshots or logs. Most detailed project notes are currently in Simplified Chinese.

## License and acknowledgements

Project-owned code is [MIT licensed](LICENSE). Fonts, icons and optics retain their own terms; see [third-party notices](THIRD_PARTY_NOTICES.md). Thanks to OpenRGB, Inter, Noto Sans, Lucide and liquid-glass-react.

This project is not affiliated with OpenRGB, Apple or the hardware brands mentioned.
