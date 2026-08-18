param(
  [switch]$Packaged,
  [string]$ExePath,
  [string]$ConfigDir,
  [int]$DurationMs = 2500
)

$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$defaultDevExePath = Join-Path $repoRoot 'native-win32\build\Release\RadialNative.exe'
$defaultPackagedExePath = Join-Path $repoRoot 'release\0.0.0\win-unpacked\resources\native-win32\RadialNative.exe'
$exePath = if ($ExePath) {
  $ExePath
} elseif ($Packaged) {
  $defaultPackagedExePath
} else {
  $defaultDevExePath
}
$configDirPath = if ($ConfigDir) { $ConfigDir } else { $repoRoot }
$buildScript = Join-Path $PSScriptRoot 'build-native.ps1'
$boundedDurationMs = [Math]::Min([Math]::Max($DurationMs, 250), 10000)
$resolvedExePath = [System.IO.Path]::GetFullPath($exePath)

if (-not (Test-Path -LiteralPath $exePath) -and -not $Packaged -and -not $ExePath) {
  & $buildScript
}

if (-not (Test-Path -LiteralPath $exePath)) {
  throw "Native executable was not found: $exePath"
}

if (-not (Test-Path -LiteralPath $configDirPath)) {
  throw "Config directory was not found: $configDirPath"
}

Add-Type @"
using System;
using System.Runtime.InteropServices;
[StructLayout(LayoutKind.Sequential)]
public struct NativeCursorPoint {
  public int X;
  public int Y;
}
public static class NativeCursorInterop {
  [DllImport("user32.dll", SetLastError=true)]
  public static extern bool GetCursorPos(out NativeCursorPoint point);
  [DllImport("user32.dll", SetLastError=true)]
  public static extern bool SetCursorPos(int x, int y);
}
"@

function Get-CursorProbe {
  $point = New-Object NativeCursorPoint
  $ok = [NativeCursorInterop]::GetCursorPos([ref]$point)
  $errorCode = if ($ok) { 0 } else { [Runtime.InteropServices.Marshal]::GetLastWin32Error() }
  return [pscustomobject]@{
    ok = $ok
    point = $point
    win32Error = $errorCode
  }
}

function Get-CursorPoint {
  $probe = Get-CursorProbe
  if (-not $probe.ok) {
    throw "Failed to read cursor position. Win32 error: $($probe.win32Error)."
  }
  return $probe.point
}

function Get-SamePathNativeProcesses {
  Get-Process -Name RadialNative -ErrorAction SilentlyContinue |
    Where-Object {
      try {
        $_.Path -and ([System.IO.Path]::GetFullPath($_.Path) -ieq $resolvedExePath)
      } catch {
        $false
      }
    }
}

function Get-OtherNativeProcesses {
  Get-Process -Name RadialNative -ErrorAction SilentlyContinue |
    Where-Object {
      try {
        -not ($_.Path -and ([System.IO.Path]::GetFullPath($_.Path) -ieq $resolvedExePath))
      } catch {
        $true
      }
    }
}

function Wait-NativeProcessState {
  param(
    [bool]$Running,
    [int]$TimeoutMs
  )

  $deadline = [DateTimeOffset]::UtcNow.AddMilliseconds($TimeoutMs)
  $processes = @(Get-SamePathNativeProcesses)
  while ((($processes.Count -gt 0) -ne $Running) -and ([DateTimeOffset]::UtcNow -lt $deadline)) {
    Start-Sleep -Milliseconds 100
    $processes = @(Get-SamePathNativeProcesses)
  }
  return $processes
}

function Stop-SamePathNativeProcesses {
  if (Test-Path -LiteralPath $resolvedExePath) {
    Start-Process -FilePath $resolvedExePath `
      -ArgumentList @('--shutdown') `
      -WorkingDirectory (Split-Path -Parent $resolvedExePath) `
      -WindowStyle Hidden `
      -Wait
  }

  $remaining = @(Wait-NativeProcessState -Running $false -TimeoutMs 3000)
  if ($remaining.Count -gt 0) {
    $remaining | Stop-Process -Force
  }
}

$otherProcesses = @(Get-OtherNativeProcesses)
if ($otherProcesses.Count -gt 0) {
  $summary = ($otherProcesses | ForEach-Object { "PID $($_.Id): $($_.Path)" }) -join '; '
  throw "Another RadialNative.exe is already running and may hold the single-instance lock: $summary"
}

$existingBeforeStart = @(Get-SamePathNativeProcesses)
if ($existingBeforeStart.Count -gt 0) {
  Stop-SamePathNativeProcesses
}

$remainingBeforeStart = @(Wait-NativeProcessState -Running $false -TimeoutMs 3000)
if ($remainingBeforeStart.Count -gt 0) {
  throw "Existing native process did not stop before cursor preview check: $($remainingBeforeStart.Id -join ', ')"
}

