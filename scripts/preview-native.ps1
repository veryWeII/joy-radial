param(
  [int]$DurationMs = 2500,
  [switch]$LockCursor,
  [string]$ConfigDir
)

$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$exePath = Join-Path $repoRoot 'native-win32\build\Release\RadialNative.exe'
$buildScript = Join-Path $PSScriptRoot 'build-native.ps1'
$configDirPath = if ($ConfigDir) { $ConfigDir } else { $repoRoot }
$boundedDurationMs = [Math]::Min([Math]::Max($DurationMs, 250), 10000)

if (-not (Test-Path -LiteralPath $exePath)) {
  & $buildScript
}

if (-not (Test-Path -LiteralPath $configDirPath)) {
  throw "Config directory was not found: $configDirPath"
}

$env:RADIAL_CONFIG_DIR = [System.IO.Path]::GetFullPath($configDirPath)
$arguments = @('--preview-ms', [string]$boundedDurationMs)
if ($LockCursor) {
  $arguments += '--preview-lock-cursor'
}

$process = Start-Process -FilePath $exePath `
  -ArgumentList $arguments `
  -WorkingDirectory (Split-Path -Parent $exePath) `
  -PassThru

if (-not $process.WaitForExit($boundedDurationMs + 5000)) {
  $process.Kill()
  throw 'Native preview timed out.'
}

if ($process.ExitCode -ne 0) {
  throw "Native preview failed with exit code $($process.ExitCode)."
}
