param(
  [switch]$Packaged,
  [string]$ExePath,
  [string]$ConfigDir
)

$ErrorActionPreference = 'Stop'

$checkScript = Join-Path $PSScriptRoot 'check-native.ps1'
$lifecycleScript = Join-Path $PSScriptRoot 'check-native-lifecycle.ps1'
$configOverrideScript = Join-Path $PSScriptRoot 'check-native-config-overrides.ps1'
$integrationScript = Join-Path $PSScriptRoot 'check-native-electron-integration.ps1'
$packagedEntryScript = Join-Path $PSScriptRoot 'check-packaged-native-entry.ps1'

$commonArgs = @{}
if ($Packaged) { $commonArgs.Packaged = $true }
if ($ExePath) { $commonArgs.ExePath = $ExePath }
if ($ConfigDir) { $commonArgs.ConfigDir = $ConfigDir }

$statusText = (& $checkScript @commonArgs) -join [Environment]::NewLine
$status = $statusText | ConvertFrom-Json

$lifecycleText = (& $lifecycleScript @commonArgs) -join [Environment]::NewLine
$lifecycle = $lifecycleText | ConvertFrom-Json

$configOverrideArgs = @{}
if ($Packaged) { $configOverrideArgs.Packaged = $true }
if ($ExePath) { $configOverrideArgs.ExePath = $ExePath }
$configOverrideText = (& $configOverrideScript @configOverrideArgs) -join [Environment]::NewLine
$configOverrides = $configOverrideText | ConvertFrom-Json

$integrationText = (& $integrationScript) -join [Environment]::NewLine
$integration = $integrationText | ConvertFrom-Json

$packagedEntry = $null
if ($Packaged) {
  $packagedEntryText = (& $packagedEntryScript) -join [Environment]::NewLine
  $packagedEntry = $packagedEntryText | ConvertFrom-Json
}

$result = [pscustomobject]@{
  ok = [bool]($status.ok -and $lifecycle.ok -and $configOverrides.ok -and $integration.ok -and (-not $Packaged -or $packagedEntry.ok))
  target = if ($Packaged) { 'packaged' } else { 'dev' }
  status = $status
  lifecycle = $lifecycle
  configOverrides = $configOverrides
  integration = $integration
  packagedEntry = $packagedEntry
}

$result | ConvertTo-Json -Depth 8

if (-not $result.ok) {
  exit 1
}
