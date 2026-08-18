param()

$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot

function Add-Check {
  param(
    [System.Collections.ArrayList]$Checks,
    [string]$Name,
    [bool]$Ok,
    [string]$Detail
  )

  [void]$Checks.Add([pscustomobject]@{
    name = $Name
    ok = $Ok
    detail = $Detail
  })
}

function Read-RepoFile {
  param([string]$RelativePath)

  $path = Join-Path $repoRoot $RelativePath
  if (-not (Test-Path -LiteralPath $path)) {
    throw "Required file was not found: $RelativePath"
  }
  Get-Content -LiteralPath $path -Raw -Encoding UTF8
}

function Test-ContainsAll {
  param(
    [string]$Text,
    [string[]]$Needles
  )

  $missing = @()
  foreach ($needle in $Needles) {
    if (-not $Text.Contains($needle)) {
      $missing += $needle
    }
  }
  $missing
}

$checks = [System.Collections.ArrayList]::new()

$packagePath = Join-Path $repoRoot 'package.json'
$package = Get-Content -LiteralPath $packagePath -Raw -Encoding UTF8 | ConvertFrom-Json
$scriptNames = @(
  'build:native',
  'start:native',
  'start:packaged:native',
  'check:packaged:native-entry',
  'check:packaged:native-entry-runtime',
  'check:packaged:native-runtime',
  'collect:native:manual',
  'collect:packaged:native:manual',
  'collect:packaged:native:manual:verified',
  'preview:native',
  'check:native',
  'check:native:lifecycle',
  'check:native:config',
  'check:native:all',
  'check:native:integration',
  'check:native:hotkey',
  'check:native:hotkey:packaged',
  'check:packaged:native-launch'
)
$missingScripts = @()
foreach ($name in $scriptNames) {
  if (-not $package.scripts.PSObject.Properties.Name.Contains($name)) {
    $missingScripts += $name
  }
}
$buildScript = [string]$package.scripts.build
$buildIncludesNative = $buildScript.Contains('build:native') -and $buildScript.Contains('build:app')
$packageDetail = if ($missingScripts.Count -eq 0 -and $buildIncludesNative) {
  'Native scripts are registered and default build runs native before app packaging.'
} else {
  "Missing scripts: $($missingScripts -join ', '); build=$buildScript"
}
Add-Check -Checks $checks -Name 'package scripts' -Ok (($missingScripts.Count -eq 0) -and $buildIncludesNative) -Detail $packageDetail

$packagedLaunchText = Read-RepoFile 'scripts/start-packaged-native.ps1'
$packagedLaunchMissing = Test-ContainsAll $packagedLaunchText @(
  'DryRun',
  'StopAfterStart',
  'KeepLauncher',
  'ViaElectronLauncher',
  'direct-native',
  'RADIAL_CONFIG_DIR',
  '--native-mode',
  '--start-minimized',
  '--exit-after-native-start',
  'launcherExited',
  'release\0.0.0\win-unpacked',
  'Get-ChildItem',
  '*.exe',
  'release\0.0.0\win-unpacked\resources\native-win32\RadialNative.exe'
)
$packagedLaunchDetail = if ($packagedLaunchMissing.Count -eq 0) {
  'Packaged low-resource launch script starts Native directly by default and keeps the Electron one-shot launcher as a diagnostic route.'
} else {
  "Missing tokens: $($packagedLaunchMissing -join ', ')"
}
Add-Check -Checks $checks -Name 'packaged native launch script' -Ok ($packagedLaunchMissing.Count -eq 0) -Detail $packagedLaunchDetail

$manualReportText = Read-RepoFile 'scripts/collect-native-manual-report.ps1'
$manualReportMissing = Test-ContainsAll $manualReportText @(
  'manualChecklist',
  'manualChecklistSummary',
  'RequireManualChecklist',
  'RequireNativeRunning',
  'RequireNoElectronLauncher',
  'DesktopOverlayOpensWithTilde',
  'TargetWindowOverlayVisible',
  'TargetAppShortcutsTrigger',
  'GetForegroundWindow',
  'expectedNativeProcesses',
  'otherNativeProcesses',
  'statusProbe'
)
$manualReportDetail = if ($manualReportMissing.Count -eq 0) {
  'Manual QA report script captures post-test Native process state, desktop foreground context, and status probe evidence.'
} else {
  "Missing tokens: $($manualReportMissing -join ', ')"
}
Add-Check -Checks $checks -Name 'manual native qa report' -Ok ($manualReportMissing.Count -eq 0) -Detail $manualReportDetail

