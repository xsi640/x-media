# Build a release bundle with FFmpeg sidecars into dist/x-media
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    cargo build --release --offline
    $dist = Join-Path $root "dist\x-media"
    New-Item -ItemType Directory -Force -Path $dist | Out-Null
    Copy-Item (Join-Path $root "target\release\x-media-app.exe") (Join-Path $dist "x-media-app.exe") -Force
    foreach ($name in @("ffmpeg.exe", "ffprobe.exe")) {
        Copy-Item (Join-Path $root "vendor\ffmpeg\bin\$name") (Join-Path $dist $name) -Force
    }
    Copy-Item (Join-Path $root "vendor\ffmpeg\LICENSE") (Join-Path $dist "FFMPEG-LICENSE") -Force
    Copy-Item (Join-Path $root "README.md") (Join-Path $dist "README.md") -Force
    $zip = Join-Path $root "dist\x-media-windows-x64.zip"
    if (Test-Path $zip) { Remove-Item $zip -Force }
    Compress-Archive -Path (Join-Path $dist "*") -DestinationPath $zip
    Write-Host "Packaged: $zip"
} finally {
    Pop-Location
}
