# Native Win32 low-resource variant

This folder is a native Windows low-resource variant for the radial joystick helper.
It does not use Electron, Chromium, WebView2, or Node.js.

The Electron app remains the full-visual default. This native variant is intended
as an alternative launch path for games, special scenarios, and low-performance
devices.

## Current scope

- Global low-level keyboard and mouse hooks.
- Raw Input relative mouse movement while the wheel is open.
- Transparent topmost overlay rendered with Direct2D over DirectComposition.
- Reads a compatible subset of the existing `user-config.json`.
- Reuses `theme-config.json` size, radii, colors, and per-wheel `themeId`.
- Reuses `theme-config.json` `skinPresets`, `defaultSkinId`, and per-wheel
  `skinId` as low-cost Direct2D tint, rim, highlight, and shadow effects.
- Ignores `imageTexture` bitmap fields intentionally. Native reports
  `imageTextureSupported: false` and falls back to lightweight code-rendered
  material cues based on `textureKind` (`brushed-metal`, `ceramic`, `mineral`,
  `fiber`, `liquid`, `weave`, `cream`, `frosting`, `matte-plastic`, `noise`).
- Reads `app-settings.json` for `wheelScale`, `performanceMode`, and optional
  native input handfeel overrides.
- Honors `RADIAL_CONFIG_DIR` when launched by the Electron settings page, so the
  native process can use the same saved user configuration directory.
- Uses a per-user single-instance lock to avoid duplicate native hook processes.
- Sends one configured shortcut via `SendInput` when the trigger key is released.
- Supports `COMMAND`, `ACTIVATE_OR_LAUNCH`, `OPEN_PATH`, `OPEN_URL`,
  `PASTE_TEXT`, and basic `PASTE_IMAGE` data URLs.

This low-resource path keeps the runtime focused on the wheel engine, config
loading, hooks, overlay rendering, and action execution. The Electron app still
owns the configuration UI, while the Native runtime is intended to match the
Electron menu behavior and action coverage with a lighter
Direct2D/DirectComposition rendering stack.

## Skin material fallback

Electron remains responsible for the complete visual treatment, including real
image textures, CSS blend modes, acrylic blur, rich grain, and animation-heavy
surface effects. Native deliberately does not decode bitmap textures, create a
bitmap cache, or add image rendering cost to the low-resource path.

When a skin preset includes `imageTexture`, Native treats that as a stable
downgrade: the field is parsed only as "bitmap texture exists", reported through
status as `imageTextureSupported: false` plus `imageTextureFallback: true`, and
otherwise ignored for rendering. The active `textureKind` still drives a cheap
Direct2D approximation:

- `performance`: base colors, existing segment edges, and selected-state cues.
- `balanced`: low-count tint, rim, shadow, and a small texture cue layer.
- `quality`: more visible code-rendered material cues while still avoiding
  bitmap decoding and heavyweight effects.

The status report includes the active `skinId`, `textureKind`, image fallback
state, and enabled material layers under `skinEffects`.

## Default controls

- Hold `` ` `` / VK 192 to open the wheel.
- Move the mouse to select a segment.
- Mouse wheel while open:
  - center area: switch wheel
  - selected segment: switch item in that segment
- Release `` ` `` to run the selected action.
- Press `Esc` while open to cancel.
- Tray menu -> Exit to quit.

Advanced native-only overrides can be added manually to `app-settings.json`:

```json
{
  "radialBackend": "electron",
  "nativeTriggerVk": 192,
  "native": {
    "triggerVk": 192,
    "wheelScale": 1,
    "activeSegmentGrowthScale": 1,
    "performanceMode": "balanced",
    "inputSensitivity": 1.25,
    "deadzone": 40,
    "settleRadius": 60,
    "maxRadius": 155,
    "turnDamping": 0.58,
    "crossDamping": 0.82,
    "tickMs": 16,
    "decayDelayMs": 200,
    "decayFactor": 0.94
  }
}
```

