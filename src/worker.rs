//! Runs an `Effect` on a background thread and sends the result back as an `Action`.

use crate::app::{Action, Backend, Effect};
use crate::capture::Capture;
use crate::gpu::Denoiser;
use crate::lang::Text;
use crate::lut::Lut;
use crate::mask::{self, Low, Mask, Point, Segmenter};
use crate::recommend::{self, Classifier};
use crate::skin::{self, SkinFinder};
use crate::{cache, export, preview, raw};
use rayon::prelude::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Mutex};

/// Long side of a thumbnail (pixels).
const THUMBNAIL_SIDE: usize = 160;
/// Long side of the image used to classify a photo (pixels). Generous so the short side doesn't
/// drop below the model input (224).
const CLASSIFY_SIDE: usize = 448;
/// Default long side of the preview (pixels). Replaced by the size the GPU accepts once the UI
/// reports it.
const PREVIEW_SIDE: usize = 2048;

/// (file path, loaded LUT)
type CachedLut = (PathBuf, Arc<Lut>);

/// Long side of the small preview shown right away when adjustments change (pixels).
const QUICK_SIDE: usize = 1200;

/// A model that is loaded the first time it is needed and shared from then on.
struct Lazy<T> {
    slot: Arc<Mutex<Option<Arc<Mutex<T>>>>>,
    load: fn() -> crate::Result<T>,
}

impl<T> Lazy<T> {
    fn new(load: fn() -> crate::Result<T>) -> Self {
        Self {
            slot: Arc::default(),
            load,
        }
    }

    /// The model, loaded now if this is its first use.
    fn get(&self) -> std::result::Result<Arc<Mutex<T>>, Text> {
        let mut slot = self.slot.lock().unwrap();
        if let Some(model) = slot.as_ref() {
            return Ok(model.clone());
        }
        // Failures aren't remembered. Once the model file is downloaded, it loads next time.
        let model = Arc::new(Mutex::new((self.load)().map_err(|e| Text::of(&e))?));
        *slot = Some(model.clone());
        Ok(model)
    }
}

// Not derived: that would ask for `T: Clone`, and a copy shares the model rather than copying it.
impl<T> Clone for Lazy<T> {
    fn clone(&self) -> Self {
        Self {
            slot: self.slot.clone(),
            load: self.load,
        }
    }
}

/// A loaded photo. When only adjustments change, it is re-developed from this without re-reading.
struct Base {
    path: PathBuf,
    denoise: f32,
    /// Result of RAW reading and demosaicing (or denoising); input to capture sharpening.
    read: export::Read,
    /// The capture-sharpened image. Reused while the capture sharpening value is unchanged.
    sharpened: Mutex<Option<Arc<Sharpened>>>,
}

/// A capture-sharpened photo and what the models derived from it.
struct Sharpened {
    capture: Capture,
    loaded: export::Loaded,
    /// Camera RGB scaled down for the quick preview. None if the original is already small.
    small: Option<crate::Image>,
    /// Mask model encoder output. Made the first time a mask is used on this photo.
    embedding: Mutex<Option<Arc<mask::Embedding>>>,
    /// Areas already computed from the clicked points. Avoids recomputing while an adjustment
    /// slider is dragged.
    areas: Mutex<Vec<(Vec<Point>, Low)>>,
    /// Where the skin is. Found the first time skin adjustment is used on this photo.
    skin: Mutex<Option<Low>>,
}

#[derive(Clone)]
pub struct Workers {
    tx: SyncSender<Action>,
    /// Signals that a result has arrived and the screen should be redrawn.
    wake: Arc<dyn Fn() + Send + Sync>,
    /// Denoising model. Shared by preview and export.
    denoiser: Lazy<Denoiser>,
    cancel: Arc<AtomicBool>,
    /// Number of the latest preview request.
    latest_preview: Arc<AtomicU64>,
    /// Limit on the preview's long side.
    preview_side: Arc<AtomicU64>,
    /// Number of the latest before-adjustment image request.
    latest_original: Arc<AtomicU64>,
    /// Before-adjustment images are read one at a time (so heavy reads don't pile up when flipping
    /// through photos quickly).
    original_lock: Arc<Mutex<()>>,
    /// The one photo being previewed.
    base: Arc<Mutex<Option<Arc<Base>>>>,
    /// Folder where previews are kept between sessions. None keeps nothing.
    preview_cache: Option<PathBuf>,
    /// The last loaded LUT. Avoids re-reading the file while the strength slider is dragged.
    lut: Arc<Mutex<Option<CachedLut>>>,
    /// Photo classification model.
    classifier: Lazy<Classifier>,
    /// Mask model.
    segmenter: Lazy<Segmenter>,
    /// Skin detection model.
    skin_finder: Lazy<SkinFinder>,
}

impl Workers {
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> (Self, Receiver<Action>) {
        let (tx, rx) = sync_channel(64);
        let workers = Self {
            tx,
            wake: Arc::new(wake),
            denoiser: Lazy::new(export::load_denoiser),
            cancel: Arc::default(),
            latest_preview: Arc::default(),
            preview_side: Arc::new(AtomicU64::new(PREVIEW_SIDE as u64)),
            latest_original: Arc::default(),
            original_lock: Arc::default(),
            base: Arc::default(),
            // Tests must not read or leave files in the user's cache folder.
            preview_cache: (!cfg!(test)).then(cache::dir),
            lut: Arc::default(),
            classifier: Lazy::new(recommend::load_classifier),
            segmenter: Lazy::new(mask::load_segmenter),
            skin_finder: Lazy::new(skin::load_finder),
        };
        (workers, rx)
    }

