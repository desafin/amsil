# Adjustments

[한국어](../ko/adjust.md)

Edits apply to **all selected photos**. Masks are the exception: they apply only to the photo you are looking at.

## Presets and fine adjustments

- Clicking a preset applies it right away. **Strength** sets how strong it is (0–150%).
- Open **[Details]** to set exposure, contrast, highlights, shadows, temperature, tint, saturation, vibrance, clarity, sharpen, vignette and monochrome by hand. **[By colour]** has saturation and luminance for eight colours, from red to magenta.
- **[Reset adjustments]** clears the preset, fine adjustments, LUT and skin retouch. Noise reduction, the frame, masks and capture sharpening stay.

## Before and after

Turn on **[Compare]** above the preview to see the photo before and after editing next to each other. Edits show up in the "After" pane right away, so you can see how much each change does while you make it.

![The workspace with Compare on: the photo before editing in the left pane, after editing in the right pane](../../assets/screenshots/compare.en.jpg)

- **Zoom and pan move together.** Zoom or pan one side and the other shows the same spot at the same zoom. To compare fine detail, double-click the preview to go to 100%.
- **Split direction:** [Auto] splits side by side or top and bottom, whichever shows the photo larger. [Side by side] and [Top and bottom] set it by hand. The before pane is on the left or on top.
- **What the before pane shows:**
  - [Unedited RAW]: the RAW with no adjustments at all. Capture sharpening and noise reduction are left out too, so what those two do also shows here.
  - [Camera JPEG]: the JPEG with the same name in the same folder (the one the camera saved alongside when shooting RAW+JPEG). Use it to compare colour and sharpness with what the camera made ([Comparing with the camera JPEG](sharpen-denoise.md#comparing-with-the-camera-jpeg)). It cannot be chosen for a photo that has no JPEG; the unedited RAW is shown instead.
- You can move to other photos with Compare on. The split direction and the choice for the before pane are remembered, also the next time you start the program.
- While comparing, the frame is left out of the preview (so both panes are the same size). It is still included on export.

## Preset suggestions

When you import photos, each one is classified as food, portrait, landscape, night, architecture or other. Only when the confidence is 60% or more is the kind written next to the photo's name, and the matching preset button gets a ★. **[Apply recommended presets]** gives each selected photo its matching preset in one go. Architecture and other have no matching preset, so nothing is suggested for them. A suggestion is only a suggestion: after applying it you can still change or remove it.

## Making your own preset

A preset is a single TOML file. Put it in `~/.config/amsil/presets/` (`%APPDATA%\amsil\presets\` on Windows) and it appears after the built-in presets.

```toml
name = "Warm afternoon"
category = "landscape"   # suggested for this kind of photo (optional)

[params]
temp = 0.2          # temperature: + is warmer
contrast = 0.1
vibrance = 0.2

[params.hsl]
orange = { sat = 0.1 }
```

`name` is shown in both languages. To show a different name in the English interface, add `name_en`; `name` then becomes the Korean name.

Available keys: `exposure` (EV), `contrast`, `highlights`, `shadows`, `temp`, `tint`, `saturation`, `vibrance`, `clarity`, `sharpen`, `vignette` (-1 to 1), `mono` (0 to 1), and under `hsl`, `sat` and `lum` for each colour band (`red`, `orange`, `yellow`, `green`, `aqua`, `blue`, `purple`, `magenta`). For all of them, 0 means "no change". The built-in presets are in [`presets/`](../../presets) in the repository.

## LUT

Pick a 3D LUT (`.cube`) file with **[Load LUT…]** and it is applied after the other adjustments. **LUT strength** sets how much it blends with the unLUTed image.

- It is applied to the finished sRGB image, so "look" LUTs made for sRGB (Rec.709) displays are the right kind. Conversion LUTs for log footage (S-Log → Rec.709 and the like) are not.
- The project file stores only the LUT file's location. If you move or delete the file, photos that use that LUT are marked as failed on export.
- 1D LUTs are not supported.

## Masks

Adjust part of a photo on its own.

1. Click **[New mask]**.
2. Click what you want to select in the photo (the sky, a building, a person, …). The object is selected and shown in red.
3. Right-click areas you want to leave out. **[Undo point]** removes the last click.
4. Set the exposure, contrast, temperature, tint and saturation for just the selected area. Turn on **[Invert]** to adjust everything outside it instead.

- A photo can have several masks.
- The first click on each photo takes about a second. After that it responds immediately.
- While you are editing a mask, and while [Compare] is on, the frame is left out of the preview (so your clicks land in the right place and both halves are the same size). It is still included on export.

## Skin retouch (experimental)

Raise the amount and Amsil finds the skin (face and body) in portraits by itself, and reduces blotches and uneven tone within it.

- It does not redraw faces or change their shape. Fine texture (pores, fine hair) and broad shading stay; only the blotches in between are reduced. Clear outlines such as eyes, lips and hair are left alone.
- Works best on close-up portraits. It may miss with people far away, or with things like light-coloured wigs.

## Frame

Adds a margin around the photo and writes the shooting info in two lines below it.

```
Sony DSLR-A900
70mm  f/11  1/200s  ISO 200  ·  2026.11.10
```

| Layout | What it does |
|---|---|
| Bottom band | Adds only a band below the photo |
| Border | A thin border at the top and sides, and a wider margin at the bottom for the text |
| 1:1, 4:5, 9:16 | Adds a border, then pads it out to that ratio (so social media does not crop it) |

- Choose white or black.
- Values the photo does not record (such as the lens name) are left out.
- Padding to a ratio makes the image bigger (a landscape photo padded to 9:16 has nearly three times the pixels), and it takes that much more memory.

[← Guide](index.md)
