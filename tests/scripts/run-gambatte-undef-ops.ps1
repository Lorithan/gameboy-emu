param([string]$RomRoot)

# #131: verify the pinned Gambatte undefined-opcode ROMs and their licence file, then run them
# headless. See tests/fixtures/gambatte-undef-ops.json for sources.

$ErrorActionPreference = 'Stop'
$undefRepoRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$undefManifest = Get-Content -LiteralPath (Join-Path $undefRepoRoot 'tests/fixtures/gambatte-undef-ops.json') -Raw | ConvertFrom-Json
if (-not $RomRoot) { $RomRoot = Join-Path $undefRepoRoot 'target/test-roms' }
$undefRoot = (Resolve-Path -LiteralPath $RomRoot).Path

$undefRoms = @($undefManifest.fixtures)
$undefParts = @(, @($undefManifest.license_file, $undefManifest.license_sha256))
foreach ($undefFixture in $undefRoms) { $undefParts += , @($undefFixture.file, $undefFixture.sha256) }
foreach ($undefPart in $undefParts) {
    $undefPath = Join-Path $undefRoot $undefPart[0]
    $undefActual = (Get-FileHash -LiteralPath $undefPath -Algorithm SHA256).Hash
    if ($undefActual -ne $undefPart[1]) {
        throw "Gambatte file $($undefPart[0]) SHA-256 mismatch: expected $($undefPart[1]), got $undefActual ($undefPath)"
    }
}
Write-Output "Verified $($undefRoms.Count) pinned Gambatte ROMs and $($undefManifest.license_file)"

$previousUndefRoot = $env:GAMBATTE_UNDEF_OPS_ROOT
Push-Location $undefRepoRoot
try {
    $env:GAMBATTE_UNDEF_OPS_ROOT = $undefRoot
    & cargo test --release --test undefined_opcode_roms -- --ignored --nocapture
    $undefTestExit = $LASTEXITCODE
} finally {
    $env:GAMBATTE_UNDEF_OPS_ROOT = $previousUndefRoot
    Pop-Location
}
exit $undefTestExit
