# Downloads the portable ImageMagick build from the official GitHub releases,
# checks its SHA-256 checksum, and extracts it into engines\imagemagick.
#
#   .\scripts\fetch-imagemagick.ps1              # 64-bit, latest release
#   .\scripts\fetch-imagemagick.ps1 -Arch x86    # 32-bit Windows
#   .\scripts\fetch-imagemagick.ps1 -Version 7.1.2-36
#
# Uses the Q8 build: half the memory of the default Q16, which matters on
# low-RAM PCs. Every normal JPG/PNG/GIF/WebP is 8 bits per channel anyway.
param(
    [ValidateSet('x64', 'x86')] [string] $Arch = 'x64',
    [string] $Version = 'latest'
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'   # Invoke-WebRequest is much faster without it
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$root = Split-Path -Parent $PSScriptRoot
$target = Join-Path $root 'engines\imagemagick'

$api = if ($Version -eq 'latest') {
    'https://api.github.com/repos/ImageMagick/ImageMagick/releases/latest'
} else {
    "https://api.github.com/repos/ImageMagick/ImageMagick/releases/tags/$Version"
}
$release = Invoke-RestMethod -Uri $api -Headers @{ 'User-Agent' = 'fetch-imagemagick' }
$pattern = "^ImageMagick-.+-portable-Q8-$Arch\.7z$"
$asset = $release.assets | Where-Object { $_.name -match $pattern } | Select-Object -First 1
if (-not $asset) { throw "No asset matching $pattern in release $($release.tag_name)" }
if (-not $asset.digest -or $asset.digest -notmatch '^sha256:') {
    throw "Release $($release.tag_name) publishes no SHA-256 digest for $($asset.name); refusing to install an unverified file."
}
$expected = $asset.digest.Substring(7).ToUpperInvariant()

# Download into a new, empty folder of its own.
$work = Join-Path ([IO.Path]::GetTempPath()) ("imagemagick-" + [guid]::NewGuid())
New-Item -ItemType Directory $work | Out-Null
try {
    $archive = Join-Path $work $asset.name
    Write-Host "Downloading $($asset.name) ($([math]::Round($asset.size / 1MB, 1)) MB)..."
    Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $archive -UseBasicParsing

    $actual = (Get-FileHash -Algorithm SHA256 $archive).Hash
    if ($actual -ne $expected) { throw "Checksum mismatch for $($asset.name): expected $expected, got $actual" }
    Write-Host 'Checksum OK.'

    $extracted = Join-Path $work 'x'
    New-Item -ItemType Directory $extracted | Out-Null
    # Windows 10 1803+ ships bsdtar, which reads .7z; fall back to 7-Zip if it can't.
    & "$env:SystemRoot\System32\tar.exe" -xf $archive -C $extracted
    if ($LASTEXITCODE -ne 0) {
        $sevenZip = @("$env:ProgramFiles\7-Zip\7z.exe", "${env:ProgramFiles(x86)}\7-Zip\7z.exe") |
            Where-Object { Test-Path $_ } | Select-Object -First 1
        if (-not $sevenZip) { throw 'Could not extract the .7z archive. Install 7-Zip and run this again.' }
        & $sevenZip x $archive "-o$extracted" -y | Out-Null
        if ($LASTEXITCODE -ne 0) { throw '7-Zip failed to extract the archive.' }
    }

    # The archive may or may not wrap everything in a top-level folder.
    $magick = Get-ChildItem $extracted -Recurse -Filter 'magick.exe' | Select-Object -First 1
    if (-not $magick) { throw 'magick.exe not found in the archive.' }

    # The portable build ships 8 identical ~32 MB programs (compare.exe,
    # identify.exe, ...). We only call magick.exe, so drop the rest: 250 MB -> ~32 MB.
    # Config files, LICENSE.txt and NOTICE.txt stay (needed to redistribute).
    Get-ChildItem $magick.DirectoryName -Filter '*.exe' |
        Where-Object { $_.Name -ne 'magick.exe' } | Remove-Item -Force
    Remove-Item (Join-Path $magick.DirectoryName 'ChangeLog.md') -ErrorAction SilentlyContinue

    if (Test-Path $target) { Remove-Item -Recurse -Force $target }
    New-Item -ItemType Directory -Force (Split-Path $target) | Out-Null
    Move-Item $magick.DirectoryName $target
    Set-Content -Path (Join-Path $target 'VERSION.txt') -Value "$($asset.name)`r`nsha256:$expected"
    Write-Host "Installed ImageMagick $($release.tag_name) ($Arch, Q8) into $target"
}
finally {
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
