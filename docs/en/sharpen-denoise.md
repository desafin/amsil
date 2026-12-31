# Sharpening and noise

[한국어](../ko/sharpen-denoise.md)

## Capture sharpening

A RAW file is softer than the camera's JPEG to begin with. The lens and the filter in front of the sensor (the low-pass filter that prevents moiré) spread the light a little, and the camera undoes that with sharpening when it makes its JPEG. Amsil does the same when it reads the RAW. It is RawTherapee's Capture Sharpening, ported: it undoes the blur in the luminance (Richardson–Lucy deconvolution) and blends it in only where there are clear edges. Flat areas such as sky and walls, and the surroundings of blown-out highlights, are left alone.

- It is on for every photo by default. The defaults (20 iterations, contrast threshold 0.4) were chosen by comparing five photos with the camera's JPEGs: after compression at quality 55, detail is about the same as in the camera's JPEG (about 0.7× with it off), and files grow by about 10%.
- Change it in the **Capture sharpening** group on the right. It applies to all selected photos.
  - **Iterations** (1–100): more iterations undo more of the blur.
  - **[More settings]**: radius (the size of the blur to undo, worked out from the photo by default), contrast threshold (higher sharpens only clear edges; on auto it is worked out from the photo, which comes out about 1.3× stronger than the camera's JPEG and makes files bigger), corner radius (adds to the radius towards the corners, for lenses that are softer there), and stop when it overshoots.
- [Reset adjustments] leaves capture sharpening alone.
- Projects made with a version that did not have this feature open with capture sharpening on. Exported again, they come out sharper and a little larger.

## Show sharpened area

Shows where capture sharpening applies, as a [Red overlay] on the photo or as a [Black-and-white map] (white is sharpened). The frame is left out while you look.

## Comparing with the camera JPEG

Judge sharpness at 100% zoom (double-click the preview to switch between fit-to-window and 100%). Turn on [Compare] above the preview and choose [Camera JPEG] for the before pane to see the camera's JPEG with the same name alongside. Zoom or pan one side and the other follows. The rest of the comparison controls are in [Before and after](adjust.md#before-and-after).

## Noise reduction

Set the level and click **[Apply]** to store it on the selected photos.

- Removes almost all the noise from high-ISO photos. In exchange, fine detail gets a little softer, so for low-ISO photos with little noise it is better to turn it off or lower the level.
- If you see `GPU` at the top, it is running on the GPU. If you see `CPU (slow)`, click it to see how to fix that.

[← Guide](index.md)
