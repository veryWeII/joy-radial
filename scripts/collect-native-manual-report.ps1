param(
  [switch]$Packaged,
  [switch]$RequireNativeRunning,
  [switch]$RequireNoElectronLauncher,
  [switch]$RequireManualChecklist,
  [string]$Scenario = 'desktop',
  [string]$Notes = '',
  [string]$OutputPath,
  [ValidateSet('true', 'false', 'unknown')]
  [string]$DesktopOverlayOpensWithTilde = 'unknown',
  [ValidateSet('true', 'false', 'unknown')]
  [string]$CursorHidesWhileWheelOpen = 'unknown',
  [ValidateSet('true', 'false', 'unknown')]
  [string]$CursorRestoresAfterClose = 'unknown',
  [ValidateSet('true', 'false', 'unknown')]
  [string]$CurrentMonitorPlacementCorrect = 'unknown',
  [ValidateSet('true', 'false', 'unknown')]
  [string]$SectorSwitchingFeelsSmooth = 'unknown',
  [ValidateSet('true', 'false', 'unknown')]
  [string]$TrayExitWorks = 'unknown',
  [ValidateSet('true', 'false', 'unknown')]
  [string]$TargetWindowOverlayVisible = 'unknown',
  [ValidateSet('true', 'false', 'unknown')]
  [string]$TargetAppShortcutsTrigger = 'unknown',
  [ValidateSet('true', 'false', 'unknown')]
  [string]$SettingsBackendControlsWork = 'unknown'
)

$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$checkScript = Join-Path $PSScriptRoot 'check-native.ps1'
$devNativePath = Join-Path $repoRoot 'native-win32\build\Release\RadialNative.exe'
$packagedDir = Join-Path $repoRoot 'release\0.0.0\win-unpacked'
$packagedNativePath = Join-Path $packagedDir 'resources\native-win32\RadialNative.exe'
$targetNativePath = if ($Packaged) { $packagedNativePath } else { $devNativePath }

function Resolve-PackagedAppPath {
  if (-not (Test-Path -LiteralPath $packagedDir)) {
    return $null
  }

  $executables = @(
    Get-ChildItem -LiteralPath $packagedDir -Filter '*.exe' -File |
      Where-Object { $_.Name -ine 'RadialNative.exe' -and $_.Name -notmatch 'unins|setup' } |
      Sort-Object -Property Name
  )

  if ($executables.Count -eq 0) {
    return $null
  }

  $executables[0].FullName
}

$packagedAppPath = Resolve-PackagedAppPath
$resolvedTargetNativePath = [System.IO.Path]::GetFullPath($targetNativePath)
$resolvedPackagedAppPath = if ($packagedAppPath) { [System.IO.Path]::GetFullPath($packagedAppPath) } else { $null }

function ConvertTo-ProcessSummary {
  param($Processes)

  @(@($Processes) | ForEach-Object {
    $startTime = $null
    try {
      $startTime = $_.StartTime.ToString('o')
    } catch {
      $startTime = $null
    }

    [pscustomobject]@{
      id = $_.Id
      processName = $_.ProcessName
      path = $_.Path
      workingSetMb = [Math]::Round($_.WorkingSet64 / 1MB, 2)
      privateMemoryMb = [Math]::Round($_.PrivateMemorySize64 / 1MB, 2)
      handleCount = $_.HandleCount
      threadCount = $_.Threads.Count
      startTime = $startTime
    }
  })
}

function Get-ProcessesByPath {
  param([string]$Path)

  if (-not $Path) {
    return @()
  }

  Get-Process -ErrorAction SilentlyContinue |
    Where-Object {
      try {
        $_.Path -and ([System.IO.Path]::GetFullPath($_.Path) -ieq $Path)
      } catch {
        $false
      }
    }
}

function Get-OtherNativeProcesses {
  Get-Process -Name RadialNative -ErrorAction SilentlyContinue |
    Where-Object {
      try {
        -not ($_.Path -and ([System.IO.Path]::GetFullPath($_.Path) -ieq $resolvedTargetNativePath))
      } catch {
        $true
      }
    }
}

function Get-DesktopSnapshot {
  if (-not ('NativeManualQaProbe' -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Text;

public static class NativeManualQaProbe {
  [StructLayout(LayoutKind.Sequential)]
  public struct POINT {
    public int X;
    public int Y;
  }

  [DllImport("user32.dll")]
  public static extern IntPtr GetForegroundWindow();

  [DllImport("user32.dll", CharSet = CharSet.Unicode)]
  public static extern int GetWindowText(IntPtr hWnd, StringBuilder text, int count);

  [DllImport("user32.dll")]
  public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint processId);

  [DllImport("user32.dll")]
  public static extern bool GetCursorPos(out POINT point);
}
"@
  }

  $hwnd = [NativeManualQaProbe]::GetForegroundWindow()
  $titleBuilder = [System.Text.StringBuilder]::new(512)
  $null = [NativeManualQaProbe]::GetWindowText($hwnd, $titleBuilder, $titleBuilder.Capacity)
  $foregroundProcessId = [uint32]0
  $null = [NativeManualQaProbe]::GetWindowThreadProcessId($hwnd, [ref]$foregroundProcessId)
  $point = New-Object NativeManualQaProbe+POINT
  $cursorAvailable = [NativeManualQaProbe]::GetCursorPos([ref]$point)

  [pscustomobject]@{
    foregroundHwnd = $hwnd.ToInt64()
    foregroundProcessId = [int]$foregroundProcessId
    foregroundTitle = $titleBuilder.ToString()
    cursorAvailable = [bool]$cursorAvailable
    cursor = if ($cursorAvailable) {
      [pscustomobject]@{ x = $point.X; y = $point.Y }
    } else {
      $null
    }
  }
}

