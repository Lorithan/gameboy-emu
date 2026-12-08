param([string]$RomRoot)

# #104 A2, #117 A2b, #118 A3b, #119 A3c and #106 A4: verify the pinned Gambatte ROMs and their licence file, then run them
# headless. See tests/fixtures/gambatte-sound.json for sources.

$ErrorActionPreference = 'Stop'
$apuRepoRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$apuManifest = Get-Content -LiteralPath (Join-Path $apuRepoRoot 'tests/fixtures/gambatte-sound.json') -Raw | ConvertFrom-Json
if (-not $RomRoot) { $RomRoot = Join-Path $apuRepoRoot 'target/test-roms' }
$apuRoot = (Resolve-Path -LiteralPath $RomRoot).Path

$apuParts = @(, @($apuManifest.license_file, $apuManifest.license_sha256))
foreach ($apuFixture in $apuManifest.fixtures) { $apuParts += , @($apuFixture.file, $apuFixture.sha256) }
foreach ($apuPart in $apuParts) {
    $apuPath = Join-Path $apuRoot $apuPart[0]
    $apuActual = (Get-FileHash -LiteralPath $apuPath -Algorithm SHA256).Hash
    if ($apuActual -ne $apuPart[1]) {
        throw "Gambatte file $($apuPart[0]) SHA-256 mismatch: expected $($apuPart[1]), got $apuActual ($apuPath)"
    }
}
Write-Output "Verified $($apuManifest.fixtures.Count) pinned Gambatte ROMs and $($apuManifest.license_file)"

$previousApuRoot = $env:GAMBATTE_SOUND_ROOT
Push-Location $apuRepoRoot
try {
    $env:GAMBATTE_SOUND_ROOT = Join-Path $apuRoot 'gambatte/sound'
    & cargo test --release --test apu_roms -- gambatte_sound_ gambatte_audio_a3b gambatte_audio_a3c --ignored --nocapture --test-threads=1
    $apuTestExit = $LASTEXITCODE
} finally {
    $env:GAMBATTE_SOUND_ROOT = $previousApuRoot
    Pop-Location
}
exit $apuTestExit
