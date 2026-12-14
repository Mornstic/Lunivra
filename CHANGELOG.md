# Changelog

## 1.0.0-beta.11

- Keep the scene list in place when trying another look. Reuse cards and favorites, show failures in context and name the previous scene when its undo snapshot can be verified.
- Separate the memory selector from the device tabs. Label the brightness target, preview gradient stops and distinguish an exact match from a brightness adjustment.
- Pause the case preview behind dialogs and avoid rebuilding the gallery on ordinary selection changes.
- Retry late motherboard and fan detection during startup for a bounded period. Manual changes take precedence. Offer a recovery action when a device is still missing.
- Preserve the 34 existing scenes, calibration and boot preferences.

## 1.0.0-beta.10

- Add twelve scenes: eight static per-LED RAM gradients and four restrained native breathing palettes, expanding the collection to 34 while retaining all existing identifiers.
- Route gradient targets through the existing per-device colour encoder; preserve exact per-LED snapshots for custom scenes and recovery. Unsupported gradients report non-application instead of silently flattening to one colour.
- Show gradient key colours and RAM previews, with matching light/dark collection surfaces and one approximately 243 KiB local atlas. No animation or polling loop is added.
- Add calibrated-payload, snapshot, capability and isolated production-frontend regressions. Physical colour acceptance remains pending.
- Retire owned legacy login-startup entries when upgrading or opening Lunivra with a healthy automatic system service. An obsolete `--startup` launch exits before creating a tray process.
- Preserve standalone login choices, Windows startup-approval state and unrelated applications' entries; validate the complete owned set before cleanup. Add isolated registry and deployment regressions.
- Retain existing scene palettes, calibration, display sync and service startup settings.

## 1.0.0-beta.9

- Give brightness and speed controls one thin-track, solid white-thumb design in both appearances. Mixed device values stay explicit in the range readout and accessible description until adjusted.
- Remove the competing mixed-slider appearance and match scene caption size, spacing and selected weight between light and dark themes.
- Add Chromium native range-shadow checks for mixed, uniform and disabled states to Windows CI. Review 16 paired UI states across the main screens, menus and dialogs.
- Retain all 22 scenes, favorites, lighting commands, calibration, startup recovery and display sync.

## 1.0.0-beta.8

- Expand the collection to 22 scenes with Bamboo Shade, Glacier, Iris, Terracotta, Crimson Moon, Tides, Fireflies and Milky Way. Three new breathing scenes use the existing hardware mode and shared colour output.
- Fix wheel scrolling in the full scene collection and preserve the browsing position when choosing another scene. Add a real Chromium wheel-input regression to Windows CI.
- Match cover proportions across light and dark appearances, refine favorite controls, and refresh the bilingual README imagery.
- Keep all previous scenes, user favorites, calibration and lighting lifecycle behavior. The new eight-cover local atlas is approximately 269 KiB and adds no polling or rendering loop.

## 1.0.0-beta.7

- Refine window surfaces, controls and layout in light and dark appearances; keep the case preview and all primary controls visible in the original window.
- Add a full scene collection with Nature, Warm, Flow and My filters, persistent local favorites and continuous browsing after scene selection.
- Add Celadon, Sakura, Sand and Aurora scene directions through the existing colour-output pipeline. Disable these choices when the connected service has not yet supplied their palettes.
- Add isolated favorite-storage and SDK-payload regressions. New scene colours still require physical observation; existing calibration is retained.

## 1.0.0-beta.6

- Back up and hand off OpenRGB boot/resume/suspend profile triggers through the SDK, restoring owned flags on disable and preserving externally edited scene choices. Bound startup retries without a read/write feedback loop.
- Replace UI login startup with optional Windows service recovery. A LocalService process owns startup lighting and display sync; the UI sends authenticated loopback requests to that same engine.
- Install, update, repair and disable the service through Settings with Windows elevation. Remove owned legacy login entries only after a healthy service is confirmed; hand current data back when disabled.
- Separate SDK availability from service setup success. Add explicit service status, recovery actions and isolated UI/IPC regressions.
- Restore the dependent Lunivra service after an explicit OpenRGB restart and propagate elevation failures, without rewriting OpenRGB recovery configuration.
- With service recovery enabled, closing the last window exits the UI while lighting continues. Preserve colour calibration and keep hardware flash writes out of this feature.