$builderText = Read-RepoFile 'electron-builder.json5'
$builderMissing = Test-ContainsAll $builderText @(
  'native-win32/build/Release/RadialNative.exe',
  'native-win32/RadialNative.exe',
  'native-win32/start-native-low-resource.cmd',
  'Start Native Low Resource.cmd',
  'native-win32/config/user-config.json',
  'native-win32/config/theme-config.json',
  'native-win32/config/app-settings.json'
)
$builderDetail = if ($builderMissing.Count -eq 0) {
  'Native executable, low-resource launcher, and default Native config files are copied into packaged resources.'
} else {
  "Missing tokens: $($builderMissing -join ', ')"
}
Add-Check -Checks $checks -Name 'electron-builder resources' -Ok ($builderMissing.Count -eq 0) -Detail $builderDetail

$nativeLauncherText = Read-RepoFile 'native-win32/start-native-low-resource.cmd'
$nativeLauncherMissing = Test-ContainsAll $nativeLauncherText @(
  'RADIAL_CONFIG_DIR',
  '%APPDATA%\radial-joystick-helper',
  'NATIVE_DIR=%BASE_DIR%resources\native-win32',
  'NATIVE_EXE=%NATIVE_DIR%\RadialNative.exe',
  'resources\native-win32\config',
  'theme-config.json',
  'app-settings.json',
  '--dry-run',
  'UseConfigDirIfComplete',
  'start "" /D "%NATIVE_DIR%" "%NATIVE_EXE%"'
)
$nativeLauncherDetail = if ($nativeLauncherMissing.Count -eq 0) {
  'Packaged low-resource launcher can start Native directly while preferring complete user config and falling back to bundled defaults.'
} else {
  "Missing tokens: $($nativeLauncherMissing -join ', ')"
}
Add-Check -Checks $checks -Name 'packaged native direct launcher' -Ok ($nativeLauncherMissing.Count -eq 0) -Detail $nativeLauncherDetail

$nativeText = Read-RepoFile 'native-win32/src/main.cpp'
$nativeSkinMissing = Test-ContainsAll $nativeText @(
  'NativeSkinMaterial',
  'textureKind',
  'imageTextureSupported',
  'imageTextureFallback',
  'skinPresets',
  'defaultSkinId',
  'skinId',
  'CurrentSkin',
  'DrawSkinShadow',
  'DrawSkinSurface',
  'DrawSkinTextureLayer',
  'DrawSkinRim',
  'skinEffects',
  'ShutdownEventNameForPath',
  'MsgWaitForMultipleObjects',
  'OpenEventW'
)
$nativeSkinDetail = if ($nativeSkinMissing.Count -eq 0) {
  'Native renderer reuses shared skin presets through low-cost Direct2D tint, rim, highlight, and shadow effects.'
} else {
  "Missing tokens: $($nativeSkinMissing -join ', ')"
}
Add-Check -Checks $checks -Name 'native skin material reuse' -Ok ($nativeSkinMissing.Count -eq 0) -Detail $nativeSkinDetail

$nativeClipboardMissing = Test-ContainsAll $nativeText @(
  'IsClipboardWheel',
  'ItemCountForSegment',
  'BuildClipboardDynamicAction',
  'ResolveClipboardSlot',
  'ReadClipboardText',
  'SnapshotClipboardState',
  'RestoreClipboardState',
  'CaptureSelectedText',
  'SaveClipboardSlot',
  'ClearClipboardSlot',
  'SerializeConfig',
  'CLIPBOARD_SAVE_SELECTION',
  'CLIPBOARD_SAVE_CLIPBOARD',
  'CLIPBOARD_CLEAR_SLOT',
  'clipboardDynamicActionsSupported',
  'clipboardWheelCount',
  'clipboardSlotCount',
  'clipboardSavedSlotCount'
)
$nativeClipboardDetail = if ($nativeClipboardMissing.Count -eq 0) {
  'Native runtime supports clipboard wheels with dynamic save-selection, save-clipboard, saved-slot, and clear-slot actions.'
} else {
  "Missing tokens: $($nativeClipboardMissing -join ', ')"
}
Add-Check -Checks $checks -Name 'native clipboard wheel runtime' -Ok ($nativeClipboardMissing.Count -eq 0) -Detail $nativeClipboardDetail

