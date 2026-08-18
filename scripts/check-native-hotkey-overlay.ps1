param(
  [switch]$Packaged,
  [string]$ExePath,
  [string]$ConfigDir,
  [int]$TriggerVk = 192,
  [int]$StartTimeoutMs = 5000,
  [int]$OverlayTimeoutMs = 2500,
  [int]$StopTimeoutMs = 3000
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
using System.Text;

[StructLayout(LayoutKind.Sequential)]
public struct NativeHotkeyPoint {
  public int X;
  public int Y;
}

[StructLayout(LayoutKind.Sequential)]
public struct NativeHotkeyRect {
  public int Left;
  public int Top;
  public int Right;
  public int Bottom;
}

[StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
public struct NativeHotkeyMonitorInfo {
  public int cbSize;
  public NativeHotkeyRect rcMonitor;
  public NativeHotkeyRect rcWork;
  public uint dwFlags;
}

public static class NativeHotkeyInterop {
  public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);

  [DllImport("user32.dll")]
  public static extern bool EnumWindows(EnumWindowsProc lpEnumFunc, IntPtr lParam);

  [DllImport("user32.dll", CharSet = CharSet.Unicode)]
  public static extern int GetClassName(IntPtr hWnd, StringBuilder lpClassName, int nMaxCount);

  [DllImport("user32.dll")]
  public static extern bool IsWindowVisible(IntPtr hWnd);

  [DllImport("user32.dll")]
  public static extern bool GetWindowRect(IntPtr hWnd, out NativeHotkeyRect rect);

  [DllImport("user32.dll", SetLastError = true)]
  public static extern bool GetCursorPos(out NativeHotkeyPoint point);

  [DllImport("user32.dll", SetLastError = true)]
  public static extern bool SetCursorPos(int x, int y);

  [DllImport("user32.dll")]
  public static extern void keybd_event(byte bVk, byte bScan, uint dwFlags, UIntPtr dwExtraInfo);

  [DllImport("user32.dll")]
  public static extern bool PostMessage(IntPtr hWnd, uint msg, UIntPtr wParam, IntPtr lParam);

  [DllImport("user32.dll")]
  public static extern IntPtr MonitorFromPoint(NativeHotkeyPoint point, uint flags);

  [DllImport("user32.dll", CharSet = CharSet.Unicode)]
  public static extern bool GetMonitorInfo(IntPtr monitor, ref NativeHotkeyMonitorInfo info);

  public static IntPtr FindWindowByClass(string className) {
    IntPtr found = IntPtr.Zero;
    EnumWindows((hWnd, lParam) => {
      StringBuilder buffer = new StringBuilder(256);
      GetClassName(hWnd, buffer, buffer.Capacity);
      if (String.Equals(buffer.ToString(), className, StringComparison.Ordinal)) {
        found = hWnd;
        return false;
      }
      return true;
    }, IntPtr.Zero);
    return found;
  }
}
"@

function ConvertTo-RectObject {
  param($Rect)

  [pscustomobject]@{
    left = $Rect.Left
    top = $Rect.Top
    right = $Rect.Right
    bottom = $Rect.Bottom
    width = $Rect.Right - $Rect.Left
    height = $Rect.Bottom - $Rect.Top
  }
}

function ConvertTo-PointObject {
  param($Point)

  [pscustomobject]@{
    x = $Point.X
    y = $Point.Y
  }
}

function Test-PointInsideRect {
  param(
    [int]$X,
    [int]$Y,
    $Rect
  )

  return $X -ge $Rect.Left -and $X -le $Rect.Right -and $Y -ge $Rect.Top -and $Y -le $Rect.Bottom
}

function Get-WindowProbe {
  param([string]$ClassName)

  $hwnd = [NativeHotkeyInterop]::FindWindowByClass($ClassName)
  if ($hwnd -eq [IntPtr]::Zero) {
    return [pscustomobject]@{
      exists = $false
      visible = $false
      hwnd = '0x0000000000000000'
      rect = $null
    }
  }

  $rect = New-Object NativeHotkeyRect
  [void][NativeHotkeyInterop]::GetWindowRect($hwnd, [ref]$rect)
  return [pscustomobject]@{
    exists = $true
    visible = [NativeHotkeyInterop]::IsWindowVisible($hwnd)
    hwnd = ('0x{0:X16}' -f $hwnd.ToInt64())
    rect = ConvertTo-RectObject $rect
  }
}

function Get-CursorProbe {
  $point = New-Object NativeHotkeyPoint
  $ok = [NativeHotkeyInterop]::GetCursorPos([ref]$point)
  $errorCode = if ($ok) { 0 } else { [Runtime.InteropServices.Marshal]::GetLastWin32Error() }
  return [pscustomobject]@{
    ok = $ok
    point = $point
    win32Error = $errorCode
  }
}

function Get-MonitorProbe {
  param($Point)

  $monitor = [NativeHotkeyInterop]::MonitorFromPoint($Point, 2)
  if ($monitor -eq [IntPtr]::Zero) {
    return [pscustomobject]@{
      available = $false
      rect = $null
    }
  }

  $info = New-Object NativeHotkeyMonitorInfo
  $info.cbSize = [Runtime.InteropServices.Marshal]::SizeOf([type][NativeHotkeyMonitorInfo])
  $ok = [NativeHotkeyInterop]::GetMonitorInfo($monitor, [ref]$info)
  return [pscustomobject]@{
    available = [bool]$ok
    rect = if ($ok) { ConvertTo-RectObject $info.rcMonitor } else { $null }
  }
}

function Send-KeyDown {
  param([int]$Vk)
  [NativeHotkeyInterop]::keybd_event([byte]$Vk, 0, 0, [UIntPtr]::Zero)
}

function Send-KeyUp {
  param([int]$Vk)
  [NativeHotkeyInterop]::keybd_event([byte]$Vk, 0, 2, [UIntPtr]::Zero)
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
    $shutdownProcess = Start-Process -FilePath $resolvedExePath `
      -ArgumentList @('--shutdown') `
      -WorkingDirectory (Split-Path -Parent $resolvedExePath) `
      -WindowStyle Hidden `
      -PassThru
    if (-not $shutdownProcess.WaitForExit($StopTimeoutMs)) {
      Stop-Process -Id $shutdownProcess.Id -Force
    }
  }

  $remaining = @(Wait-NativeProcessState -Running $false -TimeoutMs $StopTimeoutMs)
  if ($remaining.Count -gt 0) {
    $remaining | Stop-Process -Force
  }
}

