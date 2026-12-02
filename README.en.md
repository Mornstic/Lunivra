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
  <a href="https://github.com/Mornstic/Lunivra/releases/tag/v1.0.0-beta.6"><img src="docs/images/badges/status.svg" alt="Beta release" /></a>
</p>

<p align="center">
  <a href="https://github.com/Mornstic/Lunivra/releases/tag/v1.0.0-beta.6">Download Windows Beta</a> ·
  <a href="#get-started">Get started</a> ·
  <a href="docs/SCENES.md">Scenes</a> ·
  <a href="docs/PERFORMANCE.md">Performance</a> ·
  <a href="CONTRIBUTING.md">Contribute</a> ·
  <a href="README.md">简体中文</a>
</p>

Lunivra controls compatible lighting through a local OpenRGB SDK server. Choose a scene for your motherboard, fans and memory, fine-tune when needed, and let the lights follow your display.

<table>
  <tr>
    <td width="50%"><img src="docs/images/light.png" alt="Lunivra light appearance with scenes, device groups and brightness" width="100%" /></td>
    <td width="50%"><img src="docs/images/dark.png" alt="Lunivra dark appearance with the same controls" width="100%" /></td>
  </tr>
  <tr><td align="center">Light</td><td align="center">Dark</td></tr>
</table>

<p align="center"><sub>Current UI with fixture device state. The case is illustrative and does not read physical fan RPM. The application UI is currently in Simplified Chinese.</sub></p>

> **1.0.0-beta.6** · A portable Windows x64 Beta. OpenRGB SDK v6 and WebView2 Runtime are required separately. Local visual adjustment has been retained; other hardware remains unverified.

## Everyday lighting, fewer steps

- **One-click scenes.** Choose a curated atmosphere or save the current lighting as your own scene.
- **Grouped controls.** Link the whole case or adjust motherboard/fans and memory separately, using the modes and parameters your devices expose.
- **Find the right interface.** Flash to identify it, rename it, or hide unused interfaces from the control page.
- **Display-linked lighting.** Save and switch off on Windows display-off notifications; restore when the display returns, or pause the automation.
- **Recover lighting at boot.** An optional Windows service restores lighting and follows display power. The UI only needs to run when adjusting lights.
- **A quiet tray companion.** Closing the window releases the UI while the tray continues working. Unfocused previews pause; light, dark and system appearance are supported.

<a id="get-started"></a>

## Get started

### 1. Prepare OpenRGB

Install and run [OpenRGB](https://openrgb.org/) separately. Enable a local SDK server:

```text
Host       127.0.0.1
Port       6742
Protocol   OpenRGB SDK v6
```

OpenRGB, drivers and the SDK service are not bundled. The server must support protocol v6; the OpenRGB version name alone is not a compatibility check.

### 2. Download and open Lunivra

Download `Lunivra-1.0.0-beta.6-windows-x64.zip` from the [release page](https://github.com/Mornstic/Lunivra/releases/tag/v1.0.0-beta.6), extract it and run `Lunivra.exe`. This is an unsigned portable package; keep the included license notices with it. If needed, install the [Microsoft WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).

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

Enable **开机恢复灯光** in Settings and accept the Windows administrator prompt to install the optional background service. This requires the separate OpenRGB Windows service. Successful setup removes owned legacy Lunivra login entries; the UI does not need login startup. **启动时灯光** restores the last choice, including manual Off, or a fixed capture. [Daily behaviour →](docs/STARTUP.md) · [Service architecture →](docs/SERVICE.md)

## Compatibility and colour

| Area | Current evidence |
| --- | --- |
| Platform | Windows x64; tested on Windows 11 |
| Motherboard/fans | Lighting interfaces on Gigabyte Z890 GAMING X WIFI7 |
| Memory | Two ENE DRAM controllers |
| Other hardware | Not systematically verified; depends on the OpenRGB driver and exposed capabilities |

Scene swatches show intended sRGB colours. Supported models convert them through a shared colour output layer before sending device values. Screen RGB and physical LEDs do not inherently match; local visual adjustment is retained, without promoting machine-specific profiles to universal defaults. A successful device acknowledgement does not prove optical accuracy. The case layout and animation are UI illustrations. [Scene notes →](docs/SCENES.md) · [Colour output →](docs/COLOR.md)

## Render when open, stay quiet in the tray

The system service uses Windows power notifications without continuous device polling. It creates no WebView, desktop window or tray. Closing the managed UI exits its process; standalone mode retains a lightweight tray and destroys the WebView.

Window lifecycle, interaction pressure and a ten-minute native run have been measured on the current machine. **An open WebView2 UI still has a memory cost.** Conditions, results and limits are recorded in [performance notes](docs/PERFORMANCE.md); they are not a guarantee for every Windows setup.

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