`native.triggerVk` wins over `nativeTriggerVk`. Values are Windows virtual-key
codes. `activeSegmentGrowthScale` follows the main Settings display control and
changes how much the selected native segment expands. The native input fields
are optional handfeel overrides. Lower `turnDamping` makes fast direction
changes less sticky; higher `inputSensitivity` makes sectors switch with less
mouse travel. If omitted, defaults are derived from `performanceMode`.

## Build

Open `RadialNative.vcxproj` in Visual Studio 2026 or build it after installing
the Desktop development with C++ workload.

From the repository root:

```powershell
npm run build:native
npm run check:native
npm run check:native:packaged
npm run check:native:lifecycle
npm run check:native:config
npm run check:native:cursor
npm run check:native:hotkey
npm run check:native:hotkey:packaged
npm run check:native:integration
npm run check:packaged:native-entry
npm run check:packaged:native-entry-runtime
npm run check:packaged:native-launch
npm run check:packaged:native-runtime
npm run collect:packaged:native:manual
npm run collect:packaged:native:manual:verified
npm run check:native:all
```

Direct MSBuild command:

```powershell
msbuild .\native-win32\RadialNative.vcxproj /p:Configuration=Release /p:Platform=x64
```

Repository packaging:

```powershell
npm run build
```

The default package build compiles this native executable first, then packages
Electron and copies `RadialNative.exe`, bundled default config files, and the
root `Start Native Low Resource.cmd` launcher into the packaged output. The
packaged app still opens the Electron UI by default. Use Settings -> Radial
backend to switch the active wheel runtime between Electron and Native, launch
the packaged app with `--native-mode` / `--radial-backend=native` for a one-shot
low-resource backend override, add `--start-minimized` or `--background` to keep
the Electron configuration window hidden for that launch, add
`--exit-after-native-start` to let Electron quit after Native is running, or run
the native executable directly for isolated testing.

After packaging, the lowest-resource user-facing entry is the CMD launcher in
the packaged root:

```powershell
.\release\0.0.0\win-unpacked\Start Native Low Resource.cmd
```

It starts `resources\native-win32\RadialNative.exe` directly, prefers the saved
user config under `%APPDATA%\radial-joystick-helper` when `user-config.json`,
`theme-config.json`, and `app-settings.json` are all present, and falls back to
the bundled config copied into `resources\native-win32\config`.

The developer wrappers can verify and start the same path without persisting
the backend setting:

```powershell
npm run check:packaged:native-entry
npm run check:packaged:native-entry-runtime
npm run check:packaged:native-launch
npm run check:packaged:native-runtime
npm run start:packaged:native
npm run start:packaged:native -- -ViaElectronLauncher -KeepLauncher -ShowWindow
npm run collect:packaged:native:manual -- -Scenario target-window -Notes "tested with target application"
```

The entry check verifies the packaged CMD launcher, direct Native executable,
bundled default config files, and CMD dry-run config resolution. The entry
runtime check additionally calls the packaged CMD launcher, waits for it to
start the exact packaged Native executable, then shuts Native down. The dry-run
command verifies the packaged app path and `resources/native-win32/RadialNative.exe`.
The runtime check launches the packaged Native executable directly, verifies it
becomes resident, then shuts Native down. The start command also uses the direct
packaged Native path by default, which is the lowest-resource launch route. Pass
`-- -ViaElectronLauncher` only when specifically testing the packaged Electron
one-shot launcher.

After real desktop or target-application testing, run `collect:packaged:native:manual` to
capture a JSON report. It verifies that the expected packaged Native executable
is resident, the packaged Electron launcher has exited, no different Native path
is holding the single-instance lock, and the status probe still passes. The
report also includes explicit manual checklist fields for the observations that
still benefit from real target-app testing: `~` opens the wheel, cursor
hide/restore, current monitor placement, sector switching feel, tray exit,
target-window overlay visibility, target-app shortcut triggering, and Settings
backend controls. Each field accepts
`true`, `false`, or `unknown`; explicit `false` values fail the report, and
`collect:packaged:native:manual:verified` requires every field to be `true`.

