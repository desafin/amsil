# Export

[한국어](../ko/export.md)

## Output folder

Choose where the results go with **[Output folder…]** in the bottom bar. If you export without one, you are told to choose an output folder first. The folder is stored in the project file.

Inside the output folder, each imported folder gets a folder of the same name, and the subfolder structure inside it is recreated. If you imported two or more folders with the same name, the second and later ones get a number such as `-2` or `-3` after the name.

## Export selected and export all

- **[Export selected]** exports only the photos selected in the list on the left; **[Export all]** exports every photo in the project.
- If some photos already have output files, Amsil asks first. **[Skip]** only makes the missing ones; **[Overwrite]** makes them all again.
- During export, the progress bar and time left appear at the very bottom, and the window title shows the progress too. **[Cancel]** stops it.
- When it finishes, it shows how many were done, skipped and failed, and why each failed file failed.

## Format

Pick **[HEIF]** or **[JPEG]** next to **Format** on the bottom bar. The choice is saved in the project file.

| Format | Use it for | Notes |
|---|---|---|
| HEIF (default) | Keeping, viewing on devices that open HEIF | Small files, 10-bit |
| JPEG | Uploading to the web and chat programs (Discord and the like) | Shown everywhere. About twice the size of HEIF at similar quality, and 8-bit |

Web browsers and chat programs such as Discord cannot show a preview of a HEIF; they treat it as a file to download. Export photos for those places as JPEG.

Each format remembers its own quality. The two use different scales: HEIF 55 and JPEG 90 look about the same.

## Quality (HEIF)

The default of 55 is recommended; it looks about as good as JPEG at 90. Here are the file sizes for two 24-megapixel photos (the camera's own JPEGs were 8.1 MB and 7.4 MB). They were measured before capture sharpening was added; the default capture sharpening makes files about 10% larger.

| Quality | Clean photo | Noisy photo |
|---|---|---|
| 55 | 3.6 MB | 7.1 MB |
| 65 | 6.8 MB | 11.1 MB |
| 75 | 10.6 MB | 15.1 MB |
| 85 | 13.7 MB | Over 16 MB, lowered to 75 |
| 95–100 | 15.6 MB | Lowered to 70–75 |

- 95 and above all give the same result.

## Quality (JPEG)

The default of 90 is recommended; it looks about as good as HEIF at 55. Here are the file sizes for two 24-megapixel photos (the same photos as HEIF at 55 were 3.2 MB and 5.8 MB).

| Quality | Clean photo | Detailed photo |
|---|---|---|
| 70 | 3.0 MB | 5.8 MB |
| 80 | 3.8 MB | 7.4 MB |
| 85 | 4.5 MB | 8.7 MB |
| 90 | 5.9 MB | 11.0 MB |
| 95 | 9.2 MB | 16.5 MB |
| 100 | 22.5 MB | 36.9 MB |

- Lower the quality if the place you upload to limits file size. At 80 files are about two thirds the size at 90.
- The 16 MB rule does not apply to JPEG. Files are saved at the quality you picked.

## The 16 MB rule (HEIF)

Some viewers (those based on libde265) cannot open a file whose image data is over 16 MB. So when it is over, Amsil encodes the photo again at a quality 10 lower, and tells you it did. Each step down is one more encode, so it takes that much longer.

## Output files

- HEIF: HEVC 4:2:0 10-bit, sRGB. The extension is `.heic`.
- JPEG: 4:4:4 8-bit, sRGB. The extension is `.jpg`.
- Shooting info (EXIF) is carried over, and photos taken in portrait orientation are saved upright.

[← Guide](index.md)
