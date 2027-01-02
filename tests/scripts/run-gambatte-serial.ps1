param([string]$RomRoot)

# #132: verify the pinned Gambatte serial ROMs and their licence file, then run them
# headless. See tests/fixtures/gambatte-serial.json for sources.

$ErrorActionPreference = 'Stop'
$serialRepoRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$serialManifest = Get-Content -LiteralPath (Join-Path $serialRepoRoot 'tests/fixtures/gambatte-serial.json') -Raw | ConvertFrom-Json
if (-not $RomRoot) { $RomRoot = Join-Path $serialRepoRoot 'target/test-roms' }
$serialRoot = (Resolve-Path -LiteralPath $RomRoot).Path

$serialRoms = @($serialManifest.fixtures)
$serialParts = @(, @($serialManifest.license_file, $serialManifest.license_sha256))
foreach ($serialFixture in $serialRoms) { $serialParts += , @($serialFixture.file, $serialFixture.sha256) }
foreach ($serialPart in $serialParts) {
    $serialPath = Join-Path $serialRoot $serialPart[0]
    $serialActual = (Get-FileHash -LiteralPath $serialPath -Algorithm SHA256).Hash
    if ($serialActual -ne $serialPart[1]) {
        throw "Gambatte file $($serialPart[0]) SHA-256 mismatch: expected $($serialPart[1]), got $serialActual ($serialPath)"
    }
}
Write-Output "Verified $($serialRoms.Count) pinned Gambatte ROMs and $($serialManifest.license_file)"

$previousSerialRoot = $env:GAMBATTE_SERIAL_ROOT
Push-Location $serialRepoRoot
try {
    $env:GAMBATTE_SERIAL_ROOT = $serialRoot
    & cargo test --release --test serial_roms -- --ignored --nocapture
    $serialTestExit = $LASTEXITCODE
} finally {
    $env:GAMBATTE_SERIAL_ROOT = $previousSerialRoot
    Pop-Location
}
exit $serialTestExit
