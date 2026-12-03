param([string]$RomRoot)

# #98 G4: verify the pinned MBC3 clock test ROMs and their licence files, then
# run them headless. See tests/fixtures/mbc3-rtc.json for sources.

$ErrorActionPreference = 'Stop'
$rtcRepoRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$rtcManifest = Get-Content -LiteralPath (Join-Path $rtcRepoRoot 'tests/fixtures/mbc3-rtc.json') -Raw | ConvertFrom-Json
if (-not $RomRoot) { $RomRoot = Join-Path $rtcRepoRoot 'target/test-roms' }
$rtcRoot = (Resolve-Path -LiteralPath $RomRoot).Path

foreach ($rtcRom in $rtcManifest.roms) {
    $rtcParts = @(@($rtcRom.file, $rtcRom.sha256), @($rtcRom.license_file, $rtcRom.license_sha256))
    if ($rtcRom.symbols_file) { $rtcParts += , @($rtcRom.symbols_file, $rtcRom.symbols_sha256) }
    foreach ($rtcPart in $rtcParts) {
        $rtcPath = Join-Path $rtcRoot $rtcPart[0]
        $rtcActual = (Get-FileHash -LiteralPath $rtcPath -Algorithm SHA256).Hash
        if ($rtcActual -ne $rtcPart[1]) {
            throw "RTC ROM $($rtcPart[0]) SHA-256 mismatch: expected $($rtcPart[1]), got $rtcActual ($rtcPath)"
        }
    }
    Write-Output "Verified pinned RTC ROM $($rtcRom.id)"
}

$previousRtcRoot = $env:MBC3_RTC_ROOT
Push-Location $rtcRepoRoot
try {
    $env:MBC3_RTC_ROOT = $rtcRoot
    & cargo test --release --test mbc3_rtc -- --ignored --nocapture --test-threads=1
    $rtcTestExit = $LASTEXITCODE
} finally {
    $env:MBC3_RTC_ROOT = $previousRtcRoot
    Pop-Location
}
exit $rtcTestExit