    fn send(&self, action: Action) {
        // If the receiver is gone, the program is shutting down.
        let _ = self.tx.send(action);
        (self.wake)();
    }

    /// Channel for results that arrive later from the UI side, such as screen captures.
    pub fn sender(&self) -> impl Fn(Action) + Send + Sync + 'static {
        let workers = self.clone();
        move |action| workers.send(action)
    }

    /// Sets how large previews are made. As large as the GPU texture allows, so they can be viewed
    /// zoomed in.
    pub fn set_preview_side(&self, side: usize) {
        self.preview_side.store(side as u64, SeqCst);
    }

    /// Loads the models to check whether the GPU can be used. Done at startup and on language
    /// change.
    fn probe_backend(&self) {
        let workers = self.clone();
        std::thread::spawn(move || {
            let backend = match workers.denoiser.get() {
                Ok(denoiser) => match export::cpu_notice(&denoiser.lock().unwrap()) {
                    Some(notice) => Backend::Cpu(notice),
                    None => Backend::Gpu,
                },
                Err(reason) => Backend::Unavailable(reason),
            };
            workers.send(Action::Backend(backend));
            workers.send(Action::Recommender(workers.classifier.get().err()));
            // The mask model is large and many people never use it. Only check that the file
            // exists here.
            workers.send(Action::Segmenter(mask::missing()));
            workers.send(Action::SkinModel(skin::missing()));
        });
    }

    /// Computes the areas for a preview (mask selections, skin). Model results are kept on the
    /// photo and reused.
    fn areas(
        &self,
        base: &Sharpened,
        masks: &[Mask],
        skin: f32,
    ) -> std::result::Result<export::Areas, Text> {
        /// Number of mask areas remembered per photo.
        const REMEMBERED: usize = 16;
        let mut areas = export::Areas::default();
        if !masks.is_empty() {
            let segmenter = self.segmenter.get()?;
            let mut segmenter = segmenter.lock().unwrap();
            let embedding = {
                let mut slot = base.embedding.lock().unwrap();
                match slot.as_ref() {
                    Some(embedding) => embedding.clone(),
                    None => {
                        let embedding = Arc::new(
                            segmenter
                                .embed(&base.loaded.model_picture())
                                .map_err(|e| Text::of(&e))?,
                        );
                        *slot = Some(embedding.clone());
                        embedding
                    }
                }
            };
            let mut known = base.areas.lock().unwrap();
            for mask in masks {
                if let Some((_, area)) = known.iter().find(|(points, _)| *points == mask.points) {
                    areas.masks.push(area.clone());
                    continue;
                }
                let area = segmenter
                    .select(&embedding, &mask.points)
                    .map_err(|e| Text::of(&e))?;
                if known.len() >= REMEMBERED {
                    known.remove(0);
                }
                known.push((mask.points.clone(), area.clone()));
                areas.masks.push(area);
            }
        }
        if skin > 0.0 {
            let mut slot = base.skin.lock().unwrap();
            if slot.is_none() {
                let finder = self.skin_finder.get()?;
                let found = finder
                    .lock()
                    .unwrap()
                    .find(&base.loaded.model_picture())
                    .map_err(|e| Text::of(&e))?;
                *slot = Some(found);
            }
            areas.skin = slot.clone();
        }
        Ok(areas)
    }

    /// Keeps previews in `dir` between sessions (None keeps nothing), and clears out old ones in
    /// the background.
    pub fn with_preview_cache(mut self, dir: Option<PathBuf>) -> Self {
        self.preview_cache = dir;
        if let Some(dir) = self.preview_cache.clone() {
            std::thread::spawn(move || cache::prune(&dir, cache::MAX_BYTES));
        }
        self
    }

    /// Whether the photo is the one already loaded (at the same denoise level). Also false while
    /// another request is busy loading: there is no telling yet, and waiting to find out would
    /// delay the first picture.
    fn is_loaded(&self, path: &Path, denoise: f32) -> bool {
        self.base.try_lock().is_ok_and(|slot| {
            slot.as_ref()
                .is_some_and(|base| base.path == path && base.denoise == denoise)
        })
    }

    /// Reads the photo. Skips re-reading if it was just read (at the same denoise level). `true` if
    /// it was newly read. Holds the lock while reading so concurrent requests read only once.
    /// `decoded` is the RAW if the caller has decoded it already. None if `stale` says, once it is
    /// this request's turn, that nobody is waiting for it any more.
    fn base(
        &self,
        path: &Path,
        denoise: f32,
        decoded: Option<raw::Raw>,
        stale: &dyn Fn() -> bool,
    ) -> std::result::Result<Option<(Arc<Base>, bool)>, Text> {
        let mut slot = self.base.lock().unwrap();
        if let Some(base) = slot
            .as_ref()
            .filter(|base| base.path == path && base.denoise == denoise)
        {
            return Ok(Some((base.clone(), false)));
        }
        // Flipping through photos queues requests up here. Only the last one is worth reading.
        if stale() {
            return Ok(None);
        }
        let denoiser = if denoise > 0.0 {
            Some(self.denoiser.get()?)
        } else {
            None
        };
        let model = denoiser.as_deref().map(|model| (model, denoise));
        let raw = match decoded {
            Some(raw) => raw,
            None => raw::decode(path).map_err(|e| Text::of(&e))?,
        };
        let read = export::read_decoded(raw, model, &|_| {}).map_err(|e| Text::of(&e))?;
        let base = Arc::new(Base {
            path: path.to_owned(),
            denoise,
            read,
            sharpened: Mutex::default(),
        });
        *slot = Some(base.clone());
        Ok(Some((base, true)))
    }

    /// Capture-sharpens the loaded photo. Reuses the result if already done with the same value.
    fn sharpened(&self, base: &Base, capture: &Capture) -> Arc<Sharpened> {
        let mut slot = base.sharpened.lock().unwrap();
        if let Some(done) = slot.as_ref().filter(|done| done.capture == *capture) {
            return done.clone();
        }
        let loaded = base.read.sharpened(capture);
        let small = preview::downscale(&loaded.cam, QUICK_SIDE);
        let done = Arc::new(Sharpened {
            capture: *capture,
            loaded,
            small,
            embedding: Mutex::default(),
            areas: Mutex::default(),
            skin: Mutex::default(),
        });
        *slot = Some(done.clone());
        done
    }

    // ponytail: reuse is keyed on the path alone. If a LUT file is edited while the program is
    // running, the old contents still show even after picking the photo again.
    fn lut(&self, path: &Path) -> std::result::Result<Arc<Lut>, Text> {
        let mut slot = self.lut.lock().unwrap();
        if let Some((_, lut)) = slot.as_ref().filter(|(cached, _)| cached == path) {
            return Ok(lut.clone());
        }
        let lut = Arc::new(Lut::load(path).map_err(|e| Text::of(&e))?);
        *slot = Some((path.to_owned(), lut.clone()));
        Ok(lut)
    }

    pub fn run(&self, effect: Effect) {
        let workers = self.clone();
        match effect {
            Effect::PickFolder {
                generation,
                purpose,
            } => {
                std::thread::spawn(move || {
                    let path = pollster::block_on(rfd::AsyncFileDialog::new().pick_folder())
                        .map(|folder| folder.path().to_owned());
                    workers.send(Action::FolderPicked {
                        generation,
                        purpose,
                        path,
                    });
                });
            }
            Effect::ScanFolder { generation, path } => {
                std::thread::spawn(move || {
                    let mut last_report = std::time::Instant::now();
                    let result = crate::job::scan_with_progress(&path, |visited, found| {
                        if last_report.elapsed() >= std::time::Duration::from_millis(250) {
                            last_report = std::time::Instant::now();
                            workers.send(Action::FolderScanProgress {
                                generation,
                                visited,
                                found,
                            });
                        }
                    })
                    .map_err(|error| Text::of(&error));
                    workers.send(Action::FolderScanFinished {
                        generation,
                        path,
                        result,
                    });
                });
            }
            Effect::ScanProject {
                generation,
                folders,
            } => {
                std::thread::spawn(move || {
                    let mut visited = 0;
                    let mut found = 0;
                    let mut last_report = std::time::Instant::now();
                    let results = folders
                        .into_iter()
                        .map(|(index, path)| {
                            let mut folder_visited = 0;
                            let mut folder_found = 0;
                            let result = crate::job::scan_with_progress(&path, |seen, raw| {
                                folder_visited = seen;
                                folder_found = raw;
                                if last_report.elapsed() >= std::time::Duration::from_millis(250) {
                                    last_report = std::time::Instant::now();
                                    workers.send(Action::ProjectScanProgress {
                                        generation,
                                        visited: visited + seen,
                                        found: found + raw,
                                    });
                                }
                            })
                            .map_err(|error| Text::of(&error));
                            visited += folder_visited;
                            found += folder_found;
                            (index, result)
                        })
                        .collect();
                    workers.send(Action::ProjectScanFinished {
                        generation,
                        results,
                    });
                });
            }
            Effect::Thumbnails(list) => {
                std::thread::spawn(move || {
                    // Without the classification model, only make the thumbnail.
                    let classifier = workers.classifier.get().ok();
                    list.into_par_iter().for_each(|(index, path)| {
                        // Read one image large enough to classify, classify it, then shrink it to
                        // thumbnail size.
                        let picture = preview::thumbnail(&path, CLASSIFY_SIDE).ok().flatten();
                        let guess = picture.as_ref().zip(classifier.as_ref()).and_then(
                            |(picture, classifier)| {
                                classifier.lock().unwrap().classify(picture).ok()
                            },
                        );
                        let pixels =
                            picture.map(|picture| match picture.fit_within(THUMBNAIL_SIDE) {
                                Some(small) => small,
                                None => picture,
                            });
                        workers.send(Action::Thumbnail {
                            index,
                            pixels,
                            guess,
                        });
                    });
                });
            }
            Effect::Preview {
                generation,
                index,
                path,
                denoise,
                params,
                lut,
                frame,
                masks,
                overlay,
                skin,
                capture,
                capture_view,
            } => {
                self.latest_preview.store(generation, SeqCst);
                std::thread::spawn(move || {
                    // If a newer request arrived in the meantime, drop this one.
                    let stale = || workers.latest_preview.load(SeqCst) != generation;
                    let send = |pixels| {
                        workers.send(Action::PreviewReady {
                            generation,
                            index,
                            result: Ok(pixels),
                        });
                    };
                    let result = (|| -> std::result::Result<(), Text> {
                        // A photo that must be read first takes a while. Meanwhile show the preview
                        // saved last time, if it was made with these same edits; otherwise a
                        // rough half-size one.
                        let key = workers.preview_cache.as_ref().and_then(|dir| {
                            // Area views (mask, sharpening) are passing states: not kept.
                            if overlay.is_some() || capture_view.is_some() {
                                return None;
                            }
                            let look = format!(
                                "{denoise:?} {params:?} {lut:?} {frame:?} {masks:?} {skin:?} \
                                 {capture:?}"
                            );
                            let files: Vec<&Path> =
                                lut.iter().map(|(file, _)| file.as_path()).collect();
                            cache::key(dir, &path, &look, &files)
                        });
                        let lut = match &lut {
                            Some((file, strength)) => Some((workers.lut(file)?, *strength)),
                            None => None,
                        };
                        let look = export::Look {
                            lut: lut.as_ref().map(|(lut, strength)| (&**lut, *strength)),
                            frame: frame.as_ref(),
                            masks: &masks,
                            overlay,
                            skin,
                            capture_view,
                            ..export::Look::new(&params)
                        };
                        let (mut shown, mut decoded) = (false, None);
                        if !workers.is_loaded(&path, denoise) {
                            if let Some(saved) = key.as_ref().and_then(cache::load) {
                                send(saved);
                            } else {
                                let raw = raw::decode(&path).map_err(|e| Text::of(&e))?;
                                if stale() {
                                    return Ok(());
                                }
                                // Masks and skin need the models and the full picture: left out.
                                let rough = export::Look {
                                    masks: &[],
                                    skin: 0.0,
                                    overlay: None,
                                    capture_view: None,
                                    ..look
                                };
                                let quick = export::quick(&raw);
                                let small = preview::downscale(&quick.cam, QUICK_SIDE);
                                let picture = quick.develop(
                                    small.as_ref().unwrap_or(&quick.cam),
                                    rough,
                                    &export::Areas::default(),
                                );
                                send(preview::shrink(&picture, usize::MAX));
                                decoded = Some(raw);
                            }
                            shown = true;
                            if stale() {
                                return Ok(());
                            }
                        }
                        let Some((base, new)) = workers.base(&path, denoise, decoded, &stale)?
                        else {
                            return Ok(());
                        };
                        if new {
                            let (radius, threshold) = base.read.auto();
                            workers.send(Action::CaptureAuto {
                                index,
                                radius,
                                threshold,
                            });
                        }
                        if stale() {
                            return Ok(());
                        }
                        let base = workers.sharpened(&base, &capture);
                        if stale() {
                            return Ok(());
                        }
                        let areas = workers.areas(&base, &masks, skin)?;
                        if stale() {
                            return Ok(());
                        }
                        // Show a scaled-down copy quickly first, then remake it at full size. Not
                        // when a first picture of this photo is already up: the full one is next.
                        if let Some(small) = &base.small
                            && !shown
                        {
                            send(preview::shrink(
                                &base.loaded.develop(small, look, &areas),
                                usize::MAX,
                            ));
                            if stale() {
                                return Ok(());
                            }
                        }
                        let full = base.loaded.develop(&base.loaded.cam, look, &areas);
                        if !stale() {
                            let pixels =
                                preview::shrink(&full, workers.preview_side.load(SeqCst) as usize);
                            // Keep it for the next time this photo is opened. Failing to (a full
                            // disk, say) only costs that head start.
                            let kept = key.map(|key| (key, pixels.clone()));
                            send(pixels);
                            if let Some((key, pixels)) = kept
                                && !stale()
                                && let Err(error) = cache::store(&key, &pixels)
                            {
                                crate::log::warn(format_args!(
                                    "Could not save the preview of {}: {error}",
                                    path.display()
                                ));
                            }
                        }
                        Ok(())
                    })();
                    if let Err(error) = result
                        && !stale()
                    {
                        workers.send(Action::PreviewReady {
                            generation,
                            index,
                            result: Err(error),
                        });
                    }
                });
            }
            Effect::Original {
                generation,
                index,
                path,
                jpeg,
            } => {
                self.latest_original.store(generation, SeqCst);
                std::thread::spawn(move || {
                    let stale = || workers.latest_original.load(SeqCst) != generation;
                    let _one_at_a_time = workers.original_lock.lock().unwrap();
                    // If a newer request arrived while waiting, don't read.
                    if stale() {
                        return;
                    }
                    // The loaded photo (`base`) belongs to the after-adjustment preview, so leave
                    // it alone. Changing it here would make the after side denoise again.
                    let side = workers.preview_side.load(SeqCst) as usize;
                    if let Some(jpeg) = jpeg {
                        let result = camera_jpeg(&jpeg, side);
                        if !stale() {
                            workers.send(Action::OriginalReady {
                                generation,
                                index,
                                result,
                            });
                        }
                        return;
                    }
                    // No capture sharpening on the before image either (so the effect shows when
                    // comparing).
                    let result =
                        export::load(&path, None, &crate::capture::Capture::off(), &|_| {})
                            .map(|loaded| {
                                let params = crate::edit::Params::default();
                                let full = loaded.develop(
                                    &loaded.cam,
                                    export::Look::new(&params),
                                    &export::Areas::default(),
                                );
                                preview::shrink(&full, workers.preview_side.load(SeqCst) as usize)
                            })
                            .map_err(|e| Text::of(&e));
                    if !stale() {
                        workers.send(Action::OriginalReady {
                            generation,
                            index,
                            result,
                        });
                    }
                });
            }
            Effect::Export { photos, settings } => {
                self.cancel.store(false, SeqCst);
                std::thread::spawn(move || {
                    let result = (|| {
                        let needs_model = photos.iter().any(|photo| photo.denoise > 0.0);
                        let denoiser = if needs_model {
                            Some(workers.denoiser.get()?)
                        } else {
                            None
                        };
                        // If the mask or skin model fails to load, only photos that use it fail,
                        // with that reason.
                        let segmenter = if photos.iter().any(|photo| !photo.masks.is_empty()) {
                            workers.segmenter.get().ok()
                        } else {
                            None
                        };
                        let skin_finder = if photos.iter().any(|photo| photo.skin > 0.0) {
                            workers.skin_finder.get().ok()
                        } else {
                            None
                        };
                        export::run(
                            &photos,
                            &settings,
                            denoiser.as_deref(),
                            segmenter.as_deref(),
                            skin_finder.as_deref(),
                            &workers.cancel,
                            |report| {
                                workers.send(Action::ExportProgress(*report));
                            },
                        )
                        .map_err(|e| Text::of(&e))
                    })();
                    workers.send(Action::ExportFinished(result));
                });
            }
            Effect::CancelExport => self.cancel.store(true, SeqCst),
            Effect::ProbeBackend => self.probe_backend(),
        }
    }
}

