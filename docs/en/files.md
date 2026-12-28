# Files and the log

[한국어](../ko/files.md)

## Where files go

| What | Where |
|---|---|
| Project | A single `name.amsil` file, wherever you put it |
| Settings (language, light/dark mode, recent projects) | `~/.config/amsil/config.toml` |
| Your own presets | `~/.config/amsil/presets/*.toml` |
| AI models | `~/.local/share/amsil/models/` (change it with `AMSIL_MODELS`) |
| Log | `~/.local/state/amsil/log.txt` |
| Saved previews | `~/.cache/amsil/previews/` (one small picture per photo; safe to delete) |
| Installed program (`install.sh`) | `~/.local/lib/amsil/`, the command `~/.local/bin/amsil`, menu entry `~/.local/share/applications/amsil.desktop`, icons in `~/.local/share/icons/hicolor/` |
| Screenshots (F12) | A `screenshots` folder next to the project file (`스크린샷` in the Korean interface). With no project open, it is made in `~/.config/amsil/` |

## Saved previews

Opening a photo means reading and developing the RAW, which takes a few seconds. Meanwhile a picture is shown instead of an empty pane.

- A photo you have opened before, with the same edits as then, shows its saved preview at once.
- A photo opened for the first time, or one whose edits have changed, first shows a quick half-size picture. Masks, skin retouch, noise reduction and capture sharpening are not in that picture.
- Either way it is replaced by the real preview as soon as that is ready.

A saved preview is a small picture (1,600 pixels on its long side). They are kept in `~/.cache/amsil/previews/`, one per photo, not in your photo folders. When the folder passes 1 GB, the oldest are removed the next time the program starts. Deleting the whole folder is harmless (they are made again when you open the photos). They are reduced copies of your photos, which is worth knowing if you share the computer.

## The log

So that you can find out what went wrong when something does, Amsil records what happens in one file. Click **[Open log]** in the window to open it. The command line writes to the same file. The log is always in English, whatever language the interface is in, so it is easy to share and to search for an error message.

```
2026-11-18 15:19:49 [info] Amsil 0.2.0 started: photos out
2026-11-18 15:19:50 [info] Export started: 3 photos (3 at a time, quality 55)
2026-11-18 15:19:52 [error] Failed: photos/broken.ARW: Unsupported or damaged RAW file (…)
2026-11-18 15:19:58 [info] Export finished: done 2, skipped 0, failed 1 (8.1 s)
```

- Once it is over 1 MB, the next start moves it to `log.old.txt` and begins a new one.
- It contains the paths of your photo files. Look through it before you send it to anyone.

## Good to know

- Tested only with ARW files from a Sony DSLR-A900. RAW reading is done by rawler, so other Bayer-sensor cameras that rawler supports can be read as well, but they have not been tested. Colours are tuned to match the A900's in-camera JPEGs.
- Linux only.
- If you have never picked a language, the interface follows the system language (Korean for a Korean locale, English otherwise).

[← Guide](index.md)
