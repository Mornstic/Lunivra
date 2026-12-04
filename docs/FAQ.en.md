# Frequently asked questions

[Home](https://github.com/Mornstic/Lunivra/blob/main/README.en.md) · [简体中文](FAQ.md)

## What is the recommended setup?

Let OpenRGB detect your devices and provide its local SDK v6. For daily automatic recovery, use OpenRGB's Windows system-service installation, enable **Settings → 开机恢复灯光** in Lunivra, and keep **恢复上次** selected. Setup is complete when Settings says **系统后台已启用，无需打开界面**. Open the UI only when adjusting lighting.

You can try Lunivra without installing its background service. New installations leave recovery disabled until you choose to enable it.

## Why are there two services? Do both applications need login startup?

| Component | Responsibility | Needs an open window? |
| --- | --- | --- |
| OpenRGB system service | Hardware access and SDK | No |
| Lunivra system service | Recovery, display sync and saved choices | No |
| Lunivra UI | Scenes, colours and settings | Only while adjusting |

The services run with Windows; neither UI needs login startup. Successful Lunivra setup removes owned legacy Lunivra startup entries, leaving unrelated applications' entries alone.

An entry in Windows **Startup apps** is a legacy login command, separate from the recovery service. Upgrades and launches also retire owned leftovers after confirming that your automatic background service is healthy. An obsolete `--startup` launch then exits without creating a tray process. Unconfirmed service state, another owner or conflicting startup ownership leaves the existing choice intact.

## Will my current lighting remain when the app is closed?

Exiting does not actively turn off or reset devices, so they may continue displaying the current effect. **Still lit now** does not mean **saved through power loss**. After power loss, restart or another lighting application's intervention, hardware and running software determine the result.

With recovery enabled, the system service restores the chosen lighting once Windows is ready, even with no Lunivra window or tray. A fresh setup without recovery does not add login startup; open it manually when needed. Existing standalone login choices from older versions are preserved and can be managed in Windows Startup apps; they are retired once the automatic background service is confirmed healthy.

## Can it replace the rainbow immediately when I press the power button?

This Beta starts controlling lighting once Windows services are ready. Earlier lighting is controlled by device firmware. System recovery is different from writing nonvolatile device memory; Lunivra does not write device Flash.

Hardware persistence depends on the device, mode and OpenRGB driver. It is not a universal motherboard-versus-memory distinction.

## How do startup lighting and display Off interact?

| Choice or action | Result |
| --- | --- |
| Last state — 恢复上次 | Restore the last confirmed choice, including manual Off |
| Fixed setup — 固定灯光 | Apply the saved setup at each backend startup, overriding the previous daily choice |
| Daily colour changes | Update the last state without replacing the fixed setup |
| Update fixed setup | Explicitly replace the fixed capture |
| Display Off | Temporary Off; restore on display On while respecting manual Off |
| Pause display sync | Pause display automation; startup lighting policy remains active |

Changing a startup preference does not immediately apply lighting. Use last-state recovery to carry manual Off through the next startup. [Full behaviour table, Chinese](STARTUP.md)

## Why did OpenRGB's automatic profile settings change?

OpenRGB can load its own profiles at boot, resume and suspend. If both systems do this, an older OpenRGB profile can overwrite the newly restored lighting.

Enabling Lunivra recovery backs up these three settings and disables their triggers through OpenRGB's SDK. Profile names, ON/OFF files and hardware parameters remain intact. Disabling recovery restores the owned flags; later user changes to profile selections are respected.

Other lighting applications can still change devices. Avoid enabling competing automatic rules for the same hardware. [Handoff and permissions](SERVICE.md)

## What is installed, and when is administrator permission required?

Installing, updating, repairing or disabling the service requires Windows authorization. Everyday lighting adjustments do not require elevating the UI. The protected service executable lives in Program Files; active data moves to ProgramData, with originals and calibration backed up.

The first handoff needs an installed `OpenRGB` Windows service and an online SDK. Lunivra does not bundle, install or replace OpenRGB's driver. Unconfirmed setup reports an error and attempts rollback. Device availability and service health are distinct states.

## How do I update, move or stop using Lunivra?

Update: exit the old UI, extract the new build and run it. If Settings shows **更新后台服务**, authorize that action. A GitHub release does not automatically replace a locally installed program.

Move: an installed backend has its own fixed location. Moving the portable UI does not replace it; use the update action when needed and avoid reopening an old UI copy.

Disable: turn off **开机恢复灯光** first. This stops automatic recovery, restores the handed-off OpenRGB triggers and returns current data to the user directory without resetting lights. The disabled service record and backups remain; disabling does not erase all user data. Complete this step before deleting the portable UI if you no longer intend to use it.

## Where should I start troubleshooting?

| Symptom | First step |
| --- | --- |
| Connection failure | Confirm OpenRGB is running with SDK v6 at `127.0.0.1:6742`, then retry |
| Missing memory or motherboard | Check detection inside OpenRGB first; follow its PawnIO and access requirements |
| Backend stopped | Use **重试** beside system recovery and complete Windows authorization |
| Backend update available | Use **更新后台服务**; replacing the UI file does not update the protected backend |
| Old effects return after Windows is ready | Check competing lighting applications; retain logs and reproduction timing for an issue |
| LEDs differ from screen colours | See [colour notes](COLOR.md); calibration is device-dependent |

[OpenRGB downloads](https://openrgb.org/releases.html) · [Upstream installer options](https://github.com/CalcProgrammer1/OpenRGB/blob/master/scripts/build-msi.ps1) · [Supported devices](https://openrgb.org/devices.html). See [release notes](RELEASE_NOTES.md) for actual test scope; a service restart is not a Windows cold-boot test.

## Can a remote or virtual display restore the lights?

Display sync follows Windows display-state notifications and currently does not distinguish physical and virtual displays. A remote or virtual display that makes Windows report an active display can restore lights previously turned off by display sync. Manual Off remains off. Disable display sync when lighting should be independent of display state.
