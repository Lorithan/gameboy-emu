param([string]$RomRoot)

# #126: verify the pinned STAT timing ROMs and Gambatte's licence file, then run them headless.
# See tests/fixtures/stat-timing.json for sources.

$ErrorActionPreference = 'Stop'
$statRepoRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$statManifest = Get-Content -LiteralPath (Join-Path $statRepoRoot 'tests/fixtures/stat-timing.json') -Raw | ConvertFrom-Json
if (-not $RomRoot) { $RomRoot = Join-Path $statRepoRoot 'target/test-roms' }
$statRoot = (Resolve-Path -LiteralPath $RomRoot).Path

$statRoms = @($statManifest.fixtures)
$statParts = @(, @($statManifest.license_file, $statManifest.license_sha256))
foreach ($statFixture in $statRoms) { $statParts += , @($statFixture.file, $statFixture.sha256) }
foreach ($statPart in $statParts) {
    $statPath = Join-Path $statRoot $statPart[0]
    $statActual = (Get-FileHash -LiteralPath $statPath -Algorithm SHA256).Hash
    if ($statActual -ne $statPart[1]) {
        throw "ROM file $($statPart[0]) SHA-256 mismatch: expected $($statPart[1]), got $statActual ($statPath)"
    }
}
Write-Output "Verified $($statRoms.Count) pinned ROMs and $($statManifest.license_file)"

$previousStatRoot = $env:HALT_TIMING_ROOT
Push-Location $statRepoRoot
try {
    $env:HALT_TIMING_ROOT = $statRoot
    & cargo test --release --test halt_timing_roms -- stat_timing --ignored --nocapture
    $statTestExit = $LASTEXITCODE
} finally {
    $env:HALT_TIMING_ROOT = $previousStatRoot
    Pop-Location
}
exit $statTestExit
