param(
  [switch]$Packaged,
  [string]$ExePath
)

$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$checkScript = Join-Path $PSScriptRoot 'check-native.ps1'
$tempRoot = [System.IO.Path]::GetTempPath()
$tempDir = Join-Path $tempRoot ("radial-native-config-{0}" -f ([System.Guid]::NewGuid().ToString('N')))
$resolvedTempRoot = [System.IO.Path]::GetFullPath($tempRoot)

function Assert-Near {
  param(
    [string]$Name,
    [double]$Actual,
    [double]$Expected,
    [double]$Tolerance = 0.001
  )

  if ([Math]::Abs($Actual - $Expected) -gt $Tolerance) {
    throw "$Name expected $Expected but got $Actual"
  }
}

try {
  New-Item -ItemType Directory -Path $tempDir | Out-Null
  Copy-Item -LiteralPath (Join-Path $repoRoot 'user-config.json') -Destination (Join-Path $tempDir 'user-config.json')
  Copy-Item -LiteralPath (Join-Path $repoRoot 'theme-config.json') -Destination (Join-Path $tempDir 'theme-config.json')

  $probeBmpBytes = [byte[]]@(
    0x42, 0x4d, 0x3a, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x36, 0x00, 0x00, 0x00, 0x28, 0x00,
    0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00,
    0x00, 0x00, 0x01, 0x00, 0x20, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x13, 0x0b,
    0x00, 0x00, 0x13, 0x0b, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0xff, 0xff
  )
  $userConfigPath = Join-Path $tempDir 'user-config.json'
  $userConfig = Get-Content -LiteralPath $userConfigPath -Raw -Encoding UTF8 | ConvertFrom-Json
  $baseClipboardWheelCount = 0
  $baseClipboardSlotCount = 0
  $baseClipboardSavedSlotCount = 0
  foreach ($wheel in @($userConfig.wheels)) {
    if ($wheel.kind -ne 'clipboard') { continue }
    $baseClipboardWheelCount += 1
    $baseClipboardSlotCount += @($wheel.segments).Count
    foreach ($segment in @($wheel.segments)) {
      if (@($segment.items).Count -gt 0) {
        $baseClipboardSavedSlotCount += 1
      }
    }
  }

  if ($userConfig.wheels.Count -gt 0 -and $userConfig.wheels[0].segments.Count -gt 0) {
    $userConfig.wheels[0] | Add-Member -NotePropertyName skinId -NotePropertyValue 'texture-metal-brushed' -Force
    $imageAction = [pscustomobject][ordered]@{
      name = 'Native image paste probe'
      icon = 'IMG'
      type = 'PASTE_IMAGE'
      imageDataUrl = 'data:image/bmp;base64,' + [Convert]::ToBase64String($probeBmpBytes)
    }
    $items = @($userConfig.wheels[0].segments[0].items)
    $userConfig.wheels[0].segments[0].items = @($items + $imageAction)

    $wheels = @($userConfig.wheels)
    $clipboardWheelIndex = $wheels.Count
    $clipboardWheel = [pscustomobject][ordered]@{
      name = 'Native clipboard probe'
      kind = 'clipboard'
      segments = @(
        [pscustomobject][ordered]@{
          label = 'Empty slot'
          items = @()
        },
        [pscustomobject][ordered]@{
          label = 'Saved text slot'
          items = @(
            [pscustomobject][ordered]@{
              name = 'Native saved clipboard text'
              icon = 'TXT'
              type = 'PASTE_TEXT'
              text = 'native clipboard slot text'
              wheelIndex = $clipboardWheelIndex
              segmentIndex = 1
              clipboardSource = 'clipboard'
            }
          )
        },
        [pscustomobject][ordered]@{
          label = 'Empty selection slot'
          items = @()
        }
      )
    }
    $clipboardActionProbeWheel = [pscustomobject][ordered]@{
      name = 'Native clipboard action probes'
      segments = @(
        [pscustomobject][ordered]@{
          label = 'Save selection'
          items = @(
            [pscustomobject][ordered]@{
              name = 'Save selection probe'
              icon = 'SEL'
              type = 'CLIPBOARD_SAVE_SELECTION'
              wheelIndex = $clipboardWheelIndex
              segmentIndex = 0
              clipboardSource = 'selection'
            }
          )
        },
        [pscustomobject][ordered]@{
          label = 'Save clipboard'
          items = @(
            [pscustomobject][ordered]@{
              name = 'Save clipboard probe'
              icon = 'CLP'
              type = 'CLIPBOARD_SAVE_CLIPBOARD'
              wheelIndex = $clipboardWheelIndex
              segmentIndex = 2
              clipboardSource = 'clipboard'
            }
          )
        },
        [pscustomobject][ordered]@{
          label = 'Clear slot'
          items = @(
            [pscustomobject][ordered]@{
              name = 'Clear clipboard slot probe'
              icon = 'CLR'
              type = 'CLIPBOARD_CLEAR_SLOT'
              wheelIndex = $clipboardWheelIndex
              segmentIndex = 1
            }
          )
        }
      )
    }
    $userConfig.wheels = @($wheels + $clipboardWheel + $clipboardActionProbeWheel)
    $userConfig | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath $userConfigPath -Encoding UTF8
  }

  $settings = [ordered]@{
    launchAtLogin = $false
    startMinimized = $false
    closeToTray = $true
    runAsAdmin = $false
    radialBackend = 'electron'
    performanceMode = 'balanced'
    enableDebugLog = $false
    wheelScale = 1.23
    activeSegmentGrowthScale = 1.37
    native = [ordered]@{
      triggerVk = 191
      performanceMode = 'performance'
      inputSensitivity = 1.77
      deadzone = 33
      settleRadius = 71
      maxRadius = 177
      turnDamping = 0.41
      crossDamping = 0.69
      tickMs = 21
      decayDelayMs = 123
      decayFactor = 0.88
    }
  }
  $settings |
    ConvertTo-Json -Depth 4 |
    Set-Content -LiteralPath (Join-Path $tempDir 'app-settings.json') -Encoding UTF8

  $commonArgs = @{ ConfigDir = $tempDir }
  if ($Packaged) { $commonArgs.Packaged = $true }
  if ($ExePath) { $commonArgs.ExePath = $ExePath }

  $statusText = (& $checkScript @commonArgs) -join [Environment]::NewLine
  $status = $statusText | ConvertFrom-Json

  if (-not $status.ok) {
    throw 'Native status check returned ok=false for config override probe.'
  }
  if (-not $status.pasteImageSupported) {
    throw 'Native pasteImageSupported expected true.'
  }
  if (@($status.actionCompatibility.supportedTypes) -notcontains 'PASTE_IMAGE') {
    throw 'Native action compatibility did not report PASTE_IMAGE support.'
  }
  if (-not $status.clipboardDynamicActionsSupported) {
    throw 'Native clipboardDynamicActionsSupported expected true.'
  }
  $expectedClipboardWheelCount = $baseClipboardWheelCount + 1
  $expectedClipboardSlotCount = $baseClipboardSlotCount + 3
  $expectedClipboardSavedSlotCount = $baseClipboardSavedSlotCount + 1
  if ($status.clipboardWheelCount -ne $expectedClipboardWheelCount) {
    throw "clipboardWheelCount expected $expectedClipboardWheelCount but got $($status.clipboardWheelCount)"
  }
  if ($status.clipboardSlotCount -ne $expectedClipboardSlotCount) {
    throw "clipboardSlotCount expected $expectedClipboardSlotCount but got $($status.clipboardSlotCount)"
  }
  if ($status.clipboardSavedSlotCount -ne $expectedClipboardSavedSlotCount) {
    throw "clipboardSavedSlotCount expected $expectedClipboardSavedSlotCount but got $($status.clipboardSavedSlotCount)"
  }
  foreach ($clipboardType in @('CLIPBOARD_SAVE_SELECTION', 'CLIPBOARD_SAVE_CLIPBOARD', 'CLIPBOARD_CLEAR_SLOT')) {
    if (@($status.actionCompatibility.supportedTypes) -notcontains $clipboardType) {
      throw "Native action compatibility did not report $clipboardType support."
    }
  }
  if ($status.triggerVk -ne 191) {
    throw "triggerVk expected 191 but got $($status.triggerVk)"
  }
  if ($status.performanceMode -ne 'performance') {
    throw "performanceMode expected performance but got $($status.performanceMode)"
  }
  if ($status.skinPresetCount -lt 1) {
    throw "skinPresetCount expected at least 1 but got $($status.skinPresetCount)"
  }
  if ($status.activeSkinId -ne 'texture-metal-brushed') {
    throw "activeSkinId expected texture-metal-brushed but got $($status.activeSkinId)"
  }
  if ($status.activeSkinTextureKind -ne 'brushed-metal') {
    throw "activeSkinTextureKind expected brushed-metal but got $($status.activeSkinTextureKind)"
  }
  if ($status.imageTextureSupported -ne $false) {
    throw "imageTextureSupported expected false but got $($status.imageTextureSupported)"
  }
  if ($status.imageTextureFallback -ne $true) {
    throw "imageTextureFallback expected true for image-backed skin but got $($status.imageTextureFallback)"
  }
  if (-not $status.skinEffects.available) {
    throw 'Native skinEffects.available expected true.'
  }
  if (-not $status.skinEffects.lowCostApproximation) {
    throw 'Native skinEffects.lowCostApproximation expected true.'
  }
  if ($status.skinEffects.imageTextureSupported -ne $false) {
    throw "Native skinEffects.imageTextureSupported expected false but got $($status.skinEffects.imageTextureSupported)"
  }
  if ($status.skinEffects.imageTextureFallback -ne $true) {
    throw "Native skinEffects.imageTextureFallback expected true but got $($status.skinEffects.imageTextureFallback)"
  }
  if ($status.skinEffects.textureKind -ne 'brushed-metal') {
    throw "Native skinEffects.textureKind expected brushed-metal but got $($status.skinEffects.textureKind)"
  }
  if ($status.skinEffects.detailLevel -ne 0) {
    throw "Native skinEffects.detailLevel expected 0 in performance mode but got $($status.skinEffects.detailLevel)"
  }
  if ($status.skinEffects.textureLayerEnabled -ne $false) {
    throw "Native skinEffects.textureLayerEnabled expected false in performance mode but got $($status.skinEffects.textureLayerEnabled)"
  }
  Assert-Near -Name 'skinEffects.rimOpacity' -Actual ([double]$status.skinEffects.rimOpacity) -Expected 0.34
  Assert-Near -Name 'skinEffects.highlightOpacity' -Actual ([double]$status.skinEffects.highlightOpacity) -Expected 0.3
  if (-not $status.inputSimulation.ok) {
    throw 'Native input simulation expected ok=true.'
  }
  if ($status.inputSimulation.visitedSegments -ne $status.inputSimulation.expectedSegments) {
    throw "Native input simulation expected to visit $($status.inputSimulation.expectedSegments) segments but visited $($status.inputSimulation.visitedSegments)."
  }
  if (-not $status.inputSimulation.deadzoneKeepsCenter) {
    throw 'Native input simulation expected deadzoneKeepsCenter=true.'
  }
  Assert-Near -Name 'wheelScale' -Actual ([double]$status.wheelScale) -Expected 1.23
  Assert-Near -Name 'activeSegmentGrowthScale' -Actual ([double]$status.activeSegmentGrowthScale) -Expected 1.37
  Assert-Near -Name 'inputProfile.sensitivity' -Actual ([double]$status.inputProfile.sensitivity) -Expected 1.77
  Assert-Near -Name 'inputProfile.deadzone' -Actual ([double]$status.inputProfile.deadzone) -Expected 33
  Assert-Near -Name 'inputProfile.settleRadius' -Actual ([double]$status.inputProfile.settleRadius) -Expected 71
  Assert-Near -Name 'inputProfile.maxRadius' -Actual ([double]$status.inputProfile.maxRadius) -Expected 177
  Assert-Near -Name 'inputProfile.turnDamping' -Actual ([double]$status.inputProfile.turnDamping) -Expected 0.41
  Assert-Near -Name 'inputProfile.crossDamping' -Actual ([double]$status.inputProfile.crossDamping) -Expected 0.69
  if ($status.inputProfile.tickMs -ne 21) {
    throw "inputProfile.tickMs expected 21 but got $($status.inputProfile.tickMs)"
  }
  if ($status.inputProfile.decayDelayMs -ne 123) {
    throw "inputProfile.decayDelayMs expected 123 but got $($status.inputProfile.decayDelayMs)"
  }
  Assert-Near -Name 'inputProfile.decayFactor' -Actual ([double]$status.inputProfile.decayFactor) -Expected 0.88

  [pscustomobject]@{
    ok = $true
    target = if ($Packaged) { 'packaged' } else { 'dev' }
    configDirectory = [System.IO.Path]::GetFullPath($tempDir)
    triggerVk = $status.triggerVk
    wheelScale = $status.wheelScale
    activeSegmentGrowthScale = $status.activeSegmentGrowthScale
    performanceMode = $status.performanceMode
    activeSkinId = $status.activeSkinId
    skinEffects = $status.skinEffects
    pasteImageSupported = $status.pasteImageSupported
    clipboardWheelCount = $status.clipboardWheelCount
    clipboardSlotCount = $status.clipboardSlotCount
    clipboardSavedSlotCount = $status.clipboardSavedSlotCount
    clipboardDynamicActionsSupported = $status.clipboardDynamicActionsSupported
    supportedActionTypes = @($status.actionCompatibility.supportedTypes)
    inputProfile = $status.inputProfile
    inputSimulation = $status.inputSimulation
  } | ConvertTo-Json -Depth 5
} finally {
  $resolvedTempDir = [System.IO.Path]::GetFullPath($tempDir)
  if ($resolvedTempDir.StartsWith($resolvedTempRoot, [System.StringComparison]::OrdinalIgnoreCase) -and
      (Test-Path -LiteralPath $resolvedTempDir)) {
    Remove-Item -LiteralPath $resolvedTempDir -Recurse -Force
  }
}
