param(
  [switch]$DryRun,
  [switch]$ShowWindow,
  [switch]$KeepLauncher,
  [switch]$ViaElectronLauncher,
  [switch]$StopAfterStart,
  [string]$ConfigDir,
  [int]$StartTimeoutMs = 5000,
  [int]$SettleMs = 750,
  [int]$LauncherExitTimeoutMs = 5000,
  [int]$StopTimeoutMs = 3000
)

$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$packagedDir = Join-Path $repoRoot 'release\0.0.0\win-unpacked'
# Expected copied Native path: release\0.0.0\win-unpacked\resources\native-win32\RadialNative.exe
$nativePath = Join-Path $packagedDir 'resources\native-win32\RadialNative.exe'
$appArguments = @('--native-mode')
$configDirPath = if ($ConfigDir) { $ConfigDir } else { $repoRoot }
$exitAfterNativeStart = $ViaElectronLauncher -and -not $KeepLauncher -and -not $ShowWindow

if (-not $ShowWindow) {
  $appArguments += '--start-minimized'
}
if ($exitAfterNativeStart) {
  $appArguments += '--exit-after-native-start'
}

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

  return $executables[0].FullName
}

$appPath = Resolve-PackagedAppPath
$resolvedAppPath = if ($appPath) { [System.IO.Path]::GetFullPath($appPath) } else { $null }
$resolvedNativePath = [System.IO.Path]::GetFullPath($nativePath)

function Get-SamePathNativeProcesses {
  Get-Process -Name RadialNative -ErrorAction SilentlyContinue |
    Where-Object {
      try {
        $_.Path -and ([System.IO.Path]::GetFullPath($_.Path) -ieq $resolvedNativePath)
      } catch {
        $false
      }
    }
}

function Get-OtherNativeProcesses {
  Get-Process -Name RadialNative -ErrorAction SilentlyContinue |
    Where-Object {
      try {
        -not ($_.Path -and ([System.IO.Path]::GetFullPath($_.Path) -ieq $resolvedNativePath))
      } catch {
        $true
      }
    }
}

