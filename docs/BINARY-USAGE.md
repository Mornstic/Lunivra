# Lunivra 1.0.0-beta.2 · Windows portable Beta

This is an unsigned Windows x64 Beta build, not a signed installer. The UI is currently in Simplified Chinese.

1. Install OpenRGB and the Microsoft Edge WebView2 Runtime separately.
2. Start an OpenRGB SDK server supporting protocol v6 on `127.0.0.1:6742`.
3. Run `Lunivra.exe`. Choose a scene or adjust a device. Closing the window leaves the tray service active; use the tray menu to exit.

In Settings, enable **登录时启动** to start silently in the tray when you sign in to Windows. It is off by default for new users and works independently of the OpenRGB connection. Keep the extracted application in a fixed location; after moving it, open Settings and enable startup again to update the path. If Windows has disabled the entry, follow **在 Windows 中管理** to re-enable it there.

Login startup and default lighting are separate: the bookmark on the main screen saves the startup scene; it does not enable login startup. At login, Lunivra restores that scene (or the last saved on-state if no default exists), respecting display-off and paused synchronization. OpenRGB must already be running; its service is not installed or enabled by this switch.

`Lunivra.exe --background` starts only the tray. `--startup` additionally requests the saved startup lighting restoration. No administrator permission is required to manage Lunivra's per-user startup entry.

Preferences and snapshots use `%LOCALAPPDATA%\OpenRGBDisplaySync`. Back up that directory before testing a build with your own saved scenes. The optional service-restart tray action requests elevation and targets a Windows service named `OpenRGB`.

The current machine's colour adjustment has been retained after visual review. Its private device profile is not bundled or promoted to a universal default. Other devices use reference colour conversion and may need their own profiles; see `COLOR.md`. Compatibility beyond the tested motherboard/ENE memory setup remains unverified. The UI case illustration does not read fan RPM.

Keep this file, `LICENSE`, `THIRD_PARTY_NOTICES.md`, `dist/assets/` license files and `third-party-licenses/` with the executable. The latter includes upstream notices and version-specific source URLs. The executable embeds its own runtime UI assets; the accompanying `dist/assets/` directory supplies notices, not an editable frontend installation.
