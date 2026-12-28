//! Previews kept on disk, so a photo seen before shows at once while it is being read again.
//!
//! One file per photo under the cache folder. A file is used only if the photo file and everything
//! that decides how the preview looks are the same as when it was saved.

use crate::Result;
use crate::preview::Pixels;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// Long side of a saved preview (pixels).
const SIDE: usize = 1600;
/// JPEG quality of a saved preview.
const QUALITY: u8 = 85;
/// Start of every cache file. Change it when the layout of the file changes.
const MAGIC: &[u8; 8] = b"AMSILPV1";
/// When the folder grows past this, the oldest files are removed.
pub const MAX_BYTES: u64 = 1 << 30;

/// Folder of the saved previews.
pub fn dir() -> PathBuf {
    dir_from(|key| std::env::var_os(key))
}

fn dir_from(var: impl Fn(&str) -> Option<OsString>) -> PathBuf {
    let cache = var("XDG_CACHE_HOME")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| var("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .unwrap_or_default();
    cache.join("amsil/previews")
}

/// Where one photo's preview is kept, and what it must have been made from.
pub struct Key {
    file: PathBuf,
    stamp: u64,
}

/// FNV-1a. The same on every machine and in every version, unlike the standard hasher.
fn hash(parts: &[&[u8]]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for part in parts {
        // The length keeps ("ab", "c") apart from ("a", "bc").
        for byte in (part.len() as u64).to_le_bytes().iter().chain(*part) {
            hash = (hash ^ *byte as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    hash
}

/// Size and modification time of a file, as bytes to hash. None if it cannot be read.
fn file_state(path: &Path) -> Option<Vec<u8>> {
    let meta = std::fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    let mut state = meta.len().to_le_bytes().to_vec();
    state.extend(modified.as_nanos().to_le_bytes());
    Some(state)
}

/// The key of `photo`'s preview in the cache folder `dir`. `look` describes everything that decides
/// how the preview looks (the edits); `files` are other files it is made from (a LUT). None if the
/// photo file cannot be examined.
pub fn key(dir: &Path, photo: &Path, look: &str, files: &[&Path]) -> Option<Key> {
    let name = hash(&[photo.as_os_str().as_encoded_bytes()]);
    let mut states = vec![file_state(photo)?];
    states.extend(
        files
            .iter()
            .map(|file| file_state(file).unwrap_or_default()),
    );
    let mut parts: Vec<&[u8]> = vec![env!("CARGO_PKG_VERSION").as_bytes(), look.as_bytes()];
    parts.extend(states.iter().map(|state| state.as_slice()));
    Some(Key {
        file: dir.join(format!("{name:016x}.preview")),
        stamp: hash(&parts),
    })
}

/// The saved preview, if there is one and it was made from the same photo and edits.
pub fn load(key: &Key) -> Option<Pixels> {
    let bytes = std::fs::read(&key.file).ok()?;
    let jpeg = bytes.strip_prefix(MAGIC)?;
    let (stamp, jpeg) = jpeg.split_at_checked(8)?;
    if stamp != key.stamp.to_le_bytes() {
        return None;
    }
    let image = image::load_from_memory_with_format(jpeg, image::ImageFormat::Jpeg).ok()?;
    let rgba = image.into_rgba8();
    Some(Pixels {
        width: rgba.width() as usize,
        height: rgba.height() as usize,
        rgba: rgba.into_raw(),
    })
}

/// Saves the preview (scaled down), replacing the photo's earlier one.
pub fn store(key: &Key, pixels: &Pixels) -> Result<()> {
    let small = pixels.fit_within(SIDE);
    let pixels = small.as_ref().unwrap_or(pixels);
    let rgb: Vec<u8> = pixels
        .rgba
        .chunks_exact(4)
        .flat_map(|pixel| [pixel[0], pixel[1], pixel[2]])
        .collect();
    let mut bytes = MAGIC.to_vec();
    bytes.extend(key.stamp.to_le_bytes());
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, QUALITY).encode(
        &rgb,
        pixels.width as u32,
        pixels.height as u32,
        image::ExtendedColorType::Rgb8,
    )?;
    if let Some(dir) = key.file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // Write under another name, then rename: a reader never sees a half-written file. The name is
    // unique so two writers do not share it.
    static SERIAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let serial = SERIAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = key
        .file
        .with_extension(format!("{}-{serial}.tmp", std::process::id()));
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, &key.file)?;
    Ok(())
}

/// Removes the oldest saved previews until the folder holds at most 80% of `max_bytes`. Does
/// nothing while it is within `max_bytes`. Leftover temporary files are removed too.
pub fn prune(dir: &Path, max_bytes: u64) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut files = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else { continue };
        match path.extension().and_then(|ext| ext.to_str()) {
            Some("preview") => {
                files.push((meta.modified().unwrap_or(UNIX_EPOCH), meta.len(), path))
            }
            Some("tmp") => drop(std::fs::remove_file(&path)),
            _ => {}
        }
    }
    let mut total: u64 = files.iter().map(|(_, len, _)| len).sum();
    if total <= max_bytes {
        return;
    }
    files.sort();
    for (_, len, path) in files {
        if total <= max_bytes / 10 * 8 {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            total -= len;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("amsil-test-cache-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn picture(width: usize, height: usize) -> Pixels {
        let mut rgba = Vec::with_capacity(width * height * 4);
        for y in 0..height {
            for x in 0..width {
                rgba.extend([(x * 255 / width) as u8, (y * 255 / height) as u8, 90, 255]);
            }
        }
        Pixels {
            width,
            height,
            rgba,
        }
    }

    #[test]
    fn a_saved_preview_comes_back_for_the_same_photo_and_edits() {
        let dir = temp("round-trip");
        let photo = dir.join("a.ARW");
        std::fs::write(&photo, b"raw").unwrap();
        let cache = dir.join("cache");
        let key = key(&cache, &photo, "look 1", &[]).unwrap();
        assert!(load(&key).is_none(), "nothing saved yet");

        store(&key, &picture(320, 200)).unwrap();
        let back = load(&key).unwrap();
        assert_eq!((back.width, back.height), (320, 200));
        // JPEG is lossy: the colors come back close, not equal.
        let original = picture(320, 200);
        let worst = back
            .rgba
            .iter()
            .zip(&original.rgba)
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap();
        assert!(worst < 24, "worst difference {worst}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_saved_preview_is_not_used_after_the_edits_the_photo_or_a_lut_change() {
        let dir = temp("stale");
        let (photo, lut) = (dir.join("a.ARW"), dir.join("film.cube"));
        std::fs::write(&photo, b"raw").unwrap();
        std::fs::write(&lut, b"lut").unwrap();
        let cache = dir.join("cache");
        let saved = key(&cache, &photo, "look 1", &[&lut]).unwrap();
        store(&saved, &picture(64, 48)).unwrap();
        assert!(load(&key(&cache, &photo, "look 1", &[&lut]).unwrap()).is_some());

        assert!(
            load(&key(&cache, &photo, "look 2", &[&lut]).unwrap()).is_none(),
            "other edits"
        );
        std::fs::write(&lut, b"another lut").unwrap();
        assert!(
            load(&key(&cache, &photo, "look 1", &[&lut]).unwrap()).is_none(),
            "the LUT file changed"
        );
        std::fs::write(&lut, b"lut").unwrap();
        std::fs::write(&photo, b"another raw").unwrap();
        assert!(
            load(&key(&cache, &photo, "look 1", &[&lut]).unwrap()).is_none(),
            "the photo file changed"
        );
        assert!(key(&cache, &dir.join("missing.ARW"), "look 1", &[]).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn each_photo_keeps_one_file_and_a_large_preview_is_saved_smaller() {
        let dir = temp("one-file");
        let cache = dir.join("cache");
        for name in ["a.ARW", "b.ARW"] {
            let photo = dir.join(name);
            std::fs::write(&photo, name).unwrap();
            for look in ["look 1", "look 2", "look 3"] {
                store(
                    &key(&cache, &photo, look, &[]).unwrap(),
                    &picture(2400, 1500),
                )
                .unwrap();
            }
            let back = load(&key(&cache, &photo, "look 3", &[]).unwrap()).unwrap();
            assert_eq!((back.width, back.height), (1600, 1000));
        }
        assert_eq!(std::fs::read_dir(&cache).unwrap().count(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_damaged_file_is_ignored() {
        let dir = temp("damaged");
        let photo = dir.join("a.ARW");
        std::fs::write(&photo, b"raw").unwrap();
        let key = key(&dir.join("cache"), &photo, "look", &[]).unwrap();
        store(&key, &picture(64, 48)).unwrap();
        let bytes = std::fs::read(&key.file).unwrap();
        for broken in [&bytes[..4], &bytes[..20], b"something else entirely"] {
            std::fs::write(&key.file, broken).unwrap();
            assert!(load(&key).is_none());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn pruning_removes_the_oldest_files_once_the_folder_is_too_large() {
        let dir = temp("prune");
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        for (index, name) in ["1", "2", "3", "4"].iter().enumerate() {
            let path = dir.join(format!("{name}.preview"));
            std::fs::write(&path, vec![0u8; 1000]).unwrap();
            let file = std::fs::File::options().write(true).open(&path).unwrap();
            file.set_modified(old + std::time::Duration::from_secs(index as u64 * 60))
                .unwrap();
        }
        std::fs::write(dir.join("left.tmp"), b"x").unwrap();
        let names = |dir: &Path| {
            let mut names: Vec<String> = std::fs::read_dir(dir)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            names
        };

        prune(&dir, 4000);
        assert_eq!(
            names(&dir).len(),
            4,
            "within the limit: only the leftover goes"
        );

        prune(&dir, 3500);
        assert_eq!(
            names(&dir),
            ["3.preview", "4.preview"],
            "down to 80% of the limit"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_cache_folder_follows_the_xdg_setting() {
        let var = |pairs: &'static [(&str, &str)]| {
            move |key: &str| {
                pairs
                    .iter()
                    .find(|(name, _)| *name == key)
                    .map(|(_, value)| OsString::from(value))
            }
        };
        assert_eq!(
            dir_from(var(&[("HOME", "/home/u")])),
            Path::new("/home/u/.cache/amsil/previews")
        );
        assert_eq!(
            dir_from(var(&[("HOME", "/home/u"), ("XDG_CACHE_HOME", "/c")])),
            Path::new("/c/amsil/previews")
        );
    }
}