$nativeCursorMissing = Test-ContainsAll $nativeText @(
  'CursorLockReport',
  'JsonCursorLockReport',
  'PreviewReportFileFromArguments',
  '--preview-report',
  'setCenterOk',
  'clipLockOk',
  'restorePositionOk',
  'cursorRestored'
)
$nativeCursorDetail = if ($nativeCursorMissing.Count -eq 0) {
  'Native preview mode can report cursor lock, clip, hide, restore, and internal post-restore cursor evidence.'
} else {
  "Missing tokens: $($nativeCursorMissing -join ', ')"
}
Add-Check -Checks $checks -Name 'native cursor lock reporting' -Ok ($nativeCursorMissing.Count -eq 0) -Detail $nativeCursorDetail

$previewScriptText = Read-RepoFile 'scripts/check-native-preview-cursor.ps1'
$previewScriptMissing = Test-ContainsAll $previewScriptText @(
  '--preview-report',
  'nativeCursorReport',
  'cursorRestored',
  'setCenterOk',
  'clipLockOk',
  'restorePositionOk'
)
$previewScriptDetail = if ($previewScriptMissing.Count -eq 0) {
  'Preview cursor check uses an internal native lock report alongside the desktop cursor probe.'
} else {
  "Missing tokens: $($previewScriptMissing -join ', ')"
}
Add-Check -Checks $checks -Name 'native preview cursor reporting' -Ok ($previewScriptMissing.Count -eq 0) -Detail $previewScriptDetail

$hotkeyScriptText = Read-RepoFile 'scripts/check-native-hotkey-overlay.ps1'
$hotkeyScriptMissing = Test-ContainsAll $hotkeyScriptText @(
  'RadialNativeMessageWindow',
  'RadialNativeOverlayWindow',
  'keybd_event',
  'Send-KeyDown',
  'Send-KeyUp',
  'Wait-WindowVisibility',
  'centerWithinCursorMonitor',
  'stoppedByTrayCommand',
  'PostMessage',
  '1001'
)
$hotkeyScriptDetail = if ($hotkeyScriptMissing.Count -eq 0) {
  'Native hotkey overlay check starts the runtime, drives the trigger key, verifies overlay show/hide, and exits through the tray command route.'
} else {
  "Missing tokens: $($hotkeyScriptMissing -join ', ')"
}
Add-Check -Checks $checks -Name 'native hotkey overlay runtime check' -Ok ($hotkeyScriptMissing.Count -eq 0) -Detail $hotkeyScriptDetail

$mainText = Read-RepoFile 'electron/main.ts'
$mainMissing = Test-ContainsAll $mainText @(
  'get-native-status',
  'check-native-mode',
  'set-radial-backend',
  'start-native-mode',
  'stop-native-mode',
  'RADIAL_CONFIG_DIR',
  'activeRadialBackend',
  'startElectronBackendHook',
  'stopElectronBackendHook',
  'activateNativeBackend',
  'activateElectronBackend',
  'commandLineRadialBackend',
  'commandLineStartsHidden',
  'commandLineExitsAfterNativeStart',
  'nativeLauncherRequested',
  'requestSingleInstanceLock',
  '--native-mode',
  '--radial-backend=',
  '--start-minimized',
  '--exit-after-native-start',
  '--background'
)
$mainDetail = if ($mainMissing.Count -eq 0) {
  'Main process exposes native IPC and switches Electron hooks around native lifecycle.'
} else {
  "Missing tokens: $($mainMissing -join ', ')"
}
Add-Check -Checks $checks -Name 'electron main ipc/lifecycle' -Ok ($mainMissing.Count -eq 0) -Detail $mainDetail

$preloadText = Read-RepoFile 'electron/preload.ts'
$preloadMissing = Test-ContainsAll $preloadText @(
  'getNativeStatus',
  'checkNativeMode',
  'setRadialBackend',
  'startNativeMode',
  'stopNativeMode'
)
$preloadDetail = if ($preloadMissing.Count -eq 0) {
  'Renderer bridge exposes native backend controls.'
} else {
  "Missing tokens: $($preloadMissing -join ', ')"
}
Add-Check -Checks $checks -Name 'preload bridge' -Ok ($preloadMissing.Count -eq 0) -Detail $preloadDetail

