param(
  [switch]$StartAndStop,
  [int]$StartTimeoutMs = 5000,
  [int]$SettleMs = 750,
  [int]$StopTimeoutMs = 3000
)

$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$packagedDir = Join-Path $repoRoot 'release\0.0.0\win-unpacked'
$launcherPath = Join-Path $packagedDir 'Start Native Low Resource.cmd'
$nativePath = Join-Path $packagedDir 'resources\native-win32\RadialNative.exe'
$defaultConfigDir = Join-Path $packagedDir 'resources\native-win32\config'
$configFiles = @('user-config.json', 'theme-config.json', 'app-settings.json')

function ConvertTo-ProcessSummary {
  param(
    $Processes,
    [string]$FallbackPath
  )

  @(@($Processes) | ForEach-Object {
    $processPath = $null
    try {
      $processPath = $_.Path
    } catch {
      $processPath = $null
    }
    if (-not $processPath -and $FallbackPath) {
      $processPath = [System.IO.Path]::GetFullPath($FallbackPath)
    }

    [pscustomobject]@{
      id = $_.Id
      path = $processPath
      workingSetMb = [Math]::Round($_.WorkingSet64 / 1MB, 2)
      privateMemoryMb = [Math]::Round($_.PrivateMemorySize64 / 1MB, 2)
      handleCount = $_.HandleCount
      threadCount = $_.Threads.Count
    }
  })
}

