param([string]$RomRoot)

# #104 A2: verify the pinned SameSuite ROMs and their licence file, then run them
# headless. See tests/fixtures/samesuite-apu.json for sources.

$ErrorActionPreference = 'Stop'
$apuRepoRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$apuManifest = Get-Content -LiteralPath (Join-Path $apuRepoRoot 'tests/fixtures/samesuite-apu.json') -Raw | ConvertFrom-Json
if (-not $RomRoot) { $RomRoot = Join-Path $apuRepoRoot 'target/test-roms' }
$apuRoot = (Resolve-Path -LiteralPath $RomRoot).Path

$apuParts = @(, @($apuManifest.license_file, $apuManifest.license_sha256))
foreach ($apuFixture in $apuManifest.fixtures) { $apuParts += , @($apuFixture.file, $apuFixture.sha256) }
foreach ($apuPart in $apuParts) {
    $apuPath = Join-Path $apuRoot $apuPart[0]
    $apuActual = (Get-FileHash -LiteralPath $apuPath -Algorithm SHA256).Hash
    if ($apuActual -ne $apuPart[1]) {
        throw "SameSuite file $($apuPart[0]) SHA-256 mismatch: expected $($apuPart[1]), got $apuActual ($apuPath)"
    }
}
Write-Output "Verified $($apuManifest.fixtures.Count) pinned SameSuite ROMs and $($apuManifest.license_file)"

$previousApuRoot = $env:SAMESUITE_APU_ROOT
Push-Location $apuRepoRoot
try {
    $env:SAMESUITE_APU_ROOT = Join-Path $apuRoot 'same-suite/apu'
    & cargo test --release --test apu_roms samesuite_ -- --ignored --nocapture --test-threads=1
    $apuTestExit = $LASTEXITCODE
} finally {
    $env:SAMESUITE_APU_ROOT = $previousApuRoot
    Pop-Location
}
exit $apuTestExit
