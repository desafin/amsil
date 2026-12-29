//! Opens the window and wires together `App` (state), `ui` (drawing), and `Workers` (background
//! jobs).

use crate::app::{Action, App, Effect};
use crate::lang::t;
use crate::preview::Pixels;
use crate::project::Config;
use crate::ui::{self, Env, View};
use crate::worker::Workers;
use eframe::egui;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Receiver;

pub fn run() -> crate::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(ui::window_title(None, None))
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([640.0, 480.0])
            // Matches the .desktop file `install.sh` installs, so desktops (Wayland in
            // particular, which ignores icons set by the window) show the program's icon.
            .with_app_id("amsil")
            .with_icon(icon()),
        ..Default::default()
    };
    eframe::run_native(
        "amsil",
        options,
        Box::new(|cc| Ok(Box::new(Gui::new(&cc.egui_ctx)))),
    )
    .map_err(|e| e.to_string().into())
}

/// The program's icon (`assets/icon/amsil.svg` rendered at 256 px).
const ICON: &[u8] = include_bytes!("../assets/icon/amsil-256.png");

fn icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(ICON).expect("the bundled icon is a valid PNG")
}

/// Upper limit on a preview's long side. Even a 60-megapixel photo is scaled down to this before
/// upload (about 200 MB as RGBA).
const MAX_PREVIEW_SIDE: usize = 8192;

struct Gui {
    app: App,
    view: View,
    workers: Workers,
    events: Receiver<Action>,
    env: Dialogs,
}

impl Gui {
    fn new(ctx: &egui::Context) -> Self {
        ui::install_fonts(ctx);
        let wake = ctx.clone();
        let (workers, events) = Workers::new(move || wake.request_repaint());
        let workers = workers.with_preview_cache(Some(crate::cache::dir()));
        workers.run(Effect::ProbeBackend);
        let env = Dialogs {
            send: Arc::new(workers.sender()),
        };
        Self {
            app: App::new(Config::path()),
            view: View::default(),
            workers,
            events,
            env,
        }
    }
}

impl eframe::App for Gui {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Make the preview as close to the original as one GPU texture allows (for zooming in).
        let texture_side = ui.ctx().input(|input| input.max_texture_side);
        self.workers
            .set_preview_side(texture_side.min(MAX_PREVIEW_SIDE));

        // Only the results that have arrived by now: more may keep coming while they are applied.
        let results: Vec<Action> = self.events.try_iter().collect();
        let (view, env, workers) = (&mut self.view, &mut self.env, &self.workers);
        let happened = frame(
            &mut self.app,
            results,
            |app| ui::draw(ui, app, view, env),
            |effect| workers.run(effect),
        );
        // What the user did shows in the next frame, and egui settles the size of anything new a
        // frame late.
        if happened {
            ui.ctx().request_repaint();
        }
    }
}

/// One frame: applies the results from background jobs, draws that state, then handles what the
/// user did in it. `run` starts the work this calls for. Returns whether anything happened.
fn frame(
    app: &mut App,
    results: Vec<Action>,
    draw: impl FnOnce(&App) -> Vec<Action>,
    mut run: impl FnMut(Effect),
) -> bool {
    let mut happened = !results.is_empty();
    for action in results {
        app.handle(action).into_iter().for_each(&mut run);
    }
    let done = draw(app);
    happened |= !done.is_empty();
    for action in done {
        app.handle(action).into_iter().for_each(&mut run);
    }
    happened
}

/// Real file dialogs and screen capture.
struct Dialogs {
    send: Arc<dyn Fn(Action) + Send + Sync>,
}

impl Env for Dialogs {
    fn new_project_path(&mut self) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .set_title(t("새 프로젝트", "New project"))
            .add_filter(t("암실 프로젝트", "Amsil project"), &["amsil"])
            .set_file_name(t("새 프로젝트.amsil", "New project.amsil"))
            .save_file()
    }

    fn open_project_path(&mut self) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .set_title(t("프로젝트 열기", "Open project"))
            .add_filter(t("암실 프로젝트", "Amsil project"), &["amsil"])
            .pick_file()
    }

    fn pick_lut(&mut self) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .set_title(t("LUT 불러오기", "Load LUT"))
            .add_filter("3D LUT", &["cube"])
            .pick_file()
    }

    fn open_log(&mut self) -> String {
        let path = crate::log::path();
        let shown = path.display();
        // The program that opens a file with whatever the system uses for its type.
        let opener = if cfg!(windows) {
            "explorer"
        } else {
            "xdg-open"
        };
        match std::process::Command::new(opener).arg(&path).spawn() {
            Ok(mut viewer) => {
                // Wait on it so the finished process does not linger.
                std::thread::spawn(move || viewer.wait());
                t(format!("로그 파일: {shown}"), format!("Log file: {shown}"))
            }
            Err(e) => t(
                format!(
                    "로그 파일을 열 프로그램을 찾지 못했습니다 ({e}). 직접 열어 보세요: {shown}"
                ),
                format!("No program found to open the log file ({e}). Open it yourself: {shown}"),
            ),
        }
    }

    fn screenshot(&mut self, ctx: &egui::Context) {
        let send = self.send.clone();
        ctx.request_screenshot(move |image| {
            let rgba = image
                .pixels
                .iter()
                .flat_map(|pixel| pixel.to_array())
                .collect();
            send(Action::SaveScreenshot(Pixels {
                width: image.size[0],
                height: image.size[1],
                rgba,
            }));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_is_square() {
        let icon = super::icon();
        assert_eq!((icon.width, icon.height), (256, 256));
    }

    fn app(name: &str) -> (PathBuf, App) {
        let dir = std::env::temp_dir().join(format!("amsil-gui-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        (dir.clone(), App::new(dir.join("config.toml")))
    }

    #[test]
    fn a_frame_shows_the_results_that_arrived_before_it() {
        let (dir, mut app) = app("results-first");
        let mut drawn = None;
        let happened = frame(
            &mut app,
            vec![Action::Notify("thumbnails are ready".into())],
            |app| {
                drawn = app.notice.clone();
                Vec::new()
            },
            |_| {},
        );
        assert_eq!(drawn.as_deref(), Some("thumbnails are ready"));
        assert!(happened);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn what_the_user_did_in_a_frame_is_handled_after_it_is_drawn() {
        let (dir, mut app) = app("user-after");
        let mut drawn = Some(String::new());
        let mut effects = Vec::new();
        let happened = frame(
            &mut app,
            Vec::new(),
            |app| {
                drawn = app.notice.clone();
                vec![
                    Action::Notify("clicked".into()),
                    Action::SetLanguage(crate::lang::current()),
                ]
            },
            |effect| effects.push(effect),
        );
        assert_eq!(drawn, None);
        assert_eq!(app.notice.as_deref(), Some("clicked"));
        // The work an action asks for is handed on.
        assert_eq!(effects, [Effect::ProbeBackend]);
        assert!(happened);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_frame_in_which_nothing_happened_asks_for_no_other() {
        let (dir, mut app) = app("idle");
        assert!(!frame(&mut app, Vec::new(), |_| Vec::new(), |_| {}));
        let _ = std::fs::remove_dir_all(dir);
    }
}