```powershell
npm run collect:packaged:native:manual:verified -- -Scenario target-window -DesktopOverlayOpensWithTilde true -CursorHidesWhileWheelOpen true -CursorRestoresAfterClose true -CurrentMonitorPlacementCorrect true -SectorSwitchingFeelsSmooth true -TrayExitWorks true -TargetWindowOverlayVisible true -TargetAppShortcutsTrigger true -SettingsBackendControlsWork true
```

The project currently targets the VS 2026 `v145` platform toolset. If you build
with VS 2022 instead, change `PlatformToolset` in `RadialNative.vcxproj` from
`v145` to `v143`.

The project uses Windows SDK libraries: `user32`, `gdi32`, `d2d1`, `d3d11`,
`dcomp`, `dwrite`, `dxgi`, `shell32`, and `ole32`.

At startup the native executable prefers per-monitor-v2 DPI awareness, then
falls back to per-monitor or system DPI awareness. The status report includes
the selected DPI mode.

## Run

Put a `user-config.json` next to the executable, or run it from the repository
root so it can read the existing project `user-config.json`.

From the repository root:

```powershell
npm run start:native
npm run preview:native
npm run preview:native:cursor
```

Noninteractive status check:

```powershell
npm run check:native
npm run check:native:packaged
npm run check:native:lifecycle
npm run check:native:lifecycle:packaged
npm run check:native:config
npm run check:native:config:packaged
npm run check:native:cursor
npm run check:native:cursor:packaged
npm run check:native:hotkey
npm run check:native:hotkey:packaged
npm run check:native:integration
npm run check:packaged:native-entry
npm run check:packaged:native-entry-runtime
npm run check:packaged:native-launch
npm run check:packaged:native-runtime
npm run collect:native:manual
npm run collect:packaged:native:manual
npm run collect:packaged:native:manual:verified
npm run check:native:all
npm run check:native:all:packaged
npm run start:packaged:native
```

These commands ask `RadialNative.exe` to parse the same config files and write a
JSON status report without creating hooks, tray icons, or overlay windows. The
status report also probes the D3D11 -> DXGI -> Direct2D -> DirectComposition
render path with a hidden 8x8 composition surface and one draw pass. It then
creates the real message/overlay windows, registers Raw Input, allocates the
actual overlay render resources, and renders one hidden frame without installing
global hooks or adding a tray icon. It also reports the active monitor rectangle
and computed overlay bounds to catch multi-monitor placement regressions. The
placement block includes `monitorSource`, `cursorAvailable`, and
`cursorWin32Error`, so non-interactive shells that cannot read the desktop
cursor are visible instead of being mistaken for real `(0,0)` cursor placement.
Finally, it briefly installs and removes the low-level keyboard/mouse hooks to
verify hook availability and checks that all configured action types are
supported by the native runtime. It also reports the active skin preset and the
low-cost Native skin effect values used by the Direct2D renderer. The action
compatibility block includes
`supportedTypes`, `unsupportedTypes`, and `unsupportedActions` so the Settings
self-test can show exactly which configured entries still require the Electron
full-visual runtime or are missing required fields such as a URL, path, shortcut,
text, or image data URL. It also reports `pasteTextSupported` and
`pasteImageSupported`; image paste uses Windows Imaging Component to decode
saved image data URLs before placing a bitmap on the clipboard. It also reports
`inputProfile`, which contains the active Raw Input
sensitivity, deadzone, damping, decay, and timer settings used by the current
native process, plus `activeSegmentGrowthScale` for the selected-segment visual
growth. The
`packaged` variant checks the copy under
`release/0.0.0/win-unpacked/resources/native-win32`.

The lifecycle checks start the selected native executable, wait for the same-path
process to be visible, wait a short settle delay, report working set, private
memory, handle count, thread count, and executable size, then stop it and wait
for it to exit. They enforce a
conservative low-resource budget by default: 64 MB working set, 64 MB private
memory, 512 handles, 16 threads, and a 1024 KB executable. They fail if another
`RadialNative.exe` from a different path is already running because the native
runtime uses a per-user single-instance lock. Stop paths first call
`RadialNative.exe --shutdown` so the native process can remove hooks, tray state,
and cursor state before force-stop fallback. The shutdown command uses a
path-specific local event plus the hidden message-window fallback, so scripts
can reliably stop the exact dev or packaged Native executable they started.

