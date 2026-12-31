# Downloads a static FFmpeg essentials build and installs ffmpeg.exe + ffprobe.exe
# into vendor/ffmpeg/bin. Run from PowerShell:
#   powershell -ExecutionPolicy Bypass -File scripts/fetch-ffmpeg.ps1
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$vendor = Join-Path $root "vendor\ffmpeg"
$bin = Join-Path $vendor "bin"
$zip = Join-Path $root "ffmpeg-release-essentials.zip"
$url = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip"
New-Item -ItemType Directory -Force -Path $bin | Out-Null
Write-Host "Downloading $url ..."
Invoke-WebRequest -Uri $url -OutFile $zip
Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive = [IO.Compression.ZipFile]::OpenRead($zip)
try {
    foreach ($entry in $archive.Entries) {
        if ($entry.Name -in @("ffmpeg.exe", "ffprobe.exe", "LICENSE", "README.txt")) {
            $dest = if ($entry.Name -like "*.exe") { Join-Path $bin $entry.Name } else { Join-Path $vendor $entry.Name }
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $dest, $true)
        }
    }
} finally {
    $archive.Dispose()
}
Remove-Item $zip -Force
Write-Host "Installed FFmpeg to $bin"