/// Rotates the camera JPEG to its EXIF orientation and scales it so the long side fits in `side`
/// (the before pane of the before/after comparison).
pub(crate) fn camera_jpeg(path: &Path, side: usize) -> std::result::Result<preview::Pixels, Text> {
    use image::ImageDecoder;
    let read = || -> crate::Result<image::RgbaImage> {
        let mut decoder = image::ImageReader::open(path)?
            .with_guessed_format()?
            .into_decoder()?;
        let orientation = decoder.orientation()?;
        let mut image = image::DynamicImage::from_decoder(decoder)?;
        image.apply_orientation(orientation);
        Ok(image.to_rgba8())
    };
    let rgba = read().map_err(|e| {
        let shown = path.display();
        crate::lang::text!(
            format!("카메라 JPEG를 읽을 수 없습니다 ({shown}): {e}"),
            format!("Cannot read the camera JPEG ({shown}): {e}"),
        )
    })?;
    let (w, h) = (rgba.width() as usize, rgba.height() as usize);
    let long = w.max(h);
    let rgba = if long > side {
        let (out_w, out_h) = ((w * side / long).max(1), (h * side / long).max(1));
        image::imageops::resize(
            &rgba,
            out_w as u32,
            out_h as u32,
            image::imageops::FilterType::Triangle,
        )
    } else {
        rgba
    };
    Ok(preview::Pixels {
        width: rgba.width() as usize,
        height: rgba.height() as usize,
        rgba: rgba.into_raw(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_model_is_loaded_once_and_shared() {
        static LOADS: AtomicU64 = AtomicU64::new(0);
        let model = Lazy::new(|| Ok(LOADS.fetch_add(1, SeqCst)));
        // A copy (as each background thread has) shares the loaded model.
        let copy = model.clone();
        let first = model.get().unwrap();
        let second = copy.get().unwrap();
        assert!(Arc::ptr_eq(&first, &second));
        assert_eq!(LOADS.load(SeqCst), 1);
    }

    #[test]
    fn a_model_that_failed_to_load_is_tried_again() {
        static TRIES: AtomicU64 = AtomicU64::new(0);
        let model = Lazy::new(|| match TRIES.fetch_add(1, SeqCst) {
            0 => Err("the model file is missing".into()),
            tries => Ok(tries),
        });
        let problem = model.get().unwrap_err();
        assert_eq!(problem.english(), "the model file is missing");
        // The file has been downloaded since.
        assert_eq!(*model.get().unwrap().lock().unwrap(), 1);
    }

    /// Waits until a matching result arrives. Also returns everything that came in the meantime.
    fn wait_for(rx: &Receiver<Action>, mut wanted: impl FnMut(&Action) -> bool) -> Vec<Action> {
        let mut seen = Vec::new();
        loop {
            let action = rx
                .recv_timeout(Duration::from_secs(120))
                .expect("the background job sent no result");
            let done = wanted(&action);
            seen.push(action);
            if done {
                return seen;
            }
        }
    }

    #[test]
    fn the_camera_jpeg_is_turned_upright_and_fitted_to_the_preview() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("DCIM/10361110/DSC04545.JPG");
        if !path.exists() {
            return;
        }
        let pixels = camera_jpeg(&path, 2048).unwrap();
        // A portrait photo stored as 6048×4032 stands upright per its EXIF orientation.
        assert_eq!((pixels.width, pixels.height), (1365, 2048));
        assert_eq!(pixels.rgba.len(), 1365 * 2048 * 4);
        let error = camera_jpeg(&path.with_extension("없음"), 2048).unwrap_err();
        assert!(error.to_string().contains("카메라 JPEG"), "{error}");
    }

    #[test]
    fn thumbnails_previews_and_exports_come_back_as_actions() {
        let Some(sample) = crate::sample_arw() else {
            return;
        };
        let woken = Arc::new(AtomicU64::new(0));
        let counter = woken.clone();
        let (workers, rx) = Workers::new(move || {
            counter.fetch_add(1, SeqCst);
        });

        workers.run(Effect::Thumbnails(vec![(3, sample.clone())]));
        let seen = wait_for(&rx, |action| matches!(action, Action::Thumbnail { .. }));
        let Action::Thumbnail {
            index: 3,
            pixels: Some(thumb),
            guess,
        } = &seen[0]
        else {
            panic!("not a thumbnail")
        };
        assert_eq!(thumb.height, THUMBNAIL_SIDE);
        // With the classification model, the photo's category comes along too.
        assert_eq!(
            guess.is_some(),
            crate::gpu::model_dir()
                .join(crate::recommend::MODEL)
                .exists()
        );

        // Preview a copy of the photo (it gets deleted below).
        let dir = std::env::temp_dir().join(format!("amsil-worker-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let copy = dir.join("copy.ARW");
        std::fs::copy(&sample, &copy).unwrap();
        workers.run(Effect::Preview {
            generation: 7,
            index: 0,
            path: copy.clone(),
            denoise: 0.0,
            params: Default::default(),
            lut: None,
            frame: None,
            masks: Vec::new(),
            overlay: None,
            skin: 0.0,
            capture: Capture::off(),
            capture_view: None,
        });
        // The quick small preview comes first, followed by one near full size.
        let mut seen = wait_for(&rx, |action| {
            matches!(action, Action::PreviewReady { generation: 7, .. })
        });
        seen.extend(wait_for(
            &rx,
            |action| matches!(action, Action::PreviewReady { generation: 7, result: Ok(preview), .. } if preview.height == 2048),
        ));
        let sizes: Vec<(usize, usize)> = seen
            .iter()
            .filter_map(|action| match action {
                Action::PreviewReady {
                    result: Ok(preview),
                    ..
                } => Some((preview.width, preview.height)),
                _ => None,
            })
            .collect();
        assert_eq!(
            sizes,
            [(800, 1200), (1365, 2048)],
            "portrait photo: long side 1200 first, then 2048"
        );
        // A newly read photo also reports the capture sharpening value derived from it.
        assert!(
            seen.iter().any(|action| matches!(
                action,
                Action::CaptureAuto { index: 0, radius, threshold }
                    if (0.4..=2.0).contains(radius) && *threshold >= 0.0
            )),
            "CaptureAuto did not arrive"
        );

        // Changing only the adjustments of the same photo doesn't re-read the file. Checked by
        // getting a preview after the file is deleted. (Timing it would be flaky when other tests
        // run alongside.)
        std::fs::remove_file(&copy).unwrap();
        let mono = crate::edit::Params {
            mono: 1.0,
            ..Default::default()
        };
        workers.run(Effect::Preview {
            generation: 8,
            index: 0,
            path: copy.clone(),
            denoise: 0.0,
            params: mono,
            lut: None,
            frame: None,
            masks: Vec::new(),
            overlay: None,
            skin: 0.0,
            capture: Capture::off(),
            capture_view: None,
        });
        let seen = wait_for(&rx, |action| {
            matches!(action, Action::PreviewReady { generation: 8, .. })
        });
        let Action::PreviewReady {
            result: Ok(quick), ..
        } = seen.last().unwrap()
        else {
            panic!("only adjustments changed, yet it tried to re-read the (deleted) photo file")
        };
        let px = &quick.rgba[..4];
        assert!(
            px[0].abs_diff(px[1]) <= 1 && px[1].abs_diff(px[2]) <= 1,
            "should be monochrome: {px:?}"
        );
        let full_mono = wait_for(
            &rx,
            |action| matches!(action, Action::PreviewReady { generation: 8, result: Ok(preview), .. } if preview.height == 2048),
        );
        let Some(Action::PreviewReady {
            result: Ok(full_mono),
            ..
        }) = full_mono.last()
        else {
            unreachable!()
        };

        // Changing only capture sharpening doesn't re-read the (deleted) file, and the image
        // changes.
        workers.run(Effect::Preview {
            generation: 9,
            index: 0,
            path: copy.clone(),
            denoise: 0.0,
            params: mono,
            lut: None,
            frame: None,
            masks: Vec::new(),
            overlay: None,
            skin: 0.0,
            capture: Capture::default(),
            capture_view: None,
        });
        let seen = wait_for(
            &rx,
            |action| matches!(action, Action::PreviewReady { generation: 9, result, .. } if result.as_ref().is_err_and(|_| true) || result.as_ref().is_ok_and(|p| p.height == 2048)),
        );
        let Some(Action::PreviewReady {
            result: Ok(sharpened),
            ..
        }) = seen.last()
        else {
            panic!(
                "only capture sharpening changed, yet it re-read the (deleted) photo file: {:?}",
                seen.last().map(|_| ())
            )
        };
        assert!(
            sharpened.rgba != full_mono.rgba,
            "turning on capture sharpening should change the image"
        );

        let output = dir.join("sub/out.heic");
        let photos = vec![export::Photo {
            input: sample,
            output: output.clone(),
            denoise: 0.0,
            params: Default::default(),
            lut: None,
            frame: None,
            masks: Vec::new(),
            skin: 0.0,
            capture: crate::capture::Capture::default(),
        }];
        workers.run(Effect::Export {
            photos,
            settings: export::Settings::default(),
        });
        let seen = wait_for(&rx, |action| matches!(action, Action::ExportFinished(_)));
        let Action::ExportFinished(Ok((outcome, _))) = seen.last().unwrap() else {
            panic!("export failed")
        };
        assert_eq!((outcome.done, outcome.failed.len()), (1, 0));
        assert!(output.exists());
        assert!(
            seen.iter()
                .any(|action| matches!(action, Action::ExportProgress(_))),
            "should report progress too"
        );
        assert!(woken.load(SeqCst) >= 3, "wakes the screen for every result");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_older_preview_request_is_dropped_when_a_newer_one_exists() {
        let Some(sample) = crate::sample_arw() else {
            return;
        };
        let (workers, rx) = Workers::new(|| {});
        workers.run(Effect::Preview {
            generation: 1,
            index: 0,
            path: sample.clone(),
            denoise: 0.0,
            params: Default::default(),
            lut: None,
            frame: None,
            masks: Vec::new(),
            overlay: None,
            skin: 0.0,
            capture: Capture::off(),
            capture_view: None,
        });
        workers.run(Effect::Preview {
            generation: 2,
            index: 1,
            path: sample,
            denoise: 0.0,
            params: Default::default(),
            lut: None,
            frame: None,
            masks: Vec::new(),
            overlay: None,
            skin: 0.0,
            capture: Capture::off(),
            capture_view: None,
        });
        let seen = wait_for(&rx, |action| {
            matches!(action, Action::PreviewReady { generation: 2, .. })
        });
        assert!(
            !seen
                .iter()
                .any(|action| matches!(action, Action::PreviewReady { generation: 1, .. })),
            "results of stale requests are not sent"
        );
    }

    #[test]
    fn a_preview_marks_the_area_a_mask_selects() {
        // Runs only when the mask model and sample photo are present.
        let photo =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("DCIM/10361110/DSC04551.ARW");
        if !photo.exists() || mask::missing().is_some() {
            eprintln!("skipped: no mask model or sample photo");
            return;
        }
        let (workers, rx) = Workers::new(|| {});
        let tower = Point {
            x: 0.48,
            y: 0.35,
            include: true,
        };
        // In the first quick preview, check the colors of the building (clicked point) and the sky.
        let colours = |generation: u64, overlay: Option<usize>| {
            workers.run(Effect::Preview {
                generation,
                index: 0,
                path: photo.clone(),
                denoise: 0.0,
                params: Default::default(),
                lut: None,
                frame: None,
                masks: vec![Mask {
                    points: vec![tower],
                    ..Mask::default()
                }],
                overlay,
                skin: 0.0,
                capture: Capture::off(),
                capture_view: None,
            });
            // The full-size one: the first picture of a photo just opened is a rough one that
            // leaves masks out.
            let seen = wait_for(
                &rx,
                |action| matches!(action, Action::PreviewReady { generation: g, result: Ok(preview), .. } if *g == generation && preview.width.max(preview.height) == 2048),
            );
            let Some(Action::PreviewReady {
                result: Ok(pixels), ..
            }) = seen.last()
            else {
                panic!("no preview arrived")
            };
            let at = |x: f32, y: f32| {
                let i = ((y * pixels.height as f32) as usize * pixels.width
                    + (x * pixels.width as f32) as usize)
                    * 4;
                [pixels.rgba[i], pixels.rgba[i + 1], pixels.rgba[i + 2]]
            };
            (at(0.48, 0.35), at(0.1, 0.1))
        };
        let (tower_plain, sky_plain) = colours(1, None);
        let (tower_shown, sky_shown) = colours(2, Some(0));
        assert!(
            tower_shown[0] > tower_plain[0] + 30 && tower_shown[2] < tower_plain[2],
            "the selected building is tinted red: {tower_plain:?} → {tower_shown:?}"
        );
        assert_eq!(sky_shown, sky_plain, "the sky is unchanged");
    }

    #[test]
    fn the_unedited_photo_is_the_preview_of_a_photo_without_edits() {
        let Some(sample) = crate::sample_arw() else {
            return;
        };
        let (workers, rx) = Workers::new(|| {});
        workers.run(Effect::Original {
            generation: 3,
            index: 5,
            path: sample.clone(),
            jpeg: None,
        });
        let seen = wait_for(&rx, |action| matches!(action, Action::OriginalReady { .. }));
        let Some(Action::OriginalReady {
            generation: 3,
            index: 5,
            result: Ok(original),
        }) = seen.last()
        else {
            panic!("no before image arrived");
        };
        assert_eq!(
            (original.width, original.height),
            (1365, 2048),
            "same size as the after preview (long side 2048)"
        );

        workers.run(Effect::Preview {
            generation: 1,
            index: 5,
            path: sample,
            denoise: 0.0,
            params: Default::default(),
            lut: None,
            frame: None,
            masks: Vec::new(),
            overlay: None,
            skin: 0.0,
            capture: Capture::off(),
            capture_view: None,
        });
        let seen_preview = wait_for(
            &rx,
            |action| matches!(action, Action::PreviewReady { result: Ok(preview), .. } if preview.height == 2048),
        );
        let Some(Action::PreviewReady {
            result: Ok(preview),
            ..
        }) = seen_preview.last()
        else {
            unreachable!()
        };
        assert!(
            original.rgba == preview.rgba,
            "should match the preview of an unadjusted photo pixel for pixel"
        );
    }

    /// The previews that arrive for `generation`, up to and including the full-size one.
    fn previews(rx: &Receiver<Action>, generation: u64) -> Vec<preview::Pixels> {
        let seen = wait_for(
            rx,
            |action| matches!(action, Action::PreviewReady { generation: g, result: Ok(preview), .. } if *g == generation && preview.height == 2048),
        );
        seen.into_iter()
            .filter_map(|action| match action {
                Action::PreviewReady {
                    generation: g,
                    result: Ok(preview),
                    ..
                } if g == generation => Some(preview),
                _ => None,
            })
            .collect()
    }

    fn preview_sizes(rx: &Receiver<Action>, generation: u64) -> Vec<(usize, usize)> {
        let sizes = |preview: &preview::Pixels| (preview.width, preview.height);
        previews(rx, generation).iter().map(sizes).collect()
    }

    /// Mean of each color channel (0..255).
    fn mean_colour(pixels: &preview::Pixels) -> [f64; 3] {
        let mut sum = [0f64; 3];
        for pixel in pixels.rgba.chunks_exact(4) {
            for c in 0..3 {
                sum[c] += pixel[c] as f64;
            }
        }
        sum.map(|sum| sum / (pixels.width * pixels.height) as f64)
    }

    #[test]
    fn the_rough_first_picture_looks_like_the_full_preview() {
        let Some(sample) = crate::sample_arw() else {
            return;
        };
        let (workers, rx) = Workers::new(|| {});
        let warm = crate::edit::Params {
            exposure: 0.5,
            ..Default::default()
        };
        workers.run(preview_of(&sample, 1, warm));
        let [rough, full] = &previews(&rx, 1)[..] else {
            panic!("expected a rough picture and the full preview")
        };
        // Upright like the full one, and the same colors overall.
        for (a, b) in mean_colour(rough).iter().zip(mean_colour(full)) {
            assert!((a - b).abs() < 2.0, "{a:.1} vs {b:.1}");
        }
        // The same picture in the same place: cell by cell on a 10×15 grid the brightness is
        // close to the full one's, and much closer than to the full one's mirror image.
        let cell = |pixels: &preview::Pixels, column: usize, row: usize| {
            let (x0, x1) = (column * pixels.width / 10, (column + 1) * pixels.width / 10);
            let (y0, y1) = (row * pixels.height / 15, (row + 1) * pixels.height / 15);
            let mut sum = 0f64;
            for y in y0..y1 {
                for x in x0..x1 {
                    sum += pixels.rgba[(y * pixels.width + x) * 4 + 1] as f64;
                }
            }
            sum / ((x1 - x0) * (y1 - y0)) as f64
        };
        let distance = |mirror: bool| {
            let mut sum = 0f64;
            for row in 0..15 {
                for column in 0..10 {
                    let other = if mirror { 9 - column } else { column };
                    sum += (cell(rough, column, row) - cell(full, other, row)).abs();
                }
            }
            sum / 150.0
        };
        let (same, mirrored) = (distance(false), distance(true));
        assert!(same < 3.0, "mean difference per cell {same:.1}");
        assert!(same * 4.0 < mirrored, "{same:.1} vs mirrored {mirrored:.1}");
    }

    fn preview_of(path: &Path, generation: u64, params: crate::edit::Params) -> Effect {
        Effect::Preview {
            generation,
            index: 0,
            path: path.to_owned(),
            denoise: 0.0,
            params,
            lut: None,
            frame: None,
            masks: Vec::new(),
            overlay: None,
            skin: 0.0,
            capture: Capture::off(),
            capture_view: None,
        }
    }

    #[test]
    fn a_photo_opened_again_shows_its_saved_preview_first_if_the_edits_are_the_same() {
        let Some(sample) = crate::sample_arw() else {
            return;
        };
        let dir = std::env::temp_dir().join(format!("amsil-worker-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let open = || {
            let (workers, rx) = Workers::new(|| {});
            (workers.with_preview_cache(Some(dir.clone())), rx)
        };
        // Saving happens just after the full preview is sent: waits until the one saved file
        // is there and differs from `earlier`, and returns it.
        let saved = |earlier: Option<Vec<u8>>| {
            for _ in 0..500 {
                let files: Vec<PathBuf> = std::fs::read_dir(&dir)
                    .map(|files| files.flatten().map(|file| file.path()).collect())
                    .unwrap_or_default();
                if let [file] = &files[..]
                    && file.extension().is_some_and(|ext| ext == "preview")
                    && let Ok(bytes) = std::fs::read(file)
                    && Some(&bytes) != earlier.as_ref()
                {
                    return bytes;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            panic!("the preview was not saved");
        };
        let plain = crate::edit::Params::default();
        let brighter = crate::edit::Params {
            exposure: 1.0,
            ..Default::default()
        };

        // First time: nothing saved, so a rough small picture, then the full one.
        let (workers, rx) = open();
        workers.run(preview_of(&sample, 1, plain));
        assert_eq!(preview_sizes(&rx, 1), [(800, 1200), (1365, 2048)]);
        let first = saved(None);

        // A new session (nothing loaded): the saved preview, then the full one.
        let (workers, rx) = open();
        workers.run(preview_of(&sample, 1, plain));
        assert_eq!(
            preview_sizes(&rx, 1),
            [(1066, 1600), (1365, 2048)],
            "the saved one is 1600 on its long side"
        );
        // The photo is loaded now: changing an edit goes the usual way (small, then full).
        workers.run(preview_of(&sample, 2, brighter));
        assert_eq!(preview_sizes(&rx, 2), [(800, 1200), (1365, 2048)]);
        saved(Some(first));

        // Another session with the first edits: what is saved was made with other edits, so it
        // is not shown. The rough picture comes instead.
        let (workers, rx) = open();
        workers.run(preview_of(&sample, 1, plain));
        assert_eq!(preview_sizes(&rx, 1), [(800, 1200), (1365, 2048)]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Prints how long a photo takes to show: the first picture and the full preview, for a photo
    /// never opened and for one with a saved preview.
    /// `AMSIL_PHOTO=photo.ARW cargo test --release -- --ignored --nocapture time_to_preview`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn time_to_preview() {
        let Some(photo) = std::env::var_os("AMSIL_PHOTO")
            .map(PathBuf::from)
            .or_else(crate::sample_arw)
        else {
            return;
        };
        let dir = std::env::temp_dir().join(format!("amsil-time-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for session in ["never opened", "saved preview"] {
            let (workers, rx) = Workers::new(|| {});
            let workers = workers.with_preview_cache(Some(dir.clone()));
            let started = std::time::Instant::now();
            let mut effect = preview_of(&photo, 1, Default::default());
            if let Effect::Preview { capture, .. } = &mut effect {
                *capture = Capture::default();
            }
            workers.run(effect);
            let mut times = Vec::new();
            while times.len() < 2 {
                if let Action::PreviewReady {
                    result: Ok(preview),
                    ..
                } = rx.recv().unwrap()
                {
                    times.push((
                        started.elapsed().as_secs_f32(),
                        preview.width,
                        preview.height,
                    ));
                }
            }
            eprintln!("{session}: {times:?}");
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
