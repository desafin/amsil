# Downloads the AI models into the model folder (Windows). Sources (release tag or commit) and SHA-256
# sums are pinned; they are the same as in fetch-models.sh.
# Run fetch-models.cmd, or: powershell -ExecutionPolicy Bypass -File fetch-models.ps1
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$dir = if ($env:AMSIL_MODELS) { $env:AMSIL_MODELS } else { Join-Path $env:LOCALAPPDATA 'amsil\models' }

# Download a file and verify its checksum; on mismatch, delete it and stop.
function Get-Verified($url, $file, $sha256, $name) {
    Write-Host "${name}: downloading..."
    curl.exe -fL --progress-bar -o $file $url
    if ($LASTEXITCODE -ne 0) { throw "${name}: download failed." }
    if ((Get-FileHash -Algorithm SHA256 $file).Hash -ne $sha256) {
        Remove-Item -Force $file
        throw "${name}: checksum mismatch, not installed."
    }
}

function New-TempFolder {
    $tmp = Join-Path ([IO.Path]::GetTempPath()) ("amsil-models-" + [Guid]::NewGuid())
    New-Item -ItemType Directory -Force $tmp | Out-Null
    $tmp
}

# Download and unpack a model bundle (zip) from a darktable-ai release.
function Get-DtModel($name, $sha256) {
    if (Test-Path (Join-Path $dir $name)) {
        Write-Host "${name}: already installed ($dir\$name)"
        return
    }
    $tmp = New-TempFolder
    try {
        Get-Verified "https://github.com/darktable-org/darktable-ai/releases/download/release-5.6.0/$name.dtmodel" `
            "$tmp\model.zip" $sha256 $name
        Expand-Archive "$tmp\model.zip" "$tmp\unpacked"
        New-Item -ItemType Directory -Force $dir | Out-Null
        Move-Item "$tmp\unpacked\$name" (Join-Path $dir $name)
        Write-Host "${name}: installed ($dir\$name)"
    } finally {
        Remove-Item -Recurse -Force $tmp
    }
}

# Download a single file into a subfolder of the model folder.
function Get-ModelFile($folder, $file, $url, $sha256) {
    $target = Join-Path (Join-Path $dir $folder) $file
    if (Test-Path $target) {
        Write-Host "${folder}: already installed ($target)"
        return
    }
    $tmp = New-TempFolder
    try {
        Get-Verified $url "$tmp\$file" $sha256 $folder
        New-Item -ItemType Directory -Force (Join-Path $dir $folder) | Out-Null
        Move-Item "$tmp\$file" $target
        Write-Host "${folder}: installed ($target)"
    } finally {
        Remove-Item -Recurse -Force $tmp
    }
}

# Denoise: RawNIND UtNet2 (GPL-3.0, 58MB)
Get-DtModel 'rawdenoise-nind' 'd71b5f1e727c85a359e6f74dca9e2016c9d8fc3e2f7ac3e9b347d80ceca969af'

# Masking: Segment Anything 2.1 Hiera Small (Apache-2.0, 170MB)
Get-DtModel 'mask-object-sam21-small' '06a629ac1adf40daec47d2191cbdbdac609d93769584a05f65f4276bf784663f'

# Photo classification (preset suggestions): OpenAI CLIP ViT-B/32 image encoder, fp16 (MIT, 176MB)
Get-ModelFile 'clip-vit-b32' 'vision_model_fp16.onnx' `
    'https://huggingface.co/Xenova/clip-vit-base-patch32/resolve/6b7c523703ae26e39be4b03774966f8571c7f523/onnx/vision_model_fp16.onnx' `
    '35c4e0fb0aeee527dcde1693520b214a34424a786babd530f35366bad5844efd'

# Skin detection (skin retouching): MediaPipe selfie multiclass 256x256 converted to ONNX (Apache-2.0, 16MB).
Get-ModelFile 'selfie-multiclass' 'model.onnx' `
    'https://huggingface.co/senty-au/selfie_multiclass_256x256-ONNX/resolve/6db8421a7150ac20558f2c24675078eb3a1a04d0/onnx/model.onnx' `
    '35ec1ecd9ee7f85073c99c00020b7f6751b69506eeacf683bc8665f6117f85b0'
