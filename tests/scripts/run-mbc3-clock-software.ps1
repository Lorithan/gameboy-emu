param([string]$RomRoot)

# #101 G7: verify the pinned MBC3 clock software (totp-gb), its licence, README
# and code table, then run the headless smoke tests. See
# tests/fixtures/mbc3-clock-software.json for sources.

$ErrorActionPreference = 'Stop'
$clkRepoRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$clkManifest = Get-Content -LiteralPath (Join-Path $clkRepoRoot 'tests/fixtures/mbc3-clock-software.json') -Raw | ConvertFrom-Json
if (-not $RomRoot) { $RomRoot = Join-Path $clkRepoRoot 'target/test-roms' }
$clkRoot = (Resolve-Path -LiteralPath $RomRoot).Path

$clkParts = @(
    @($clkManifest.license_file, $clkManifest.license_sha256),
    @($clkManifest.readme_file, $clkManifest.readme_sha256))
foreach ($clkEntry in @($clkManifest.roms) + @($clkManifest.data)) {
    $clkParts += , @($clkEntry.file, $clkEntry.sha256)
}
foreach ($clkPart in $clkParts) {
    $clkPath = Join-Path $clkRoot $clkPart[0]
    $clkActual = (Get-FileHash -LiteralPath $clkPath -Algorithm SHA256).Hash
    if ($clkActual -ne $clkPart[1]) {
        throw "MBC3 clock software $($clkPart[0]) SHA-256 mismatch: expected $($clkPart[1]), got $clkActual ($clkPath)"
    }
    Write-Output "Verified pinned $($clkPart[0])"
}

$previousClkRoot = $env:MBC3_CLOCK_SOFTWARE_ROOT
Push-Location $clkRepoRoot
try {
    $env:MBC3_CLOCK_SOFTWARE_ROOT = $clkRoot
    & cargo test --release --test mbc3_clock_software -- --include-ignored --nocapture --test-threads=1
    $clkTestExit = $LASTEXITCODE
} finally {
    $env:MBC3_CLOCK_SOFTWARE_ROOT = $previousClkRoot
    Pop-Location
}
exit $clkTestExit
