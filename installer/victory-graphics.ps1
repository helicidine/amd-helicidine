# Sets the title's own graphics quality (its settings.xml) before a launch.
#   victory-graphics.ps1 -Preset low|medium|console|high
# The first run keeps a copy of the original file next to it (settings.xml.orig);
# "console" puts the console's own values back.
param([ValidateSet('low', 'medium', 'console', 'high')][string]$Preset = 'console')
$ErrorActionPreference = 'Stop'
$file = Get-ChildItem -Path (Join-Path $env:LOCALAPPDATA 'victory\data') -Filter settings.xml -Recurse -ErrorAction SilentlyContinue |
    Where-Object { $_.Directory.Name -eq 'settings' } | Select-Object -First 1
if (-not $file) { Write-Host "  [graphics] no settings file yet (first start): console quality"; exit 0 }
$orig = "$($file.FullName).orig"
if (-not (Test-Path $orig)) { Copy-Item $file.FullName $orig }

# Values per preset; anything not listed keeps the console's value (from the .orig copy).
$presets = @{
    low     = @{ lodScale = '0.700000'; grassLod = '0.500000'; motionBlur = 'false'; ssroSampleCount = '1'
                 waterReflectionResX = '256'; waterReflectionResY = '128'; waterReflectionSSR = 'false'
                 shadowParticleShadows = 'false'; shadowAlphaTintedShadows = 'false'; vehicleHDCount = '1'
                 decorationResolutionShift = '1'; maxTexUpgradesPerFrame = '8' }
    medium  = @{ lodScale = '0.850000'; grassLod = '0.750000'; ssroSampleCount = '1'
                 waterReflectionResX = '384'; waterReflectionResY = '192'; maxTexUpgradesPerFrame = '8' }
    console = @{}
    high    = @{ lodScale = '1.250000'; grassLod = '1.250000'; anisotropicFiltering = '16'
                 waterReflectionResX = '1024'; waterReflectionResY = '512'; vehicleHDCount = '4'
                 shadowLongShadows = 'true'; maxTexUpgradesPerFrame = '10' }
}
# Plain text replacement: everything else stays byte for byte as the title wrote it.
$text = [IO.File]::ReadAllText($orig)
foreach ($k in $presets[$Preset].Keys) {
    $text = [regex]::Replace($text, "(<$k value="")[^""]*("" />)", "`${1}$($presets[$Preset][$k])`${2}")
}
[IO.File]::WriteAllText($file.FullName, $text, (New-Object System.Text.UTF8Encoding($false)))
Write-Host "  [graphics] $Preset quality"
