# Getting started

[한국어](../ko/getting-started.md)

## Running the release bundle

Download the bundle from the [releases page](https://github.com/desafin/amsil/releases), extract it, and run it. For Linux it is `amsil-<version>-linux-x86_64.tar.gz`; for Windows, `amsil-<version>-windows-x86_64.zip` ([Windows](#windows) is covered below).

```sh
tar xf amsil-*-linux-x86_64.tar.gz
cd amsil-*-linux-x86_64
./fetch-models.sh   # optional: download AI models (about 420 MB)
./amsil             # run it from here
./install.sh        # or install it
./amsil
```

`./fetch-models.sh` downloads the AI models used by preset suggestions, noise reduction, masks and skin retouch. Basic processing and export work without them. The models and their sources are listed in [AI models and sources](ai-models.md).

### Installing

You can run Amsil straight from the unpacked folder, but `./install.sh` puts it in the application menu with its icon and gives you an `amsil` command in the terminal. It installs for the current user only and needs no administrator rights.

| What | Where |
|---|---|
| The program and its libraries | `~/.local/lib/amsil/` |
| The `amsil` command (a link to the program) | `~/.local/bin/amsil` |
| Application menu entry and icon | `~/.local/share/applications/amsil.desktop`, `~/.local/share/icons/hicolor/` |

- To update, run `./install.sh` from the new version's bundle. Once installed, the unpacked folder can be deleted.
- To remove it, run `./uninstall.sh`. Your projects, settings, presets, AI models and log are kept.
- `--prefix DIR` installs somewhere else; `--dry-run` only shows what would happen.
- If `~/.local/bin` is not in your `PATH`, start Amsil from the menu or run `~/.local/bin/amsil`.

For the 64-bit Linux bundle, Ubuntu 24.04 or a similarly recent distribution is recommended.

### Windows

1. Extract `amsil-<version>-windows-x86_64.zip` (right-click → Extract All). The folder can live anywhere.
2. Optional: double-click `fetch-models.cmd` in the folder to download the AI models (about 420 MB).
3. Double-click `amsil.exe`.

- There is no installer. The extracted folder is the program, so make a shortcut to `amsil.exe` if you like; to remove Amsil, delete the folder. Where the settings and AI models are kept is listed in [Where files go](files.md#where-files-go).
- The first run may show a "Windows protected your PC" window, because the program is not signed. Choose [More info] → [Run anyway].
- The `.dll` files next to `amsil.exe` are libraries the program uses. Keep them together.
- From Command Prompt or PowerShell, `amsil.exe` with arguments works as the [command-line tool](cli.md).
- For 64-bit Windows; checked on Windows 11. macOS is not supported.

## First conversion

1. Start Amsil and create a project file (`name.amsil`) with **[New project]**.
2. Pick a folder of RAW files with **[Import folder]**. The photo list appears on the left.
3. Click a photo to preview it in the middle. On the right, click a **preset**.
4. At the bottom, set the **[Output folder…]** and the format (HEIF or JPEG), and click **[Export all]**.

That's all. Use the other features when you need them. Edits are saved to the project file as you make them, so there is nothing to save by hand.

## Layout

![The Amsil workspace: photo list on the left, preview in the middle, presets and adjustment panels on the right](../../assets/screenshots/workspace.en.jpg)

| Area | Contents |
|---|---|
| Top bar | Project name, [Import folder], [Screenshot], [Close project], AI backend (`GPU`) and [AI info], [Help], [Open log], light/dark mode, language |
| Left | The imported photos. Next to each name is the kind of photo it is (landscape, food, and so on) |
| Middle | Preview of the selected photo. Edits show up immediately. Turn on [Compare] above it to see the unedited photo alongside ([Before and after](adjust.md#before-and-after)) |
| Right | Presets, masks, skin retouch, frame, capture sharpening, noise reduction |
| Bottom bar | Output folder, format (HEIF/JPEG), quality, [Export selected], [Export all] |
| Very bottom | Notices, and during export the resource use, progress bar and time left |

When the window is narrow, the buttons in the top and bottom bars wrap onto the next line. When it is tall, the right panel moves below the preview.

## Controls

| To | Do this |
|---|---|
| Select several photos | Hold Ctrl or Shift and click a photo to add it to the selection. Ctrl+A selects all |
| See before and after side by side | [Compare] above the preview. Zoom or pan one side and the other follows. Choose the split with [Auto], [Side by side] or [Top and bottom], and what the before pane shows with [Unedited RAW] or [Camera JPEG]. More in [Before and after](adjust.md#before-and-after) |
| Save the window as an image | [Screenshot] or F12 (saved in a `screenshots` folder next to the project file) |
| Change the language or light/dark mode | [한국어] [English] and [Light] [Dark] at the top |

Edits apply to **all selected photos**. Masks are the exception: they apply only to the photo you are looking at.

Keyboard and mouse controls are collected in the [Shortcuts](#shortcuts) table below.

## The Help window

Both the start screen and the workspace have a **[Help]** button in the top bar. Click it or press F1 to open the "Help" window. It shows the steps of the first conversion, the shortcut table, and a link to the online guide.

When there are no recent projects, the start screen shows a line suggesting you open Help.

## Shortcuts

| Key | Action |
|---|---|
| `F1` | Open help |
| `F12` | Save the window as an image (`screenshots` folder next to the project file) |
| `↑ / ↓` | Previous / next photo |
| `Ctrl+A` | Select all photos |
| `Ctrl/Shift+click` | Add a photo to the selection |
| `Wheel` | Zoom the preview (around the cursor, up to 400%) |
| `Drag` | Pan the preview |
| `Double-click` | Fit to window ↔ 100% |
| `Right-click` | Exclude an area while making a mask |

[← Guide](index.md)
