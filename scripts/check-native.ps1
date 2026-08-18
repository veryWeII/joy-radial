param(
  [switch]$Packaged,
  [string]$ExePath,
  [string]$ConfigDir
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

$statusFile = Join-Path ([System.IO.Path]::GetTempPath()) ("radial-native-status-{0}.json" -f ([System.Guid]::NewGuid().ToString('N')))

try {
  $env:RADIAL_CONFIG_DIR = [System.IO.Path]::GetFullPath($configDirPath)
  $process = Start-Process -FilePath $exePath `
    -ArgumentList @('--status-file', $statusFile) `
    -WorkingDirectory (Split-Path -Parent $exePath) `
    -WindowStyle Hidden `
    -PassThru

  if (-not $process.WaitForExit(10000)) {
    $process.Kill()
    throw 'Native status check timed out.'
  }

  if ($process.ExitCode -ne 0) {
    throw "Native status check failed with exit code $($process.ExitCode)."
  }

  if (-not (Test-Path -LiteralPath $statusFile)) {
    throw 'Native status check did not write a status file.'
  }

  Get-Content -LiteralPath $statusFile -Raw -Encoding UTF8
} finally {
  Remove-Item -LiteralPath $statusFile -Force -ErrorAction SilentlyContinue
}
