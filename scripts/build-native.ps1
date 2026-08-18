$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$projectPath = Join-Path $repoRoot 'native-win32\RadialNative.vcxproj'
$exePath = Join-Path $repoRoot 'native-win32\build\Release\RadialNative.exe'

function Find-MSBuild {
  $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
  if (Test-Path -LiteralPath $vswhere) {
    $candidate = & $vswhere -latest -products * -requires Microsoft.Component.MSBuild -find 'MSBuild\Current\Bin\MSBuild.exe' | Select-Object -First 1
    if ($candidate -and (Test-Path -LiteralPath $candidate)) {
      return $candidate
    }
  }

  $command = Get-Command msbuild.exe -ErrorAction SilentlyContinue
  if ($command) {
    return $command.Source
  }

  throw 'MSBuild.exe was not found. Install Visual Studio with the Desktop development with C++ workload.'
}

$msbuild = Find-MSBuild
$resolvedExePath = [System.IO.Path]::GetFullPath($exePath)
if (Test-Path -LiteralPath $exePath) {
  Start-Process -FilePath $exePath `
    -ArgumentList @('--shutdown') `
    -WorkingDirectory (Split-Path -Parent $exePath) `
    -WindowStyle Hidden `
    -Wait
}

$deadline = [DateTimeOffset]::UtcNow.AddMilliseconds(1500)
do {
  $samePathProcesses = @(
    Get-Process -Name RadialNative -ErrorAction SilentlyContinue |
      Where-Object {
        try {
          $_.Path -and ([System.IO.Path]::GetFullPath($_.Path) -ieq $resolvedExePath)
        } catch {
          $false
        }
      }
  )
  if ($samePathProcesses.Count -eq 0) { break }
  Start-Sleep -Milliseconds 100
} while ([DateTimeOffset]::UtcNow -lt $deadline)

$samePathProcesses |
  Where-Object {
    try {
      $_.Path -and ([System.IO.Path]::GetFullPath($_.Path) -ieq $resolvedExePath)
    } catch {
      $false
    }
  } |
  Stop-Process -Force

& $msbuild $projectPath /p:Configuration=Release /p:Platform=x64 /m
exit $LASTEXITCODE