function Get-SamePathNativeProcesses {
  if (-not (Test-Path -LiteralPath $nativePath)) {
    return @()
  }

  $resolvedNativePath = [System.IO.Path]::GetFullPath($nativePath)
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
  if (-not (Test-Path -LiteralPath $nativePath)) {
    return @(Get-Process -Name RadialNative -ErrorAction SilentlyContinue)
  }

  $resolvedNativePath = [System.IO.Path]::GetFullPath($nativePath)
  Get-Process -Name RadialNative -ErrorAction SilentlyContinue |
    Where-Object {
      try {
        -not ($_.Path -and ([System.IO.Path]::GetFullPath($_.Path) -ieq $resolvedNativePath))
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
  if (Test-Path -LiteralPath $nativePath) {
    $shutdownProcess = Start-Process -FilePath $nativePath `
      -ArgumentList @('--shutdown') `
      -WorkingDirectory (Split-Path -Parent $nativePath) `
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

$launcherExists = Test-Path -LiteralPath $launcherPath
$nativeExists = Test-Path -LiteralPath $nativePath
$launcherDryRunExitCode = $null
$launcherDryRunNativeExe = $null
$launcherDryRunConfigDir = $null
$launcherDryRunConfigFilesMissing = @()
$launcherDryRunError = $null
$runtimeCheck = $null
$missingConfigFiles = @()
foreach ($file in $configFiles) {
  if (-not (Test-Path -LiteralPath (Join-Path $defaultConfigDir $file))) {
    $missingConfigFiles += $file
  }
}

$launcherMissingTokens = @()
if ($launcherExists) {
  $launcherText = Get-Content -LiteralPath $launcherPath -Raw -Encoding UTF8
  $launcherMissingTokens = @(Test-ContainsAll $launcherText @(
    'RADIAL_CONFIG_DIR',
    '%APPDATA%\radial-joystick-helper',
    'NATIVE_DIR=%BASE_DIR%resources\native-win32',
    'NATIVE_EXE=%NATIVE_DIR%\RadialNative.exe',
    'resources\native-win32\config',
    'theme-config.json',
    'app-settings.json',
    '--dry-run',
    'start "" /D "%NATIVE_DIR%" "%NATIVE_EXE%"'
  ))

  try {
    $cmdLine = 'call "' + $launcherPath + '" --dry-run'
    $dryRunText = @(& $env:ComSpec /d /c $cmdLine)
    $launcherDryRunExitCode = $LASTEXITCODE

    foreach ($line in $dryRunText) {
      if ($line -match '^NATIVE_EXE=(.*)$') {
        $launcherDryRunNativeExe = $Matches[1]
      } elseif ($line -match '^RADIAL_CONFIG_DIR=(.*)$') {
        $launcherDryRunConfigDir = $Matches[1]
      }
    }

    if ($launcherDryRunConfigDir) {
      foreach ($file in $configFiles) {
        if (-not (Test-Path -LiteralPath (Join-Path $launcherDryRunConfigDir $file))) {
          $launcherDryRunConfigFilesMissing += $file
        }
      }
    }
  } catch {
    $launcherDryRunError = $_.Exception.Message
  }
}

$ok = $launcherExists -and
  $nativeExists -and
  $missingConfigFiles.Count -eq 0 -and
  $launcherMissingTokens.Count -eq 0 -and
  $launcherDryRunExitCode -eq 0 -and
  $launcherDryRunNativeExe -and
  ([System.IO.Path]::GetFullPath($launcherDryRunNativeExe) -ieq [System.IO.Path]::GetFullPath($nativePath)) -and
  $launcherDryRunConfigDir -and
  $launcherDryRunConfigFilesMissing.Count -eq 0

if ($ok -and $StartAndStop) {
  $otherNativeProcesses = @(Get-OtherNativeProcesses)
  $samePathBefore = @(Get-SamePathNativeProcesses)
  $runtimeOk = $false
  $runtimeError = $null
  $launcherExited = $false
  $launcherExitCode = $null
  $nativeProcesses = @()
  $stopped = $false

  try {
    if ($otherNativeProcesses.Count -gt 0) {
      $summary = ($otherNativeProcesses | ForEach-Object { "PID $($_.Id): $($_.Path)" }) -join '; '
      throw "Another RadialNative.exe is already running and may hold the single-instance lock: $summary"
    }
    if ($samePathBefore.Count -gt 0) {
      $summary = ($samePathBefore | ForEach-Object { "PID $($_.Id): $($_.Path)" }) -join '; '
      throw "The packaged Native process is already running before the CMD launcher test: $summary"
    }

    $cmdLine = 'call "' + $launcherPath + '"'
    $launcherProcess = Start-Process -FilePath $env:ComSpec `
      -ArgumentList @('/d', '/c', $cmdLine) `
      -WorkingDirectory $packagedDir `
      -WindowStyle Hidden `
      -PassThru
    $launcherExited = $launcherProcess.WaitForExit($StartTimeoutMs)
    if (-not $launcherExited) {
      Stop-Process -Id $launcherProcess.Id -Force
      throw "CMD launcher process did not exit within $StartTimeoutMs ms."
    }

    $launcherExitCode = $launcherProcess.ExitCode
    if ($launcherExitCode -ne 0) {
      throw "CMD launcher exited with code $launcherExitCode."
    }

    $nativeProcesses = @(Wait-NativeProcessState -Running $true -TimeoutMs $StartTimeoutMs)
    if ($nativeProcesses.Count -eq 0) {
      throw 'CMD launcher did not start packaged Native by exact path.'
    }

    if ($SettleMs -gt 0) {
      Start-Sleep -Milliseconds $SettleMs
      $nativeProcesses = @(Get-SamePathNativeProcesses)
    }

    if ($nativeProcesses.Count -eq 0) {
      throw 'Packaged Native process disappeared during CMD launcher settle.'
    }

    $runtimeOk = $true
  } catch {
    $runtimeError = $_.Exception.Message
  } finally {
    Stop-SamePathNativeProcesses
    $stopped = @(Get-SamePathNativeProcesses).Count -eq 0
  }

  $runtimeCheck = [pscustomobject]@{
    ok = [bool]($runtimeOk -and $stopped)
    error = $runtimeError
    launcherCommand = $launcherPath
    expectedNativePath = [System.IO.Path]::GetFullPath($nativePath)
    samePathBefore = @(ConvertTo-ProcessSummary -Processes $samePathBefore -FallbackPath $nativePath)
    otherNativeProcesses = @(ConvertTo-ProcessSummary $otherNativeProcesses)
    nativeProcesses = @(ConvertTo-ProcessSummary -Processes $nativeProcesses -FallbackPath $nativePath)
    launcherExited = [bool]$launcherExited
    launcherExitCode = $launcherExitCode
    stopped = [bool]$stopped
    startTimeoutMs = $StartTimeoutMs
    settleMs = $SettleMs
    stopTimeoutMs = $StopTimeoutMs
  }

  $ok = $ok -and $runtimeCheck.ok
}

[pscustomobject]@{
  ok = [bool]$ok
  launcherPath = [System.IO.Path]::GetFullPath($launcherPath)
  launcherExists = $launcherExists
  nativePath = [System.IO.Path]::GetFullPath($nativePath)
  nativeExists = $nativeExists
  defaultConfigDir = [System.IO.Path]::GetFullPath($defaultConfigDir)
  missingConfigFiles = @($missingConfigFiles)
  launcherMissingTokens = @($launcherMissingTokens)
  launcherDryRunExitCode = $launcherDryRunExitCode
  launcherDryRunNativeExe = $launcherDryRunNativeExe
  launcherDryRunConfigDir = $launcherDryRunConfigDir
  launcherDryRunConfigFilesMissing = @($launcherDryRunConfigFilesMissing)
  launcherDryRunError = $launcherDryRunError
  runtimeCheck = $runtimeCheck
} | ConvertTo-Json -Depth 4

if (-not $ok) {
  exit 1
}
