<img src="assets/icon/amsil-128.png" width="96" alt="Amsil icon: a print under a red darkroom safelight">

# Amsil (암실)

[한국어](README.md) | **English**

A photo developer for Linux and Windows that batch-processes camera RAW files and exports compact 10-bit HEIF (HEVC), or JPEG that opens everywhere.

![The Amsil workspace: photo list on the left, preview in the middle, presets and adjustment panels on the right](assets/screenshots/workspace.en.jpg)

## Quick start

Download the bundle from the [releases page](https://github.com/desafin/amsil/releases), extract it, and run it.

**Linux** (`amsil-<version>-linux-x86_64.tar.gz`)

```sh
tar xf amsil-*-linux-x86_64.tar.gz
cd amsil-*-linux-x86_64
./fetch-models.sh   # optional: download AI models (about 420 MB)
./amsil             # run it from here
./install.sh        # or install it: application menu and an amsil command (~/.local, this user only)
```

**Windows** (`amsil-<version>-windows-x86_64.zip`)

1. Extract the zip (right-click → Extract All).
2. Optional: double-click `fetch-models.cmd` to download the AI models (about 420 MB).
3. Double-click `amsil.exe`. ([About the warning on the first run](docs/en/getting-started.md#windows))

For 64-bit Linux (Ubuntu 24.04 or a similarly recent distribution is recommended) and 64-bit Windows (checked on Windows 11). macOS is not supported. Basic processing and export work without downloading the AI models.

From there everything happens in the app. **[Help]** (F1) at the top walks you through the first steps.

## First conversion

1. Create a project file (`name.amsil`) with **[New project]**. ([More](docs/en/getting-started.md#first-conversion))
2. Import a folder of RAW photos with **[Import folder]**. The photo list appears on the left. ([More](docs/en/getting-started.md#layout))
3. Select a photo and apply a preset in the right panel. ([More](docs/en/adjust.md#presets-and-fine-adjustments))
4. Choose an **[Output folder…]** and the format (HEIF or JPEG), and click **[Export all]**. ([More](docs/en/export.md#output-folder))

Originals are never changed; edits are saved to the project file as you make them.

## Features

- **Compact output:** in one test, 309 24-megapixel photos (11 GB of RAW) exported to about 840 MB of HEIF. ([Quality](docs/en/export.md#quality-heif))
- **JPEG export:** photos for the web or for places such as Discord, which cannot preview HEIF, can be exported as JPEG. ([Format](docs/en/export.md#format))
- **Batch processing:** uses CPU cores and adjusts the number of simultaneous jobs to available memory. ([Export](docs/en/export.md#export-selected-and-export-all), [Command line](docs/en/cli.md))
- **Quick adjustments:** apply presets, compare before and after, or get preset suggestions based on image content. ([Adjustments](docs/en/adjust.md), [Preset suggestions](docs/en/adjust.md#preset-suggestions))
- **RAW sharpness:** capture sharpening brings back detail comparable to the camera's JPEG. ([Sharpening and noise](docs/en/sharpen-denoise.md))
- **Local AI:** preset suggestions, noise reduction, masks and skin retouch run downloaded models on your computer. Photos are never sent elsewhere. ([AI models and sources](docs/en/ai-models.md))

## Guide

| Document | Contents |
|---|---|
| [Guide home](docs/en/index.md) | List of all pages |
| [Getting started](docs/en/getting-started.md) | Running, first conversion, layout, controls, the Help window, shortcuts |
| [Adjustments](docs/en/adjust.md) | Presets and fine adjustments, preset suggestions and making presets, LUT, masks, skin retouch, frame |
| [Sharpening and noise](docs/en/sharpen-denoise.md) | Capture sharpening, sharpened-area view, comparing with the camera JPEG, noise reduction |
| [Export](docs/en/export.md) | Output folder, export selected/all, format (HEIF/JPEG), quality and the 16 MB rule, output files |
| [Files and the log](docs/en/files.md) | Where files go, the log, good to know |
| [Command line](docs/en/cli.md) | Folder conversion and all options |
| [AI models and sources](docs/en/ai-models.md) | Models, sources, licences and downloads |
| [Build from source](BUILD.md) | Development setup and build instructions (Korean) |
| [Architecture](ARCHITECTURE.md) | How the code is divided and how one photo is processed, with diagrams (Korean) |
| [Third-party notices](THIRD-PARTY.md) | Open-source components included in the release |

Most-used shortcuts ([full table](docs/en/getting-started.md#shortcuts)):

| Key | Action |
|---|---|
| `F1` | Open help |
| `↑ / ↓` | Previous / next photo |
| `Ctrl+A` | Select all photos |
| `Wheel` / `Double-click` | Zoom the preview / fit to window ↔ 100% |
| `F12` | Save the window as an image |

## Licence

Amsil is licensed under GPL-3.0-or-later. See [LICENSE](LICENSE). The bundled Nanum Gothic ([license](assets/fonts/OFL.txt)) and Noto Sans CJK KR ([license](assets/fonts/OFL-NotoSansCJK.txt)) fonts are under the SIL Open Font License.