$typesText = Read-RepoFile 'src/types/index.ts'
$typesMissing = Test-ContainsAll $typesText @(
  "export type RadialBackend = 'electron' | 'native'",
  "export type WheelKind = 'normal' | 'clipboard'",
  "export type ClipboardSource = 'selection' | 'clipboard'",
  "'CLIPBOARD_SAVE_SELECTION'",
  "'CLIPBOARD_SAVE_CLIPBOARD'",
  "'CLIPBOARD_CLEAR_SLOT'",
  'NativeRuntimeStatus',
  'NativeStatusReport',
  'NativeCheckResult',
  'NativeInputSettings',
  'workingSetMb',
  'privateMemoryMb',
  'handleCount',
  'threadCount',
  'clipboardWheelCount',
  'clipboardSlotCount',
  'clipboardSavedSlotCount',
  'clipboardDynamicActionsSupported'
)
$typesDetail = if ($typesMissing.Count -eq 0) {
  'Native status, checks, backend, and input settings are typed.'
} else {
  "Missing tokens: $($typesMissing -join ', ')"
}
Add-Check -Checks $checks -Name 'shared types' -Ok ($typesMissing.Count -eq 0) -Detail $typesDetail

$apiText = Read-RepoFile 'src/electron-api.d.ts'
$apiMissing = Test-ContainsAll $apiText @(
  'getNativeStatus',
  'checkNativeMode',
  'setRadialBackend',
  'startNativeMode',
  'stopNativeMode'
)
$apiDetail = if ($apiMissing.Count -eq 0) {
  'Window electronAPI includes native backend methods.'
} else {
  "Missing tokens: $($apiMissing -join ', ')"
}
Add-Check -Checks $checks -Name 'renderer api typing' -Ok ($apiMissing.Count -eq 0) -Detail $apiDetail

$storeText = Read-RepoFile 'src/store/index.ts'
$storeMissing = Test-ContainsAll $storeText @(
  "radialBackend: 'electron'",
  'updateNativeInputSetting',
  'inputSensitivity',
  'turnDamping'
)
$storeDetail = if ($storeMissing.Count -eq 0) {
  'Electron remains the default backend and native handfeel defaults are stored.'
} else {
  "Missing tokens: $($storeMissing -join ', ')"
}
Add-Check -Checks $checks -Name 'store defaults' -Ok ($storeMissing.Count -eq 0) -Detail $storeDetail

$settingsText = Read-RepoFile 'src/views/MainConsole/components/SettingsEditor.vue'
$settingsMissing = Test-ContainsAll $settingsText @(
  'handleCheckNative',
  'handleStartNative',
  'handleStopNative',
  'nativeInputSensitivity',
  'updateNativeInputSetting',
  'native-resource-grid',
  'workingSetMb',
  'privateMemoryMb',
  'clipboardWheelCount',
  'clipboardSlotCount',
  'clipboardSavedSlotCount',
  'clipboardDynamicActionsSupported'
)
$settingsDetail = if ($settingsMissing.Count -eq 0) {
  'Settings page exposes native self-test, backend switching, resource metrics, stop, and handfeel controls.'
} else {
  "Missing tokens: $($settingsMissing -join ', ')"
}
Add-Check -Checks $checks -Name 'settings ui controls' -Ok ($settingsMissing.Count -eq 0) -Detail $settingsDetail

$menuStateText = Read-RepoFile 'src/composables/useMenuState.ts'
$menuStateMissing = Test-ContainsAll $menuStateText @(
  'createClipboardAction',
  'resolveClipboardSlotAction',
  "kind === 'clipboard'",
  'CLIPBOARD_SAVE_SELECTION',
  'CLIPBOARD_SAVE_CLIPBOARD',
  'CLIPBOARD_CLEAR_SLOT',
  'wheelIndex',
  'segmentIndex',
  'slotIndex',
  'clipboardSource'
)
$menuStateDetail = if ($menuStateMissing.Count -eq 0) {
  'Electron menu state exposes the same dynamic clipboard-wheel action model that Native mirrors.'
} else {
  "Missing tokens: $($menuStateMissing -join ', ')"
}
Add-Check -Checks $checks -Name 'electron clipboard wheel model' -Ok ($menuStateMissing.Count -eq 0) -Detail $menuStateDetail

$failedChecks = @($checks | Where-Object { -not $_.ok })
$result = [pscustomobject]@{
  ok = $failedChecks.Count -eq 0
  checks = $checks
}

$result | ConvertTo-Json -Depth 6

if ($failedChecks.Count -gt 0) {
  exit 1
}
