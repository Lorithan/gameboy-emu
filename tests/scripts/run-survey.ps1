param([string]$RomRoot, [string]$Out)

# #115 A13: the compatibility survey. Verifies both pinned archives, extracts
# them afresh under target/test-roms/survey, converts every reference PNG to a
# shade file, and runs the ignored survey test, which writes one CSV row per
# ROM. A ROM failing does not fail this script; a harness error does (a hash
# mismatch, a missing file, or a gated ROM the survey does not pass).
# Not one of the gate scripts. See tests/fixtures/survey.json.

$ErrorActionPreference = 'Stop'
$surveyRepoRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$surveyManifest = Get-Content -LiteralPath (Join-Path $surveyRepoRoot 'tests/fixtures/survey.json') -Raw | ConvertFrom-Json
if (-not $RomRoot) { $RomRoot = Join-Path $surveyRepoRoot 'target/test-roms' }
if (-not $Out) { $Out = Join-Path $surveyRepoRoot 'target/survey/results.csv' }
$surveyRoot = (Resolve-Path -LiteralPath $RomRoot).Path

Add-Type -AssemblyName System.IO.Compression.FileSystem
foreach ($archive in $surveyManifest.archives) {
    $path = Join-Path $surveyRoot $archive.file
    $actual = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
    if ($actual -ne $archive.sha256) {
        throw "$($archive.name) SHA-256 mismatch: expected $($archive.sha256), got $actual ($path)"
    }
    $target = Join-Path $surveyRoot $archive.extract_to
    if (Test-Path -LiteralPath $target) { Remove-Item -LiteralPath $target -Recurse -Force }
    New-Item -ItemType Directory -Path $target | Out-Null
    [IO.Compression.ZipFile]::ExtractToDirectory($path, $target)
    Write-Output "Verified and extracted $($archive.name)"
}

# The Mooneye archive holds one top-level folder; the survey reads inside it.
$mooneyeTarget = Join-Path $surveyRoot 'survey/mooneye'
$mooneyeInner = Get-ChildItem -LiteralPath $mooneyeTarget -Directory
if ($mooneyeInner.Count -eq 1 -and -not (Test-Path (Join-Path $mooneyeTarget 'acceptance'))) {
    $mooneyeTarget = $mooneyeInner[0].FullName
}

# Reference PNGs to shade files: 0 White (#FFFFFF) to 3 Black (#000000). A
# PNG with any other colour, or not 160x144, gets no shade file.
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Text;
public static class SurveyShades {
    public static string Convert(string path) {
        using (var bitmap = new Bitmap(path)) {
            if (bitmap.Width != 160 || bitmap.Height != 144) return null;
            var data = bitmap.LockBits(new Rectangle(0, 0, 160, 144), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
            try {
                var pixels = new int[160 * 144];
                for (int y = 0; y < 144; y++)
                    Marshal.Copy(IntPtr.Add(data.Scan0, y * data.Stride), pixels, y * 160, 160);
                var text = new StringBuilder();
                for (int y = 0; y < 144; y++) {
                    for (int x = 0; x < 160; x++) {
                        switch (pixels[y * 160 + x] & 0xFFFFFF) {
                            case 0xFFFFFF: text.Append('0'); break;
                            case 0xAAAAAA: text.Append('1'); break;
                            case 0x555555: text.Append('2'); break;
                            case 0x000000: text.Append('3'); break;
                            default: return null;
                        }
                    }
                    text.Append('\n');
                }
                return text.ToString();
            } finally {
                bitmap.UnlockBits(data);
            }
        }
    }
}
'@
$collectionTarget = Join-Path $surveyRoot 'survey/c-sp'
$converted = 0
$skipped = 0
foreach ($png in Get-ChildItem -LiteralPath $collectionTarget -Recurse -Filter '*.png') {
    $text = [SurveyShades]::Convert($png.FullName)
    if ($null -eq $text) { $skipped++; continue }
    [IO.File]::WriteAllText($png.FullName + '.shades', $text)
    $converted++
}
Write-Output "Converted $converted reference PNGs to shades ($skipped have other colours or sizes)"

$previous = @($env:SURVEY_COLLECTION_ROOT, $env:SURVEY_MOONEYE_ROOT, $env:SURVEY_OUT)
Push-Location $surveyRepoRoot
try {
    $env:SURVEY_COLLECTION_ROOT = $collectionTarget
    $env:SURVEY_MOONEYE_ROOT = $mooneyeTarget
    $env:SURVEY_OUT = $Out
    & cargo test --release --test survey -- --ignored --nocapture
    $surveyExit = $LASTEXITCODE
} finally {
    $env:SURVEY_COLLECTION_ROOT, $env:SURVEY_MOONEYE_ROOT, $env:SURVEY_OUT = $previous
    Pop-Location
}
exit $surveyExit
