# Builds a release and puts everything in dist\FileConverter (plus a .zip),
# ready to copy to another PC.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }

    $dist = Join-Path $root 'dist\FileConverter'
    if (Test-Path $dist) { Remove-Item -Recurse -Force $dist }
    New-Item -ItemType Directory -Force $dist | Out-Null

    Copy-Item 'target\release\fileconverter.exe', 'target\release\fileconverter-setup.exe' $dist
    if (Test-Path 'engines') {
        Copy-Item -Recurse 'engines' (Join-Path $dist 'engines')
    } else {
        Write-Warning 'No engines folder found: images, audio and video will not convert (see README).'
    }

    $zip = Join-Path $root 'dist\FileConverter.zip'
    Compress-Archive -Path $dist -DestinationPath $zip -Force
    Write-Host "Done: $zip"
} finally {
    Pop-Location
}
