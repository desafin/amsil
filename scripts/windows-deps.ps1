# Builds the libraries the Windows build links against: libheif with the x265 encoder and the
# libde265 decoder, as static libraries, with vcpkg. Takes about 6 minutes the first time.
# Usage: scripts\windows-deps.ps1 [vcpkg folder (default: %VCPKG_ROOT%, else .\vcpkg)]
# Afterwards build with VCPKG_ROOT set to that folder.
param([string]$Vcpkg = $(if ($env:VCPKG_ROOT) { $env:VCPKG_ROOT } else { 'vcpkg' }))
$ErrorActionPreference = 'Stop'

# The vcpkg release whose libheif (1.23) matches the Rust bindings in Cargo.lock.
$tag = '2026.07.29'
if (-not (Test-Path "$Vcpkg\vcpkg.exe")) {
    if (-not (Test-Path "$Vcpkg\.git")) {
        git clone --depth 1 --branch $tag https://github.com/microsoft/vcpkg $Vcpkg
        if ($LASTEXITCODE -ne 0) { throw 'could not download vcpkg' }
    }
    & "$Vcpkg\bootstrap-vcpkg.bat" -disableMetrics
    if ($LASTEXITCODE -ne 0) { throw 'could not set up vcpkg' }
}
if ($env:VCPKG_DEFAULT_BINARY_CACHE) {
    New-Item -ItemType Directory -Force $env:VCPKG_DEFAULT_BINARY_CACHE | Out-Null
}
# The triplet in windows-triplets builds x265 for 10-bit.
& "$Vcpkg\vcpkg.exe" install 'libheif[core,hevc]:x64-windows-static-md' "--overlay-triplets=$PSScriptRoot\windows-triplets"
if ($LASTEXITCODE -ne 0) { throw 'could not build libheif' }
