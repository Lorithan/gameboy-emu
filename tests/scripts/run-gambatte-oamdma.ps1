param([string]$RomRoot)

# #128: verify the pinned Gambatte OAM DMA ROMs and their licence file, then run them
# headless. See tests/fixtures/gambatte-oamdma.json for sources.

$ErrorActionPreference = 'Stop'
$dmaRepoRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$dmaManifest = Get-Content -LiteralPath (Join-Path $dmaRepoRoot 'tests/fixtures/gambatte-oamdma.json') -Raw | ConvertFrom-Json
if (-not $RomRoot) { $RomRoot = Join-Path $dmaRepoRoot 'target/test-roms' }
$dmaRoot = (Resolve-Path -LiteralPath $RomRoot).Path

$dmaRoms = @($dmaManifest.fixtures) + @($dmaManifest.known_failures)
$dmaParts = @(, @($dmaManifest.license_file, $dmaManifest.license_sha256))
foreach ($dmaFixture in $dmaRoms) { $dmaParts += , @($dmaFixture.file, $dmaFixture.sha256) }
foreach ($dmaPart in $dmaParts) {
    $dmaPath = Join-Path $dmaRoot $dmaPart[0]
    $dmaActual = (Get-FileHash -LiteralPath $dmaPath -Algorithm SHA256).Hash
    if ($dmaActual -ne $dmaPart[1]) {
        throw "Gambatte file $($dmaPart[0]) SHA-256 mismatch: expected $($dmaPart[1]), got $dmaActual ($dmaPath)"
    }
}
Write-Output "Verified $($dmaRoms.Count) pinned Gambatte ROMs and $($dmaManifest.license_file)"

$previousDmaRoot = $env:GAMBATTE_OAMDMA_ROOT
Push-Location $dmaRepoRoot
try {
    $env:GAMBATTE_OAMDMA_ROOT = $dmaRoot
    & cargo test --release --test oam_dma_roms -- --ignored --nocapture
    $dmaTestExit = $LASTEXITCODE
} finally {
    $env:GAMBATTE_OAMDMA_ROOT = $previousDmaRoot
    Pop-Location
}
exit $dmaTestExit
