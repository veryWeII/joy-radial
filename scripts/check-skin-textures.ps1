$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$themeConfigPath = Join-Path $repoRoot 'theme-config.json'
$publicDir = Join-Path $repoRoot 'public'
$allowedBlendModes = @(
  'normal',
  'multiply',
  'screen',
  'overlay',
  'soft-light'
)

if (-not (Test-Path -LiteralPath $themeConfigPath)) {
  throw "theme-config.json not found: $themeConfigPath"
}

$themeConfig = Get-Content -LiteralPath $themeConfigPath -Raw -Encoding UTF8 | ConvertFrom-Json
$skinPresets = @($themeConfig.skinPresets)
$imageSkins = @($skinPresets | Where-Object { $_.imageTexture -and $_.imageTexture.url })
$problems = New-Object System.Collections.Generic.List[string]
$warnings = New-Object System.Collections.Generic.List[string]
$rows = New-Object System.Collections.Generic.List[object]

foreach ($skin in $imageSkins) {
  $texture = $skin.imageTexture
  $relativePath = [string]$texture.url

  if (-not $relativePath.StartsWith('/')) {
    $problems.Add("Skin '$($skin.id)' imageTexture.url should start with '/': $relativePath")
    continue
  }

  $assetPath = Join-Path $publicDir ($relativePath.TrimStart('/') -replace '/', [System.IO.Path]::DirectorySeparatorChar)
  $file = Get-Item -LiteralPath $assetPath -ErrorAction SilentlyContinue
  if (-not $file) {
    $problems.Add("Skin '$($skin.id)' texture file missing: $relativePath")
    continue
  }

  $opacity = [double]$texture.opacity
  if ($opacity -lt 0 -or $opacity -gt 0.7) {
    $problems.Add("Skin '$($skin.id)' texture opacity should be 0..0.7: $opacity")
  }

  $tileSize = if ($texture.tileSize) { [double]$texture.tileSize } else { 0 }
  if ($tileSize -lt 72 -or $tileSize -gt 260) {
    $warnings.Add("Skin '$($skin.id)' texture tileSize is outside editor range 72..260: $tileSize")
  }

  $blendMode = if ($texture.blendMode) { [string]$texture.blendMode } else { 'overlay' }
  if ($allowedBlendModes -notcontains $blendMode) {
    $problems.Add("Skin '$($skin.id)' texture blendMode is not supported by editor: $blendMode")
  }

  $sizeMb = [math]::Round($file.Length / 1MB, 2)
  if ($file.Length -gt 1MB) {
    $warnings.Add("Skin '$($skin.id)' texture is larger than 1 MB ($sizeMb MB): $relativePath")
  }

  $rows.Add([pscustomobject]@{
    skinId = $skin.id
    name = $skin.name
    file = $relativePath
    sizeMb = $sizeMb
    opacity = $opacity
    blendMode = $blendMode
    tileSize = $tileSize
    license = $texture.license
  })
}

$summary = [pscustomobject]@{
  totalSkins = $skinPresets.Count
  imageTextureSkins = $imageSkins.Count
  problems = $problems.Count
  warnings = $warnings.Count
  textures = $rows
}

$summary | ConvertTo-Json -Depth 6

if ($warnings.Count -gt 0) {
  Write-Warning ($warnings -join [Environment]::NewLine)
}

if ($problems.Count -gt 0) {
  throw ($problems -join [Environment]::NewLine)
}
