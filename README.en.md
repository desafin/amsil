<img src="assets/icon/amsil-128.png" width="96" alt="Amsil icon: a print under a red darkroom safelight">

# Amsil (암실)

[한국어](README.md) | **English**

A photo developer for Linux and Windows that batch-processes camera RAW files and exports compact 10-bit HEIF (HEVC), or JPEG that opens everywhere. You edit with the photo before and after side by side.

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
3. Select a photo and apply a preset in the right panel. Turn on **[Compare]** above the preview to see it next to the unedited photo. ([More](docs/en/adjust.md#presets-and-fine-adjustments))
4. Choose an **[Output folder…]** and the format (HEIF or JPEG), and click **[Export all]**. ([More](docs/en/export.md#output-folder))

Originals are never changed; edits are saved to the project file as you make them.

## Features

### Before and after

Turn on **[Compare]** above the preview to see the photo before and after editing next to each other. Edits show up in the "After" pane as you make them, so you can see how much each change does. ([Before and after](docs/en/adjust.md#before-and-after))

![The workspace with Compare on: the photo before editing in the left pane, after editing in the right pane](assets/screenshots/compare.en.jpg)

- **Zoom and pan together:** zoom or pan one side and the other shows the same spot, so you can compare fine detail at 100%.
- **Split direction:** choose [Side by side] or [Top and bottom], or leave it on [Auto], which picks whichever shows the photo larger.
- **Compare with the camera JPEG:** the before pane can show the JPEG the camera saved alongside instead of the unedited RAW, to compare your result with the camera's. ([Comparing with the camera JPEG](docs/en/sharpen-denoise.md#comparing-with-the-camera-jpeg))

### Adjustments

- **Presets:** one click applies a preset, and Strength sets how strong it is. Amsil recognises the kind of photo (food, portrait, landscape, night) and suggests the matching preset, and you can add presets of your own. ([Presets](docs/en/adjust.md#presets-and-fine-adjustments), [Preset suggestions](docs/en/adjust.md#preset-suggestions), [Making your own preset](docs/en/adjust.md#making-your-own-preset))
- **Fine adjustments:** exposure, contrast, highlights, shadows, temperature, saturation, vignette, monochrome and more, plus saturation and luminance per colour. ([Fine adjustments](docs/en/adjust.md#presets-and-fine-adjustments))
- **Masks:** click the sky or a building in the photo and that object is selected, so you can adjust just that part. ([Masks](docs/en/adjust.md#masks))
- **Skin retouch (experimental):** finds the skin in portraits and evens out blotches and uneven tone only. ([Skin retouch](docs/en/adjust.md#skin-retouch-experimental))
- **LUT:** load a 3D LUT (`.cube`) to apply after the adjustments. ([LUT](docs/en/adjust.md#lut))
- **Frame:** adds a margin around the photo with the camera and shot details (focal length, aperture, shutter speed, ISO, date). There are 1:1, 4:5 and 9:16 ratios for social media too. ([Frame](docs/en/adjust.md#frame))
- **RAW sharpness:** capture sharpening brings back detail comparable to the camera's JPEG. ([Capture sharpening](docs/en/sharpen-denoise.md#capture-sharpening))
- **Noise reduction:** an AI model removes the noise from high-ISO photos. ([Noise reduction](docs/en/sharpen-denoise.md#noise-reduction))

Edits apply to all selected photos at once. Masks are the exception: they apply only to the photo you are looking at.

### Export

- **Compact output:** in one test, 309 24-megapixel photos (11 GB of RAW) exported to about 840 MB of HEIF. ([Quality](docs/en/export.md#quality-heif))
- **JPEG export:** photos for the web or for places such as Discord, which cannot preview HEIF, can be exported as JPEG. ([Format](docs/en/export.md#format))
- **Batch processing:** uses CPU cores and adjusts the number of simultaneous jobs to available memory. ([Export](docs/en/export.md#export-selected-and-export-all))
- **Command line:** converts whole folders without opening the window. Presets, LUT, frame and noise reduction are available as options. ([Command line](docs/en/cli.md))

### Everything else

- **Local AI:** preset suggestions, noise reduction, masks and skin retouch run downloaded models on your computer. Photos are never sent elsewhere. ([AI models and sources](docs/en/ai-models.md))
- **Fast previews:** a photo you have opened before shows its saved preview at once, and a new one shows a quickly made picture first. ([Saved previews](docs/en/files.md#saved-previews))
- **Display:** Korean or English, light or dark mode. ([Controls](docs/en/getting-started.md#controls))

## Guide

| Document | Contents |
|---|---|
| [Guide home](docs/en/index.md) | List of all pages |
| [Getting started](docs/en/getting-started.md) | Running, first conversion, layout, controls, the Help window, shortcuts |
| [Adjustments](docs/en/adjust.md) | Presets and fine adjustments, before and after, preset suggestions and making presets, LUT, masks, skin retouch, frame |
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