## 1.0.0-beta.5

- Unify both settings dropdowns with one accessible combobox component, matching light/dark surfaces, checkmarks and keyboard focus. Add browser coverage for keyboard selection, pointer selection, cancellation, disabled state and viewport placement.
- Remove device-selector displacement that turned background case edges into arrow-like shapes. Keep a stable native blur and move the selector slightly clear of the case illustration. Reduce its filter work without changing lighting output.

## 1.0.0-beta.4

- Keep scene memory during startup restoration. Confirm the selected scene only after device readback settles; a confirmed mismatch still clears it. Add a JavaScript regression to Windows CI.
- Retain Beta 3 lighting lifecycle rules and colour output unchanged.

## 1.0.0-beta.3

- Remember the last user lighting choice, including explicit Off, separately from temporary display-off recovery. Automatic resume never overrides manual Off.
- Put startup lighting in Settings: restore the last state by default, or capture a fixed lighting setup. Remove the ambiguous home-screen startup bookmark. Daily adjustments do not replace fixed startup lighting.
- Apply the same lighting policy on a fresh manual launch and a login launch. Opening an existing tray window leaves the current lighting alone. Pausing display sync does not disable startup lighting.
- Capture acknowledged lighting under the SDK gate and coalesce memory writes; flush on exit and Windows session ending. Surface save failures and retain unreadable files.
- Migrate old startup defaults without modifying legacy snapshots, settings or device calibration. Keep colour conversion unchanged.

## 1.0.0-beta.2

- Add a login-startup switch to Settings, backed by the current user's Windows startup entry. Read the actual registry state on opening Settings and returning from Windows; report system-disabled entries and moved executables without background polling or an OpenRGB dependency.
- Start silently in the tray at login and use the existing startup lighting restoration. Keep login startup separate from the saved default scene; new installations remain opt-in.
- Preserve Windows' disabling decision when handling legacy startup entries. Provide an action to open Windows Startup Apps, with inline errors, retry, keyboard access and guarded saves.
- Use `Programs\Lunivra\Lunivra.exe` and a Lunivra Start menu shortcut in local deployment. Retain executable backups, existing startup choices and application data.
- Keep the accepted colour output and device calibration unchanged.

## 1.0.0-beta.1

- Separate target sRGB colours from device output in one Rust colour layer, shared by scenes and manual controls. Use cached high-precision transfer tables and recompute software brightness from recorded targets. Preserve raw snapshot restore semantics and support device-specific profiles; local visual adjustment is retained, while cross-device optical accuracy is unverified.

- Bound the navigation refraction pass over animated content and fix transition-listener accumulation during rapid page navigation.
- Pause unfocused previews, dispatch SDK work away from the window thread, and reuse the native WebView2 environment while releasing closed controllers and browser processes.
- Refine interface management with content-first names, explicit inline rename, consistent locate/visibility icons, and recoverable pending/error states.
- Introduce the working Lunivra identity, with an aperture wordmark symbol and contrasting tray icons.
- Replace the compact effect list with visual choices and a device-colour light study; keep full hardware controls for individual devices.
- Add local SVG glass refraction adapted from liquid-glass-react, with static accessibility fallbacks and no continuous rendering loop.
- Use scene names as the main lighting title and small target-colour swatches in the scene picker.
- Unify all device effect choices, use role-specific preview colours, and keep brightness ranges readable and draggable.
- Refine contextual panel refraction, theme previews and light command controls; bundle a small OFL Chinese variable font subset.
- Preserve interface-chip scroll/focus and guard pending mode switches against duplicate actions.
- Correct whole-case colour-editor scope, preserve hue through grey RGB readback, and avoid redundant colour-gradient redraws.
- Unify interface management and scene editing forms, with valid-name saves and dedicated destructive confirmation states.

- Curated one-click scenes, grouped device controls and flash identification.
- Windows display-state synchronization with saved lighting restoration.
- Light, dark and system appearance, with optional animated fan preview.
- Initial open-source documentation and Windows build workflow.
- Scene application feedback and conservative selection restoration based on observable device state.
- Refined light and dark control materials, with reduced-motion and reduced-transparency fallbacks.
- Use Tauri's production protocol for release builds and check embedded frontend assets in CI.