function Get-SamePathAppProcesses {
  if (-not $resolvedAppPath) {
    return @()
  }

  Get-Process -ErrorAction SilentlyContinue |
    Where-Object {
      try {
        $_.Path -and ([System.IO.Path]::GetFullPath($_.Path) -ieq $resolvedAppPath)
      } catch {
        $false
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
  if (Test-Path -LiteralPath $resolvedNativePath) {
    Start-Process -FilePath $resolvedNativePath `
      -ArgumentList @('--shutdown') `
      -WorkingDirectory (Split-Path -Parent $resolvedNativePath) `
      -WindowStyle Hidden `
      -Wait
  }

  $remaining = @(Wait-NativeProcessState -Running $false -TimeoutMs $StopTimeoutMs)
  if ($remaining.Count -gt 0) {
    $remaining | Stop-Process -Force
  }
}

function Stop-StartedAppProcess {
  param($Process)

  if (-not $Process -or $Process.HasExited) {
    return $true
  }

  try {
    $null = $Process.CloseMainWindow()
  } catch {
  }

  if (-not $Process.WaitForExit($StopTimeoutMs)) {
    Stop-Process -Id $Process.Id -Force
  }

  return $Process.HasExited
}

function ConvertTo-ProcessSummary {
  param($Processes)

  @(@($Processes) | ForEach-Object {
    [pscustomobject]@{
      id = $_.Id
      path = $_.Path
      workingSetMb = [Math]::Round($_.WorkingSet64 / 1MB, 2)
      privateMemoryMb = [Math]::Round($_.PrivateMemorySize64 / 1MB, 2)
      handleCount = $_.HandleCount
      threadCount = $_.Threads.Count
    }
  })
}

$appExists = [bool]($resolvedAppPath -and (Test-Path -LiteralPath $resolvedAppPath))
$nativeExists = Test-Path -LiteralPath $resolvedNativePath
$configDirExists = Test-Path -LiteralPath $configDirPath
$otherNativeProcesses = @(Get-OtherNativeProcesses)
$existingAppProcesses = @(Get-SamePathAppProcesses)
$commandLine = if ($ViaElectronLauncher -and $resolvedAppPath) {
  (@($resolvedAppPath) + $appArguments) -join ' '
} elseif (-not $ViaElectronLauncher) {
  "$resolvedNativePath"
} else {
  "(packaged app exe not found in $packagedDir) $($appArguments -join ' ')"
}

if ($DryRun) {
  $dryRunOk = [bool]($nativeExists -and $configDirExists -and (-not $ViaElectronLauncher -or $appExists))
  [pscustomobject]@{
    ok = $dryRunOk
    dryRun = $true
    launchMode = if ($ViaElectronLauncher) { 'electron-launcher' } else { 'direct-native' }
    appPath = $resolvedAppPath
    appExists = $appExists
    nativePath = $resolvedNativePath
    nativeExists = $nativeExists
    configDirectory = [System.IO.Path]::GetFullPath($configDirPath)
    configDirectoryExists = $configDirExists
    arguments = $appArguments
    commandLine = $commandLine
    showWindow = [bool]$ShowWindow
    keepLauncher = [bool]$KeepLauncher
    viaElectronLauncher = [bool]$ViaElectronLauncher
    exitAfterNativeStart = $exitAfterNativeStart
    stopAfterStart = [bool]$StopAfterStart
    existingAppProcesses = @(ConvertTo-ProcessSummary $existingAppProcesses)
    otherNativeProcesses = @(ConvertTo-ProcessSummary $otherNativeProcesses)
  } | ConvertTo-Json -Depth 5

  if (-not $dryRunOk) {
    exit 1
  }

  exit 0
}

if ($ViaElectronLauncher -and -not $appExists) {
  throw "Packaged app executable was not found in: $packagedDir"
}

if (-not $nativeExists) {
  throw "Packaged native executable was not found: $resolvedNativePath"
}

if (-not $configDirExists) {
  throw "Config directory was not found: $configDirPath"
}

if ($otherNativeProcesses.Count -gt 0) {
  $summary = ($otherNativeProcesses | ForEach-Object { "PID $($_.Id): $($_.Path)" }) -join '; '
  throw "Another RadialNative.exe is already running and may hold the single-instance lock: $summary"
}

if ($existingAppProcesses.Count -gt 0) {
  $summary = ($existingAppProcesses | ForEach-Object { "PID $($_.Id): $($_.Path)" }) -join '; '
  throw "The packaged app is already running from this path: $summary"
}

$nativeAlreadyRunning = @(Get-SamePathNativeProcesses)
$startParams = if ($ViaElectronLauncher) {
  @{
    FilePath = $resolvedAppPath
    ArgumentList = $appArguments
    WorkingDirectory = Split-Path -Parent $resolvedAppPath
    PassThru = $true
  }
} else {
  @{
    FilePath = $resolvedNativePath
    WorkingDirectory = Split-Path -Parent $resolvedNativePath
    WindowStyle = 'Hidden'
    PassThru = $true
  }
}

if ($ViaElectronLauncher -and -not $ShowWindow) {
  $startParams.WindowStyle = 'Hidden'
}

$appProcess = $null
$nativeProcesses = @()
$launcherExited = $false
$stopped = $false
$previousConfigDir = $env:RADIAL_CONFIG_DIR

try {
  if (-not $ViaElectronLauncher) {
    $env:RADIAL_CONFIG_DIR = [System.IO.Path]::GetFullPath($configDirPath)
  }

  $appProcess = Start-Process @startParams
  $nativeProcesses = @(Wait-NativeProcessState -Running $true -TimeoutMs $StartTimeoutMs)

  if ($nativeProcesses.Count -eq 0) {
    if ($appProcess.HasExited) {
      $processKind = if ($ViaElectronLauncher) { 'Packaged app' } else { 'Packaged Native' }
      throw "$processKind exited before Native became visible. Exit code: $($appProcess.ExitCode)."
    }
    throw 'Packaged Native process did not become visible by exact path.'
  }

  if ($SettleMs -gt 0) {
    Start-Sleep -Milliseconds $SettleMs
    $nativeProcesses = @(Get-SamePathNativeProcesses)
  }

  if ($nativeProcesses.Count -eq 0) {
    throw 'Packaged Native process disappeared during settle.'
  }

  $launcherExited = if (-not $ViaElectronLauncher) {
    $true
  } elseif ($exitAfterNativeStart) {
    $appProcess.WaitForExit($LauncherExitTimeoutMs)
  } else {
    $appProcess.HasExited
  }

  if ($StopAfterStart -and $exitAfterNativeStart -and -not $launcherExited) {
    throw 'Packaged Electron launcher did not exit after starting Native.'
  }

  [pscustomobject]@{
    ok = $true
    dryRun = $false
    launchMode = if ($ViaElectronLauncher) { 'electron-launcher' } else { 'direct-native' }
    appPath = $resolvedAppPath
    appProcessId = if ($ViaElectronLauncher) { $appProcess.Id } else { $null }
    launcherExited = $launcherExited
    nativePath = $resolvedNativePath
    nativeAlreadyRunning = $nativeAlreadyRunning.Count -gt 0
    nativeProcesses = @(ConvertTo-ProcessSummary $nativeProcesses)
    arguments = $appArguments
    commandLine = $commandLine
    showWindow = [bool]$ShowWindow
    keepLauncher = [bool]$KeepLauncher
    viaElectronLauncher = [bool]$ViaElectronLauncher
    exitAfterNativeStart = $exitAfterNativeStart
    stopAfterStart = [bool]$StopAfterStart
    stopped = [bool]$StopAfterStart
    startTimeoutMs = $StartTimeoutMs
    settleMs = $SettleMs
    launcherExitTimeoutMs = $LauncherExitTimeoutMs
  } | ConvertTo-Json -Depth 5
} finally {
  if (-not $ViaElectronLauncher) {
    $env:RADIAL_CONFIG_DIR = $previousConfigDir
  }
  if ($StopAfterStart) {
    Stop-SamePathNativeProcesses
    if ($ViaElectronLauncher) {
      $null = Stop-StartedAppProcess $appProcess
    }
    $stopped = $true
  }
}