function Wait-WindowVisibility {
  param(
    [string]$ClassName,
    [bool]$Visible,
    [int]$TimeoutMs
  )

  $deadline = [DateTimeOffset]::UtcNow.AddMilliseconds($TimeoutMs)
  $probe = Get-WindowProbe $ClassName
  while ((-not $probe.exists -or $probe.visible -ne $Visible) -and ([DateTimeOffset]::UtcNow -lt $deadline)) {
    Start-Sleep -Milliseconds 50
    $probe = Get-WindowProbe $ClassName
  }
  return $probe
}

$cursorProbeBefore = Get-CursorProbe
if (-not $cursorProbeBefore.ok) {
  [pscustomobject]@{
    ok = $true
    skipped = $true
    executablePath = $resolvedExePath
    cursorApiAvailable = $false
    win32Error = $cursorProbeBefore.win32Error
    reason = 'The current shell cannot read the interactive desktop cursor position.'
  } | ConvertTo-Json -Depth 5
  exit 0
}

$otherProcesses = @(Get-OtherNativeProcesses)
if ($otherProcesses.Count -gt 0) {
  $summary = ($otherProcesses | ForEach-Object { "PID $($_.Id): $($_.Path)" }) -join '; '
  throw "Another RadialNative.exe is already running and may hold the single-instance lock: $summary"
}

$cursorBefore = $cursorProbeBefore.point
$monitorBefore = Get-MonitorProbe $cursorBefore
$startedProcess = $null
$messageProbe = $null
$overlayBefore = $null
$overlayOpen = $null
$overlayClosed = $null
$trayCommandPosted = $false
$stoppedByCommand = $false

