param(
  [switch]$Packaged,
  [string]$ExePath,
  [string]$ConfigDir,
  [int]$StartTimeoutMs = 3000,
  [int]$StopTimeoutMs = 3000,
  [int]$SettleMs = 750,
  [double]$MaxWorkingSetMb = 64,
  [double]$MaxPrivateMemoryMb = 64,
  [int]$MaxHandleCount = 512,
  [int]$MaxThreadCount = 16,
  [double]$MaxExecutableSizeKb = 1024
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

if (-not (Test-Path -LiteralPath $exePath) -and -not $Packaged -and -not $ExePath) {
  & $buildScript
}

if (-not (Test-Path -LiteralPath $exePath)) {
  throw "Native executable was not found: $exePath"
}

if (-not (Test-Path -LiteralPath $configDirPath)) {
  throw "Config directory was not found: $configDirPath"
}

$resolvedExePath = [System.IO.Path]::GetFullPath($exePath)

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

  $remaining = @(Wait-NativeProcessState -Running $false -TimeoutMs $StopTimeoutMs)
  if ($remaining.Count -gt 0) {
    $remaining | Stop-Process -Force
  }
}

$otherProcesses = @(Get-OtherNativeProcesses)
if ($otherProcesses.Count -gt 0) {
  $summary = ($otherProcesses | ForEach-Object { "PID $($_.Id): $($_.Path)" }) -join '; '
  throw "Another RadialNative.exe is already running and may hold the single-instance lock: $summary"
}

Stop-SamePathNativeProcesses
$remainingBeforeStart = @(Wait-NativeProcessState -Running $false -TimeoutMs $StopTimeoutMs)
if ($remainingBeforeStart.Count -gt 0) {
  throw "Existing native process did not stop before lifecycle check: $($remainingBeforeStart.Id -join ', ')"
}

$env:RADIAL_CONFIG_DIR = [System.IO.Path]::GetFullPath($configDirPath)
$startedProcess = Start-Process -FilePath $resolvedExePath `
  -WorkingDirectory (Split-Path -Parent $resolvedExePath) `
  -WindowStyle Hidden `
  -PassThru

$startedProcesses = @(Wait-NativeProcessState -Running $true -TimeoutMs $StartTimeoutMs)
if ($startedProcesses.Count -eq 0) {
  if ($startedProcess.HasExited) {
    throw "Native lifecycle check failed: process exited with code $($startedProcess.ExitCode)."
  }
  throw 'Native lifecycle check failed: process did not become visible by exact path.'
}

if ($SettleMs -gt 0) {
  Start-Sleep -Milliseconds $SettleMs
}

$measuredProcesses = @(Get-SamePathNativeProcesses)
if ($measuredProcesses.Count -eq 0) {
  if ($startedProcess.HasExited) {
    throw "Native lifecycle check failed: process exited during settle with code $($startedProcess.ExitCode)."
  }
  throw 'Native lifecycle check failed: process disappeared during settle.'
}

$workingSetMb = [Math]::Round(($measuredProcesses | Measure-Object -Property WorkingSet64 -Average).Average / 1MB, 2)
$privateMemoryMb = [Math]::Round(($measuredProcesses | Measure-Object -Property PrivateMemorySize64 -Sum).Sum / 1MB, 2)
$handleCount = [int](($measuredProcesses | Measure-Object -Property HandleCount -Sum).Sum)
$threadCount = [int](($measuredProcesses | ForEach-Object { $_.Threads.Count } | Measure-Object -Sum).Sum)
$executableSizeKb = [Math]::Round((Get-Item -LiteralPath $resolvedExePath).Length / 1KB, 2)
$startedIds = @($measuredProcesses | ForEach-Object { $_.Id })
$resourceBudget = [pscustomobject]@{
  ok = [bool](
    $workingSetMb -le $MaxWorkingSetMb -and
    $privateMemoryMb -le $MaxPrivateMemoryMb -and
    $handleCount -le $MaxHandleCount -and
    $threadCount -le $MaxThreadCount -and
    $executableSizeKb -le $MaxExecutableSizeKb
  )
  maxWorkingSetMb = $MaxWorkingSetMb
  maxPrivateMemoryMb = $MaxPrivateMemoryMb
  maxHandleCount = $MaxHandleCount
  maxThreadCount = $MaxThreadCount
  maxExecutableSizeKb = $MaxExecutableSizeKb
}

Stop-SamePathNativeProcesses
$remainingAfterStop = @(Wait-NativeProcessState -Running $false -TimeoutMs $StopTimeoutMs)
if ($remainingAfterStop.Count -gt 0) {
  throw "Native lifecycle check failed: process did not stop: $($remainingAfterStop.Id -join ', ')"
}

if (-not $resourceBudget.ok) {
  throw "Native lifecycle resource budget failed: workingSet=$workingSetMb MB, privateMemory=$privateMemoryMb MB, handles=$handleCount, threads=$threadCount, exe=$executableSizeKb KB"
}

[pscustomobject]@{
  ok = $true
  executablePath = $resolvedExePath
  configDirectory = [System.IO.Path]::GetFullPath($configDirPath)
  processIds = $startedIds
  workingSetMb = $workingSetMb
  privateMemoryMb = $privateMemoryMb
  handleCount = $handleCount
  threadCount = $threadCount
  executableSizeKb = $executableSizeKb
  resourceBudget = $resourceBudget
  startTimeoutMs = $StartTimeoutMs
  stopTimeoutMs = $StopTimeoutMs
  settleMs = $SettleMs
} | ConvertTo-Json -Depth 4