`npm run check:native:config` creates a temporary configuration directory,
copies the current user/theme config, writes a temporary per-wheel `skinId`,
writes an `app-settings.json` with Native override values, then verifies that
the status report reflects those values.
This catches regressions in `RADIAL_CONFIG_DIR`, `native.triggerVk`,
`activeSegmentGrowthScale`, shared skin preset parsing, Raw Input handfeel
fields, and `PASTE_IMAGE` compatibility without changing the real user config.

The status report includes `inputSimulation`, which applies the active Native
input profile to synthetic vectors around the first wheel. It verifies the
deadzone stays unselected and every segment can be reached, catching handfeel
configuration regressions before manual testing.

The `check:native:all` commands run the status and lifecycle checks together and
return one aggregate JSON report with the config override probe and Electron
wiring gate, which is the preferred repeatable gate after native runtime changes.
The packaged aggregate also includes the root CMD entry dry-run check.

`npm run check:native:integration` is a static Electron wiring gate. It checks
that the Native backend scripts, packaged resource copy, main-process IPC and
lifecycle hooks, packaged low-resource launch wrapper, root CMD entry, preload
bridge, renderer API types, store defaults, and Settings controls including
visible Native resource metrics are all present.

`npm run preview:native` shows the real DirectComposition overlay for 2.5
seconds and exits. It does not install global keyboard/mouse hooks, does not add
a tray icon, and does not run actions. Use `-- -DurationMs 5000` to extend it;
values are clamped to 250-10000 ms.

`npm run preview:native:cursor` uses the same preview path but also exercises the
native cursor path: it moves the cursor to the wheel center, clips it to a 1px
box, hides it, then restores the original position when the preview exits. Use
this only when you are ready to test cursor hiding behavior.

`npm run check:native:cursor` runs the same cursor path as a bounded automated
check, verifies that the cursor position is restored, and verifies that the
preview process exited. It stops any same-path native process before the check
and remains separate from `check:native:all` because it intentionally moves and
hides the system cursor for a short time. In non-interactive automation hosts
that cannot read the desktop cursor, it reports `skipped: true`.

`npm run check:native:hotkey` starts the resident native runtime, sends the
configured trigger VK (`~` by default), verifies that the real overlay window is
hidden before trigger, visible on keydown, and hidden again on keyup, checks
that the overlay center is inside the current cursor monitor, then exits through
the same `WM_COMMAND` route used by the tray Exit command. Use
`npm run check:native:hotkey:packaged` after packaging. In non-interactive
automation hosts that cannot read the desktop cursor, it reports `skipped:
true`.

`npm run start:native` now waits for the same-path native process to become
visible and prints its PID and working set. If the process exits immediately, the
script fails instead of silently reporting success.

From the Electron console, open Settings -> Native low-resource mode and use the
Self-test / Start / Restart / Stop controls. Electron remains the default
full-visual runtime; these controls only manage or inspect the separate native
process. Start/Restart waits for the same-path `RadialNative.exe` process to be
visible, and Stop waits for it to disappear, so the settings status reflects the
actual native backend lifecycle. The Settings page also exposes the primary
native handfeel controls: input sensitivity, deadzone, and turn damping. Save
and restart Native after changing them.

For target applications, start from a wheel config that maps each action to a
single shortcut or launch command and keep the action surface aligned with the
Electron backend's supported action types. `generic-hotkey-user-config.sample.json`
contains a small generic shortcut/action sample.

## Compatibility notes

- If the target game is elevated, this app must also run elevated for hooks and
  `SendInput` to work reliably.
- While the wheel is open, the native path moves the system cursor to the wheel
  center, clips it to a 1px box, hides it, then restores the original position
  when the wheel closes.
