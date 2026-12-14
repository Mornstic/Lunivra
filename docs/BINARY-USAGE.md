# Lunivra 1.0.0-beta.11 · Windows portable Beta

Unsigned Windows x64 Beta; the UI is currently in Simplified Chinese. Install OpenRGB and Microsoft WebView2 Runtime separately. Run an OpenRGB SDK v6 server on `127.0.0.1:6742`, then open `Lunivra.exe`.

## Optional boot recovery

In Settings, enable **开机恢复灯光** and accept the Windows administrator prompt. This installs the low-privilege `LunivraLighting` system service and requires an existing `OpenRGB` Windows service. The UI no longer needs login startup. Setup removes owned legacy Lunivra login entries only after the service is healthy. Closing the managed UI exits it while the system service continues restoring lighting and following display power.

**启动时灯光** defaults to **恢复上次**, including manual Off. Choose **使用当前灯光** to capture a fixed startup setup. Daily changes do not replace the fixed capture. Display-linked Off is temporary and does not override manual Off. Changing a startup preference does not apply lighting immediately. Without the system service, a fresh manual launch applies the same policy; closing the window retains the standalone tray.

If OpenRGB detects memory first, the service briefly retries missing devices. Manual adjustments take priority. Use **重试恢复** on the home screen if a device still needs recovery.

If the service stops, Settings offers **重试**. After updating the client, **更新后台服务** requests authorization to update the protected service executable. Disabling recovery stops the service and hands current configuration back to the user directory. It does not reset the lights.

This feature runs after Windows services become available. It does not write hardware Flash or control the early power-on lighting before Windows. OpenRGB remains a separate dependency; Lunivra does not install or reconfigure the driver service itself. It backs up and disables OpenRGB's three conflicting automatic profile triggers (boot/resume/suspend) through the official SDK, and restores them when recovery is disabled. Scene files and names remain intact. Setup requires the SDK to be online for this handoff.

## Data and distribution

Standalone data uses `%LOCALAPPDATA%\OpenRGBDisplaySync`. Service data uses `%PROGRAMDATA%\Lunivra\data`; setup keeps originals and backups. Back up both locations before testing with valuable saved scenes. The current Beta supports one managing Windows account per PC. `--background` is a tray-only launch without applying startup lighting; `--startup` remains compatible with old shortcuts but does not duplicate service recovery.

Local device calibration is retained and never bundled as a universal default. Other hardware remains unverified. The case illustration does not read fan RPM. Keep `LICENSE`, `THIRD_PARTY_NOTICES.md`, resource notices and `third-party-licenses/` with the executable. Embedded UI assets do not require an external editable frontend directory.