$env:RADIAL_CONFIG_DIR = [System.IO.Path]::GetFullPath($configDirPath)
$cursorProbeBefore = Get-CursorProbe
if (-not $cursorProbeBefore.ok) {
  [pscustomobject]@{
    ok = $true
    skipped = $true
    executablePath = $resolvedExePath
    durationMs = $boundedDurationMs
    cursorApiAvailable = $false
    win32Error = $cursorProbeBefore.win32Error
    reason = 'The current shell cannot read the interactive desktop cursor position.'
    stoppedExistingProcessIds = @($existingBeforeStart | ForEach-Object { $_.Id })
  } | ConvertTo-Json -Depth 4
  exit 0
}

$cursorBefore = $cursorProbeBefore.point
$process = $null
$cursorAfter = $null
$previewReportPath = Join-Path ([System.IO.Path]::GetTempPath()) ("radial-native-preview-cursor-{0}.json" -f ([System.Guid]::NewGuid().ToString('N')))

try {
  $process = Start-Process -FilePath $exePath `
    -ArgumentList @('--preview-ms', [string]$boundedDurationMs, '--preview-lock-cursor', '--preview-report', $previewReportPath) `
    -WorkingDirectory (Split-Path -Parent $exePath) `
    -WindowStyle Hidden `
    -PassThru

  if (-not $process.WaitForExit($boundedDurationMs + 5000)) {
    try { $process.Kill() } catch {}
    throw 'Native cursor preview timed out.'
  }

  if ($process.ExitCode -ne 0) {
    throw "Native cursor preview failed with exit code $($process.ExitCode)."
  }

  $remaining = @(Wait-NativeProcessState -Running $false -TimeoutMs 3000)
  if ($remaining.Count -gt 0) {
    throw "Native cursor preview left process running: $($remaining.Id -join ', ')"
  }

  if (-not (Test-Path -LiteralPath $previewReportPath)) {
    throw "Native cursor preview did not write its internal cursor report: $previewReportPath"
  }
  $nativeCursorReport = Get-Content -LiteralPath $previewReportPath -Raw -Encoding UTF8 | ConvertFrom-Json
  if (-not $nativeCursorReport.requested) {
    throw 'Native cursor preview report did not record a cursor-lock request.'
  }
  if (-not $nativeCursorReport.originalCursorAvailable) {
    throw "Native cursor preview could not read original cursor position. Win32 error: $($nativeCursorReport.originalCursorWin32Error)."
  }
  if (-not $nativeCursorReport.setCenterOk) {
    throw "Native cursor preview could not move cursor to wheel center. Win32 error: $($nativeCursorReport.setCenterWin32Error)."
  }
  if (-not $nativeCursorReport.clipLockOk) {
    throw "Native cursor preview could not clip cursor to wheel center. Win32 error: $($nativeCursorReport.clipLockWin32Error)."
  }
  if (-not $nativeCursorReport.unlockCalled) {
    throw 'Native cursor preview report did not record cursor unlock.'
  }
  if (-not $nativeCursorReport.restoreClipOk) {
    throw "Native cursor preview could not restore cursor clip rectangle. Win32 error: $($nativeCursorReport.restoreClipWin32Error)."
  }
  if (-not $nativeCursorReport.restorePositionOk) {
    throw "Native cursor preview could not restore cursor position. Win32 error: $($nativeCursorReport.restorePositionWin32Error)."
  }
  if (-not $nativeCursorReport.cursorRestored) {
    throw "Native cursor preview internal restore check failed. Before: $($nativeCursorReport.originalCursor.x),$($nativeCursorReport.originalCursor.y); after: $($nativeCursorReport.cursorAfterRestore.x),$($nativeCursorReport.cursorAfterRestore.y)."
  }

  $cursorAfter = Get-CursorPoint
  $externalRestored = $cursorBefore.X -eq $cursorAfter.X -and $cursorBefore.Y -eq $cursorAfter.Y

  $result = [pscustomobject]@{
    ok = $true
    executablePath = $resolvedExePath
    durationMs = $boundedDurationMs
    cursorBefore = $cursorBefore
    cursorAfter = $cursorAfter
    cursorRestored = [bool]$nativeCursorReport.cursorRestored
    externalCursorRestored = $externalRestored
    nativeCursorReport = $nativeCursorReport
    processId = $process.Id
    exitCode = $process.ExitCode
    stoppedExistingProcessIds = @($existingBeforeStart | ForEach-Object { $_.Id })
  }
  $result | ConvertTo-Json -Depth 4
} finally {
  if (-not $cursorAfter) {
    try {
      $cursorAfter = Get-CursorPoint
    } catch {
      $cursorAfter = $null
    }
  }
  if ($cursorBefore) {
    [void][NativeCursorInterop]::SetCursorPos($cursorBefore.X, $cursorBefore.Y)
  }
  if ($previewReportPath -and (Test-Path -LiteralPath $previewReportPath)) {
    Remove-Item -LiteralPath $previewReportPath -Force
  }
}
