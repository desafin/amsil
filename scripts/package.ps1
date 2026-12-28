# Builds the Windows release bundle: the executable, the libraries shipped next to it, the model
# download script, and docs.
# Usage: scripts\package.ps1 [build dir (default target\release)] [output dir (default dist)]
param([string]$Build = 'target\release', [string]$Out = 'dist')
$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$version = (Select-String -Path "$root\Cargo.toml" -Pattern '^version = "(.*)"' | Select-Object -First 1).Matches.Groups[1].Value
$name = "amsil-$version-windows-x86_64"
$stage = Join-Path $Out $name

if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item "$Build\amsil.exe" $stage

# Libraries the build puts next to the executable (ONNX Runtime's WebGPU and its helpers). The HEIF
# libraries are linked into the executable.
$libs = Get-ChildItem "$Build\*.dll"
if (-not ($libs | Where-Object Name -like 'webgpu_dawn*')) {
    throw 'webgpu_dawn.dll: library used by the executable not found'
}
$libs | Copy-Item -Destination $stage

# The Visual C++ runtime the executable and those libraries were built against, so the bundle runs
# on a computer that has none, or an older one, installed.
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vs = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
$crt = Get-ChildItem "$vs\VC\Redist\MSVC\*\x64\Microsoft.VC*.CRT" | Sort-Object FullName | Select-Object -Last 1
if (-not $crt) { throw 'Visual C++ runtime (VC\Redist) not found' }
$runtime = 'msvcp140.dll', 'msvcp140_1.dll', 'msvcp140_atomic_wait.dll', 'vcruntime140.dll', 'vcruntime140_1.dll'
foreach ($dll in $runtime) { Copy-Item (Join-Path $crt.FullName $dll) $stage }

Get-ChildItem "$stage\*.dll" | ForEach-Object { $_.Name } | Set-Content "$stage\BUNDLED-LIBS.txt"

Copy-Item "$root\scripts\fetch-models.ps1", "$root\scripts\fetch-models.cmd" $stage

# Documents shipped in the bundle: the same list as the Linux bundle (scripts/package.sh), with the
# same layout as the repository so their relative links keep working.
$docs = (Select-String -Path "$root\scripts\package.sh" -Pattern '^docs="(.*)"').Matches.Groups[1].Value -split ' '
foreach ($path in $docs) {
    $target = Join-Path $stage $path
    New-Item -ItemType Directory -Force (Split-Path -Parent $target) | Out-Null
    Copy-Item -Recurse "$root\$path" $target
}

$zip = Join-Path $Out "$name.zip"
if (Test-Path $zip) { Remove-Item $zip }
Compress-Archive -Path $stage -DestinationPath $zip
$hash = (Get-FileHash -Algorithm SHA256 $zip).Hash.ToLower()
"$hash  $name.zip" | Set-Content -Encoding ascii "$zip.sha256"
Write-Host "Created: $zip"
Get-Content "$stage\BUNDLED-LIBS.txt"
