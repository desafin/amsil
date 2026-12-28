//! Encodes an sRGB image to 8-bit JPEG (4:4:4), for places that cannot show HEIF.

use crate::{Image, Result};
use image::ImageEncoder;
use image::codecs::jpeg::JpegEncoder;

/// The largest EXIF block one JPEG segment can hold: 65535 minus the two length bytes and the
/// six-byte `Exif\0\0` marker.
const MAX_EXIF: usize = 65_527;

/// Whether the EXIF block fits in a JPEG. One that doesn't must be left out.
pub fn exif_fits(exif: &[u8]) -> bool {
    exif.len() <= MAX_EXIF
}

/// `img` holds sRGB-gamma-encoded values in 0..1. `exif` is an EXIF block starting with a TIFF
/// header, and must fit (`exif_fits`).
pub fn encode(img: &Image, quality: u8, exif: Option<&[u8]>) -> Result<Vec<u8>> {
    let (w, h) = (img.width, img.height);
    let mut pixels = vec![0u8; w * h * 3];
    for (i, pixel) in pixels.chunks_exact_mut(3).enumerate() {
        for (c, value) in pixel.iter_mut().enumerate() {
            *value = (img.planes[c][i].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
    }
    // No color profile is written: a JPEG without one is read as sRGB.
    let mut bytes = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut bytes, quality);
    if let Some(exif) = exif {
        encoder.set_exif_metadata(exif.to_vec())?;
    }
    encoder.write_image(&pixels, w as u32, h as u32, image::ExtendedColorType::Rgb8)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::ImageDecoder;

    fn gradient(w: usize, h: usize) -> Image {
        let mut planes = [vec![0f32; w * h], vec![0f32; w * h], vec![0f32; w * h]];
        for y in 0..h {
            for x in 0..w {
                planes[0][y * w + x] = x as f32 / (w - 1) as f32;
                planes[1][y * w + x] = y as f32 / (h - 1) as f32;
                planes[2][y * w + x] = 0.5;
            }
        }
        Image {
            width: w,
            height: h,
            planes,
        }
    }

    #[test]
    fn encodes_a_jpeg_with_exif_that_decodes_back() {
        let (w, h) = (256, 192);
        let img = gradient(w, h);
        // Minimal EXIF: TIFF header + an IFD with zero entries
        let exif = b"II*\0\x08\0\0\0\0\0\0\0\0\0";

        let bytes = encode(&img, 90, Some(exif)).unwrap();

        assert!(bytes.starts_with(&[0xFF, 0xD8]), "starts as a JPEG");
        let mut decoder =
            image::codecs::jpeg::JpegDecoder::new(std::io::Cursor::new(&bytes)).unwrap();
        assert_eq!(decoder.dimensions(), (w as u32, h as u32));
        assert_eq!(decoder.exif_metadata().unwrap().as_deref(), Some(&exif[..]));
        let mut back = vec![0u8; decoder.total_bytes() as usize];
        decoder.read_image(&mut back).unwrap();
        let mut sq_err = 0f64;
        for i in 0..w * h {
            for c in 0..3 {
                let got = back[i * 3 + c] as f64 / 255.0;
                sq_err += (got - img.planes[c][i] as f64).powi(2);
            }
        }
        let psnr = -10.0 * (sq_err / (w * h * 3) as f64).log10();
        assert!(psnr > 35.0, "PSNR {psnr:.1} dB");
    }

    #[test]
    fn higher_quality_gives_a_larger_file() {
        let img = gradient(256, 192);
        let low = encode(&img, 50, None).unwrap();
        let high = encode(&img, 95, None).unwrap();
        assert!(low.len() < high.len(), "{} >= {}", low.len(), high.len());
    }

    #[test]
    fn an_exif_block_too_big_for_one_segment_does_not_fit() {
        assert!(exif_fits(&vec![0; MAX_EXIF]));
        assert!(!exif_fits(&vec![0; MAX_EXIF + 1]));
    }
}
