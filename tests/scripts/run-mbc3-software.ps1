param([string]$RomRoot)

# #95 G1: verify the pinned MBC3 software and its licence files, then run the
# headless smoke tests. See tests/fixtures/mbc3-software.json for sources.

$ErrorActionPreference = 'Stop'
$swRepoRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$swManifest = Get-Content -LiteralPath (Join-Path $swRepoRoot 'tests/fixtures/mbc3-software.json') -Raw | ConvertFrom-Json
if (-not $RomRoot) { $RomRoot = Join-Path $swRepoRoot 'target/test-roms' }
$swRoot = (Resolve-Path -LiteralPath $RomRoot).Path

foreach ($swRom in $swManifest.roms) {
    foreach ($swPart in @(
            @($swRom.file, $swRom.sha256),
            @($swRom.license_file, $swRom.license_sha256),
            @($swRom.readme_file, $swRom.readme_sha256))) {
        $swPath = Join-Path $swRoot $swPart[0]
        $swActual = (Get-FileHash -LiteralPath $swPath -Algorithm SHA256).Hash
        if ($swActual -ne $swPart[1]) {
            throw "MBC3 software $($swPart[0]) SHA-256 mismatch: expected $($swPart[1]), got $swActual ($swPath)"
        }
    }
    Write-Output "Verified pinned MBC3 software $($swRom.id)"
}

$previousSwRoot = $env:MBC3_SOFTWARE_ROOT
Push-Location $swRepoRoot
try {
    $env:MBC3_SOFTWARE_ROOT = $swRoot
    & cargo test --release --test mbc3_software -- --ignored --nocapture --test-threads=1
    $swTestExit = $LASTEXITCODE
} finally {
    $env:MBC3_SOFTWARE_ROOT = $previousSwRoot
    Pop-Location
}
exit $swTestExit
