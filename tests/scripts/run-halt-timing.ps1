param([string]$RomRoot)

# #129: verify the pinned HALT timing ROMs and Gambatte's licence file, then run them headless.
# See tests/fixtures/halt-timing.json for sources.

$ErrorActionPreference = 'Stop'
$haltRepoRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$haltManifest = Get-Content -LiteralPath (Join-Path $haltRepoRoot 'tests/fixtures/halt-timing.json') -Raw | ConvertFrom-Json
if (-not $RomRoot) { $RomRoot = Join-Path $haltRepoRoot 'target/test-roms' }
$haltRoot = (Resolve-Path -LiteralPath $RomRoot).Path

$haltRoms = @($haltManifest.fixtures)
$haltParts = @(, @($haltManifest.license_file, $haltManifest.license_sha256))
foreach ($haltFixture in $haltRoms) { $haltParts += , @($haltFixture.file, $haltFixture.sha256) }
foreach ($haltPart in $haltParts) {
    $haltPath = Join-Path $haltRoot $haltPart[0]
    $haltActual = (Get-FileHash -LiteralPath $haltPath -Algorithm SHA256).Hash
    if ($haltActual -ne $haltPart[1]) {
        throw "ROM file $($haltPart[0]) SHA-256 mismatch: expected $($haltPart[1]), got $haltActual ($haltPath)"
    }
}
Write-Output "Verified $($haltRoms.Count) pinned ROMs and $($haltManifest.license_file)"

$previousHaltRoot = $env:HALT_TIMING_ROOT
Push-Location $haltRepoRoot
try {
    $env:HALT_TIMING_ROOT = $haltRoot
    & cargo test --release --test halt_timing_roms -- halt_timing --ignored --nocapture
    $haltTestExit = $LASTEXITCODE
} finally {
    $env:HALT_TIMING_ROOT = $previousHaltRoot
    Pop-Location
}
exit $haltTestExit
