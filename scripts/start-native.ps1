param(
  [switch]$Restart
)

$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$exePath = Join-Path $repoRoot 'native-win32\build\Release\RadialNative.exe'
$buildScript = Join-Path $PSScriptRoot 'build-native.ps1'
$startTimeoutMs = 3000
$stopTimeoutMs = 1500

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
  if (Test-Path -LiteralPath $exePath) {
    Start-Process -FilePath $exePath `
      -ArgumentList @('--shutdown') `
      -WorkingDirectory (Split-Path -Parent $exePath) `
      -WindowStyle Hidden `
      -Wait
  }

  $remaining = @(Wait-NativeProcessState -Running $false -TimeoutMs $stopTimeoutMs)
  if ($remaining.Count -gt 0) {
    $remaining | Stop-Process -Force
  }
}

if ($Restart) {
  Stop-SamePathNativeProcesses
}

if (-not (Test-Path -LiteralPath $exePath)) {
  & $buildScript
}

$existingProcesses = @(Get-SamePathNativeProcesses)
if ($existingProcesses.Count -gt 0 -and -not $Restart) {
  [pscustomobject]@{
    ok = $true
    alreadyRunning = $true
    executablePath = $resolvedExePath
    processIds = @($existingProcesses | ForEach-Object { $_.Id })
    workingSetMb = [Math]::Round(($existingProcesses | Measure-Object -Property WorkingSet64 -Average).Average / 1MB, 2)
  } | ConvertTo-Json -Depth 3
  exit 0
}

$env:RADIAL_CONFIG_DIR = $repoRoot
$startedProcess = Start-Process -FilePath $exePath `
  -WorkingDirectory (Split-Path -Parent $exePath) `
  -WindowStyle Hidden `
  -PassThru

$startedProcesses = @(Wait-NativeProcessState -Running $true -TimeoutMs $startTimeoutMs)
if ($startedProcesses.Count -eq 0) {
  if ($startedProcess.HasExited) {
    throw "Native process exited with code $($startedProcess.ExitCode)."
  }
  throw 'Native process did not become visible by exact path.'
}

[pscustomobject]@{
  ok = $true
  alreadyRunning = $false
  executablePath = $resolvedExePath
  processIds = @($startedProcesses | ForEach-Object { $_.Id })
  workingSetMb = [Math]::Round(($startedProcesses | Measure-Object -Property WorkingSet64 -Average).Average / 1MB, 2)
} | ConvertTo-Json -Depth 3
