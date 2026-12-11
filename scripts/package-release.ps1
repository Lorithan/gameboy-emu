param([string]$Tag = 'v0.1.0', [string]$Out)

# #116 A14: builds the Windows x64 release zip from a tag.
#
# Checks out the tag into a fresh worktree under target/, builds it with
# `cargo build --release --locked` (a full build, SDL3 included, so nothing
# stale from the working tree can leak in), checks that the executable imports
# no C runtime DLL, and writes
#   <Out>/gameboy-emu-<version>-windows-x64.zip
# holding one folder, gameboy-emu-<version>/, with the executable, README.md,
# LICENSE, CHANGELOG.md, THIRD-PARTY-NOTICES.md and docs/COMPATIBILITY.md.
# Prints the zip's SHA-256. The worktree is removed afterwards.
#
# Needs Rust, CMake and Visual Studio's C++ tools (for dumpbin).

$ErrorActionPreference = 'Stop'
$repoRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
if (-not $Out) { $Out = Join-Path $repoRoot 'target/dist' }

if ($Tag -notmatch '^v(\d+\.\d+\.\d+)$') { throw "Tag '$Tag' is not of the form vX.Y.Z" }
$version = $Matches[1]

& git -C $repoRoot rev-parse --verify --quiet "refs/tags/$Tag" | Out-Null
if ($LASTEXITCODE -ne 0) { throw "Tag $Tag does not exist" }

# dumpbin, from the newest Visual Studio with the C++ tools.
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
if (-not (Test-Path -LiteralPath $vswhere)) { throw "vswhere not found at $vswhere" }
$dumpbin = & $vswhere -latest -products * -find 'VC/Tools/MSVC/**/bin/Hostx64/x64/dumpbin.exe' | Select-Object -First 1
if (-not $dumpbin) { throw 'dumpbin not found; install the Visual Studio C++ tools' }

$worktree = Join-Path $repoRoot "target/release-build/$Tag"
if (Test-Path -LiteralPath $worktree) {
    & git -C $repoRoot worktree remove --force $worktree
    if (Test-Path -LiteralPath $worktree) { Remove-Item -LiteralPath $worktree -Recurse -Force }
}
& git -C $repoRoot worktree prune
& git -C $repoRoot worktree add --detach $worktree $Tag
if ($LASTEXITCODE -ne 0) { throw "git worktree add failed for $Tag" }

try {
    # The tag's version must match the frontend's.
    $manifest = Get-Content -LiteralPath (Join-Path $worktree 'frontends/sdl/Cargo.toml') -Raw
    if ($manifest -notmatch '(?m)^version\s*=\s*"([^"]+)"') { throw 'No version in frontends/sdl/Cargo.toml' }
    if ($Matches[1] -ne $version) { throw "Tag $Tag does not match the frontend's version $($Matches[1])" }

    Push-Location $worktree
    try {
        & cargo build --release --locked -p gameboy-sdl
        if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
    } finally {
        Pop-Location
    }

    $exe = Join-Path $worktree 'target/release/gameboy-emu.exe'
    if (-not (Test-Path -LiteralPath $exe)) { throw "No executable at $exe" }

    # The imports: only Windows system DLLs, no C runtime.
    $dump = & $dumpbin /nologo /dependents $exe
    if ($LASTEXITCODE -ne 0) { throw 'dumpbin failed' }
    $imports = @($dump | ForEach-Object { $_.Trim() } | Where-Object { $_ -match '\.dll$' })
    if ($imports.Count -eq 0) { throw 'dumpbin listed no imports' }
    Write-Output "Imports: $($imports -join ', ')"
    $runtime = @($imports | Where-Object { $_ -match '^(vcruntime|msvcp|msvcr|ucrtbase|api-ms-win-crt-|sdl)' })
    if ($runtime.Count -gt 0) { throw "The executable imports runtime DLLs: $($runtime -join ', ')" }

    # Assemble the zip. Entry names use '/', and all sit under one folder.
    $folder = "gameboy-emu-$version"
    $files = [ordered]@{
        'gameboy-emu.exe'        = $exe
        'README.md'              = Join-Path $worktree 'README.md'
        'LICENSE'                = Join-Path $worktree 'LICENSE'
        'CHANGELOG.md'           = Join-Path $worktree 'CHANGELOG.md'
        'THIRD-PARTY-NOTICES.md' = Join-Path $worktree 'THIRD-PARTY-NOTICES.md'
        'docs/COMPATIBILITY.md'  = Join-Path $worktree 'docs/COMPATIBILITY.md'
    }
    foreach ($source in $files.Values) {
        if (-not (Test-Path -LiteralPath $source)) { throw "Missing $source" }
    }

    New-Item -ItemType Directory -Force -Path $Out | Out-Null
    $zip = Join-Path ([IO.Path]::GetFullPath($Out)) "gameboy-emu-$version-windows-x64.zip"
    if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Force }

    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = [IO.Compression.ZipFile]::Open($zip, [IO.Compression.ZipArchiveMode]::Create)
    try {
        foreach ($name in $files.Keys) {
            [IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
                $archive, $files[$name], "$folder/$name",
                [IO.Compression.CompressionLevel]::Optimal) | Out-Null
        }
    } finally {
        $archive.Dispose()
    }

    $hash = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash
    Write-Output "Wrote $zip"
    Write-Output "SHA-256 $hash"
} finally {
    & git -C $repoRoot worktree remove --force $worktree
}
