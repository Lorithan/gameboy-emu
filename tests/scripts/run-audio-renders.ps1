param([string]$RomRoot)

# #109 A7: verify the three pinned games and their licence files against
# their existing manifests, then run the headless audio renders through the
# frontend's pipeline. Set AUDIO_RENDER_WAV=1 to also write WAVs under
# target/audio-renders/.

$ErrorActionPreference = 'Stop'
$renderRepoRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
if (-not $RomRoot) { $RomRoot = Join-Path $renderRepoRoot 'target/test-roms' }
$renderRoot = (Resolve-Path -LiteralPath $RomRoot).Path

$renderPins = @(
    @('demo-roms.json', 'maxpirate'),
    @('mbc1-software.json', 'tobutobugirl'),
    @('mbc5-software.json', 'renegade-rush'))

foreach ($renderPin in $renderPins) {
    $renderManifest = Get-Content -LiteralPath (Join-Path $renderRepoRoot "tests/fixtures/$($renderPin[0])") -Raw | ConvertFrom-Json
    $renderRom = $renderManifest.roms | Where-Object { $_.id -eq $renderPin[1] }
    if (-not $renderRom) { throw "No $($renderPin[1]) in $($renderPin[0])" }
    foreach ($renderPart in @(@($renderRom.file, $renderRom.sha256), @($renderRom.license_file, $renderRom.license_sha256))) {
        $renderPath = Join-Path $renderRoot $renderPart[0]
        $renderActual = (Get-FileHash -LiteralPath $renderPath -Algorithm SHA256).Hash
        if ($renderActual -ne $renderPart[1]) {
            throw "Render $($renderPart[0]) SHA-256 mismatch: expected $($renderPart[1]), got $renderActual ($renderPath)"
        }
    }
    Write-Output "Verified pinned game $($renderRom.id)"
}

$previousRenderRoot = $env:AUDIO_RENDER_ROOT
Push-Location $renderRepoRoot
try {
    $env:AUDIO_RENDER_ROOT = $renderRoot
    & cargo test -p gameboy-sdl --release --lib audio::tests::renders -- --ignored --nocapture --test-threads=1
    $renderTestExit = $LASTEXITCODE
} finally {
    $env:AUDIO_RENDER_ROOT = $previousRenderRoot
    Pop-Location
}
exit $renderTestExit
