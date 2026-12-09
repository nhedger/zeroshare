# Installs the zeroshare command-line client on Windows:
#
#   irm https://zeroshare.app/install.ps1 | iex
#
# $env:ZEROSHARE_INSTALL_DIR picks the folder (default: %LOCALAPPDATA%\Programs\zeroshare), and
# $env:ZEROSHARE_VERSION a release, such as v0.1.0.

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$repository = 'https://github.com/nhedger/zeroshare'
$installDir = if ($env:ZEROSHARE_INSTALL_DIR) { $env:ZEROSHARE_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\zeroshare' }

# Windows on Arm runs the x64 build.
if (-not [Environment]::Is64BitOperatingSystem) {
    throw 'zeroshare needs 64-bit Windows.'
}

$asset = 'zeroshare-x86_64-pc-windows-msvc.zip'
$url = if ($env:ZEROSHARE_VERSION) {
    "$repository/releases/download/$env:ZEROSHARE_VERSION/$asset"
} else {
    "$repository/releases/latest/download/$asset"
}

$temp = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid())
New-Item -ItemType Directory $temp | Out-Null
try {
    Write-Host "Downloading $asset..."
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    Invoke-WebRequest -UseBasicParsing $url -OutFile (Join-Path $temp $asset)
    Invoke-WebRequest -UseBasicParsing "$url.sha256" -OutFile (Join-Path $temp "$asset.sha256")

    $expected = ((Get-Content -Raw (Join-Path $temp "$asset.sha256")).Trim() -split '\s+')[0]
    $actual = (Get-FileHash (Join-Path $temp $asset) -Algorithm SHA256).Hash
    if ($actual -ne $expected) {
        throw "The download doesn't match its checksum."
    }

    Expand-Archive (Join-Path $temp $asset) -DestinationPath $temp
    New-Item -ItemType Directory -Force $installDir | Out-Null
    Copy-Item -Force (Join-Path $temp 'zs.exe') $installDir
} finally {
    Remove-Item -Recurse -Force $temp
}

Write-Host "Installed zs in $installDir."

$path = [Environment]::GetEnvironmentVariable('Path', 'User')
if (($path -split ';') -notcontains $installDir) {
    [Environment]::SetEnvironmentVariable('Path', (@($path, $installDir) -ne '' -join ';'), 'User')
    $env:Path = "$env:Path;$installDir"
    Write-Host 'Added it to your PATH. Open a new terminal to use it everywhere.'
}