function Get-NativeStatusProbe {
  $checkArgs = @{}
  if ($Packaged) {
    $checkArgs.Packaged = $true
  }

  try {
    $statusText = (& $checkScript @checkArgs) -join [Environment]::NewLine
    $status = $statusText | ConvertFrom-Json
    [pscustomobject]@{
      ok = [bool]$status.ok
      error = $null
      status = $status
    }
  } catch {
    [pscustomobject]@{
      ok = $false
      error = $_.Exception.Message
      status = $null
    }
  }
}

function Convert-ManualValue {
  param([string]$Value)

  if ($Value -eq 'true') {
    return $true
  }
  if ($Value -eq 'false') {
    return $false
  }
  return $null
}

function Get-ManualChecklistSummary {
  param([System.Collections.Specialized.OrderedDictionary]$Checklist)

  $missing = @()
  $failed = @()
  $passed = @()
  foreach ($key in $Checklist.Keys) {
    if ($null -eq $Checklist[$key]) {
      $missing += $key
    } elseif ($Checklist[$key] -eq $false) {
      $failed += $key
    } else {
      $passed += $key
    }
  }

  [pscustomobject]@{
    required = [bool]$RequireManualChecklist
    ok = [bool]($failed.Count -eq 0 -and (-not $RequireManualChecklist -or $missing.Count -eq 0))
    total = $Checklist.Count
    passedCount = $passed.Count
    failedCount = $failed.Count
    missingCount = $missing.Count
    passed = @($passed)
    failed = @($failed)
    missing = @($missing)
  }
}

$targetNativeProcesses = @(Get-ProcessesByPath $resolvedTargetNativePath)
$otherNativeProcesses = @(Get-OtherNativeProcesses)
$packagedAppProcesses = @(Get-ProcessesByPath $resolvedPackagedAppPath)
$electronDevProcesses = @(
  Get-Process -Name electron -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -like "*$([System.IO.Path]::GetFileName($repoRoot))*" -or $_.Path -like '*node_modules\electron*' }
)
$statusProbe = Get-NativeStatusProbe
$desktopSnapshot = Get-DesktopSnapshot

$expectedNativeRunning = $targetNativeProcesses.Count -gt 0
$noElectronLauncher = $packagedAppProcesses.Count -eq 0
$manualChecklist = [ordered]@{
  desktopOverlayOpensWithTilde = Convert-ManualValue $DesktopOverlayOpensWithTilde
  cursorHidesWhileWheelOpen = Convert-ManualValue $CursorHidesWhileWheelOpen
  cursorRestoresAfterClose = Convert-ManualValue $CursorRestoresAfterClose
  currentMonitorPlacementCorrect = Convert-ManualValue $CurrentMonitorPlacementCorrect
  sectorSwitchingFeelsSmooth = Convert-ManualValue $SectorSwitchingFeelsSmooth
  trayExitWorks = Convert-ManualValue $TrayExitWorks
  targetWindowOverlayVisible = Convert-ManualValue $TargetWindowOverlayVisible
  targetAppShortcutsTrigger = Convert-ManualValue $TargetAppShortcutsTrigger
  settingsBackendControlsWork = Convert-ManualValue $SettingsBackendControlsWork
}
$manualChecklistSummary = Get-ManualChecklistSummary $manualChecklist
$manualGateOk = (-not $RequireNativeRunning -or $expectedNativeRunning) -and
  (-not $RequireNoElectronLauncher -or $noElectronLauncher) -and
  $statusProbe.ok -and
  $manualChecklistSummary.ok

$report = [pscustomobject]@{
  ok = [bool]$manualGateOk
  target = if ($Packaged) { 'packaged' } else { 'dev' }
  scenario = $Scenario
  notes = $Notes
  collectedAt = [DateTimeOffset]::Now.ToString('o')
  requirements = [pscustomobject]@{
    requireNativeRunning = [bool]$RequireNativeRunning
    requireNoElectronLauncher = [bool]$RequireNoElectronLauncher
    requireManualChecklist = [bool]$RequireManualChecklist
  }
  paths = [pscustomobject]@{
    repoRoot = [System.IO.Path]::GetFullPath($repoRoot)
    expectedNativePath = $resolvedTargetNativePath
    packagedAppPath = $resolvedPackagedAppPath
  }
  desktop = $desktopSnapshot
  processState = [pscustomobject]@{
    expectedNativeRunning = $expectedNativeRunning
    noElectronLauncher = $noElectronLauncher
    expectedNativeProcesses = @(ConvertTo-ProcessSummary $targetNativeProcesses)
    otherNativeProcesses = @(ConvertTo-ProcessSummary $otherNativeProcesses)
    packagedAppProcesses = @(ConvertTo-ProcessSummary $packagedAppProcesses)
    electronDevProcesses = @(ConvertTo-ProcessSummary $electronDevProcesses)
  }
  statusProbe = $statusProbe
  manualChecklist = $manualChecklist
  manualChecklistSummary = $manualChecklistSummary
}

$json = $report | ConvertTo-Json -Depth 10
if ($OutputPath) {
  $resolvedOutputPath = [System.IO.Path]::GetFullPath($OutputPath)
  $outputDir = Split-Path -Parent $resolvedOutputPath
  if ($outputDir -and -not (Test-Path -LiteralPath $outputDir)) {
    New-Item -ItemType Directory -Path $outputDir | Out-Null
  }
  Set-Content -LiteralPath $resolvedOutputPath -Value $json -Encoding UTF8
}

$json

if (-not $manualGateOk) {
  exit 1
}