try {
  Stop-SamePathNativeProcesses
  $remainingBeforeStart = @(Wait-NativeProcessState -Running $false -TimeoutMs $StopTimeoutMs)
  if ($remainingBeforeStart.Count -gt 0) {
    throw "Existing native process did not stop before hotkey overlay check: $($remainingBeforeStart.Id -join ', ')"
  }

  $env:RADIAL_CONFIG_DIR = [System.IO.Path]::GetFullPath($configDirPath)
  $startedProcess = Start-Process -FilePath $resolvedExePath `
    -WorkingDirectory (Split-Path -Parent $resolvedExePath) `
    -WindowStyle Hidden `
    -PassThru

  $startedProcesses = @(Wait-NativeProcessState -Running $true -TimeoutMs $StartTimeoutMs)
  if ($startedProcesses.Count -eq 0) {
    if ($startedProcess.HasExited) {
      throw "Native hotkey overlay check failed: process exited with code $($startedProcess.ExitCode)."
    }
    throw 'Native hotkey overlay check failed: process did not become visible by exact path.'
  }

  $messageProbe = Wait-WindowVisibility -ClassName 'RadialNativeMessageWindow' -Visible $false -TimeoutMs $StartTimeoutMs
  if (-not $messageProbe.exists) {
    throw 'Native message window was not created.'
  }

  $overlayBefore = Get-WindowProbe 'RadialNativeOverlayWindow'
  if (-not $overlayBefore.exists) {
    throw 'Native overlay window was not created.'
  }
  if ($overlayBefore.visible) {
    throw 'Native overlay window was visible before trigger keydown.'
  }

  Send-KeyDown -Vk $TriggerVk
  $overlayOpen = Wait-WindowVisibility -ClassName 'RadialNativeOverlayWindow' -Visible $true -TimeoutMs $OverlayTimeoutMs
  if (-not ($overlayOpen.exists -and $overlayOpen.visible)) {
    throw "Native overlay did not become visible after trigger VK $TriggerVk keydown."
  }
  if (-not $overlayOpen.rect -or $overlayOpen.rect.width -le 0 -or $overlayOpen.rect.height -le 0) {
    throw 'Native overlay was visible but had an invalid window rectangle.'
  }

  Send-KeyUp -Vk $TriggerVk
  $overlayClosed = Wait-WindowVisibility -ClassName 'RadialNativeOverlayWindow' -Visible $false -TimeoutMs $OverlayTimeoutMs
  if ($overlayClosed.exists -and $overlayClosed.visible) {
    throw "Native overlay did not hide after trigger VK $TriggerVk keyup."
  }

  $messageHwnd = [Convert]::ToInt64($messageProbe.hwnd.Substring(2), 16)
  $messageHandle = [IntPtr]::new($messageHwnd)
  $trayCommand = [UIntPtr]::new([uint32]1001)
  $trayCommandPosted = [NativeHotkeyInterop]::PostMessage($messageHandle, 0x0111, $trayCommand, [IntPtr]::Zero)
  if (-not $trayCommandPosted) {
    throw 'Native message window did not accept the tray exit WM_COMMAND.'
  }
  $remainingAfterCommand = @(Wait-NativeProcessState -Running $false -TimeoutMs $StopTimeoutMs)
  $stoppedByCommand = $remainingAfterCommand.Count -eq 0
  if (-not $stoppedByCommand) {
    throw "Native process did not exit after tray exit WM_COMMAND: $($remainingAfterCommand.Id -join ', ')"
  }

  $overlayCenter = [pscustomobject]@{
    x = [int](($overlayOpen.rect.left + $overlayOpen.rect.right) / 2)
    y = [int](($overlayOpen.rect.top + $overlayOpen.rect.bottom) / 2)
  }
  $centerWithinCursorMonitor = if ($monitorBefore.available -and $monitorBefore.rect) {
    Test-PointInsideRect -X $overlayCenter.x -Y $overlayCenter.y -Rect ([pscustomobject]@{
      Left = $monitorBefore.rect.left
      Top = $monitorBefore.rect.top
      Right = $monitorBefore.rect.right
      Bottom = $monitorBefore.rect.bottom
    })
  } else {
    $false
  }

  [pscustomobject]@{
    ok = $true
    skipped = $false
    target = if ($Packaged) { 'packaged' } else { 'dev' }
    executablePath = $resolvedExePath
    configDirectory = [System.IO.Path]::GetFullPath($configDirPath)
    triggerVk = $TriggerVk
    processId = $startedProcess.Id
    cursorBefore = ConvertTo-PointObject $cursorBefore
    cursorMonitor = $monitorBefore
    messageWindow = $messageProbe
    overlayBefore = $overlayBefore
    overlayOpen = $overlayOpen
    overlayClosed = $overlayClosed
    overlayCenter = $overlayCenter
    centerWithinCursorMonitor = $centerWithinCursorMonitor
    trayCommandPosted = [bool]$trayCommandPosted
    stoppedByTrayCommand = [bool]$stoppedByCommand
    startTimeoutMs = $StartTimeoutMs
    overlayTimeoutMs = $OverlayTimeoutMs
    stopTimeoutMs = $StopTimeoutMs
  } | ConvertTo-Json -Depth 6
} finally {
  Send-KeyUp -Vk $TriggerVk
  [void][NativeHotkeyInterop]::SetCursorPos($cursorBefore.X, $cursorBefore.Y)
  Stop-SamePathNativeProcesses
}
