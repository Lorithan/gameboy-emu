param([string]$RomRoot)

# #96 G2: verify the pinned MBC5 software and its licence files, then run the
# headless smoke tests. See tests/fixtures/mbc5-software.json for sources.

$ErrorActionPreference = 'Stop'
$swRepoRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$swManifest = Get-Content -LiteralPath (Join-Path $swRepoRoot 'tests/fixtures/mbc5-software.json') -Raw | ConvertFrom-Json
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
            throw "MBC5 software $($swPart[0]) SHA-256 mismatch: expected $($swPart[1]), got $swActual ($swPath)"
        }
    }
    Write-Output "Verified pinned MBC5 software $($swRom.id)"
}

$previousSwRoot = $env:MBC5_SOFTWARE_ROOT
Push-Location $swRepoRoot
try {
    $env:MBC5_SOFTWARE_ROOT = $swRoot
    & cargo test --release --test mbc5_software -- --ignored --nocapture --test-threads=1
    $swTestExit = $LASTEXITCODE
} finally {
    $env:MBC5_SOFTWARE_ROOT = $previousSwRoot
    Pop-Location
}
exit $swTestExit
