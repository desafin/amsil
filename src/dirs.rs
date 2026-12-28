//! Where the program keeps its own files, per operating system.
//!
//! Linux follows the XDG folders. Windows uses the user's application data folders.

use std::ffi::OsString;
use std::path::PathBuf;

/// What a folder is for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// Settings and user presets.
    Config,
    /// Downloaded AI models.
    Data,
    /// The log.
    State,
    /// Files that can be made again (saved previews).
    Cache,
}

/// The program's folder of this kind.
pub fn dir(kind: Kind) -> PathBuf {
    dir_from(kind, cfg!(windows), |key| std::env::var_os(key))
}

/// `dir` for the given system (`windows`) and environment (`var`).
pub fn dir_from(kind: Kind, windows: bool, var: impl Fn(&str) -> Option<OsString>) -> PathBuf {
    let set = |key: &str| var(key).filter(|dir| !dir.is_empty()).map(PathBuf::from);
    if windows {
        // Settings roam with the user's profile. The rest stays on this machine: models are large,
        // and the log and saved previews belong to it.
        let base = match kind {
            Kind::Config => set("APPDATA"),
            _ => set("LOCALAPPDATA"),
        }
        .unwrap_or_default();
        return match kind {
            Kind::Cache => base.join("amsil").join("cache"),
            _ => base.join("amsil"),
        };
    }
    let (key, fallback) = match kind {
        Kind::Config => ("XDG_CONFIG_HOME", ".config"),
        Kind::Data => ("XDG_DATA_HOME", ".local/share"),
        Kind::State => ("XDG_STATE_HOME", ".local/state"),
        Kind::Cache => ("XDG_CACHE_HOME", ".cache"),
    };
    set(key)
        .or_else(|| var("HOME").map(|home| PathBuf::from(home).join(fallback)))
        .unwrap_or_default()
        .join("amsil")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn vars(pairs: &'static [(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        move |key: &str| {
            pairs
                .iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| OsString::from(value))
        }
    }

    #[test]
    fn linux_uses_the_xdg_folders_and_falls_back_to_the_home_folder() {
        let home = &[("HOME", "/home/me")];
        for (kind, path) in [
            (Kind::Config, "/home/me/.config/amsil"),
            (Kind::Data, "/home/me/.local/share/amsil"),
            (Kind::State, "/home/me/.local/state/amsil"),
            (Kind::Cache, "/home/me/.cache/amsil"),
        ] {
            assert_eq!(dir_from(kind, false, vars(home)), Path::new(path));
        }
        let set = &[
            ("HOME", "/home/me"),
            ("XDG_CONFIG_HOME", "/c"),
            ("XDG_DATA_HOME", "/d"),
            ("XDG_STATE_HOME", "/s"),
            ("XDG_CACHE_HOME", ""),
        ];
        assert_eq!(
            dir_from(Kind::Config, false, vars(set)),
            Path::new("/c/amsil")
        );
        assert_eq!(
            dir_from(Kind::Data, false, vars(set)),
            Path::new("/d/amsil")
        );
        assert_eq!(
            dir_from(Kind::State, false, vars(set)),
            Path::new("/s/amsil")
        );
        assert_eq!(
            dir_from(Kind::Cache, false, vars(set)),
            Path::new("/home/me/.cache/amsil"),
            "an empty variable counts as not set"
        );
    }

    #[test]
    fn windows_uses_the_application_data_folders() {
        let set = &[
            ("APPDATA", "R"),
            ("LOCALAPPDATA", "L"),
            ("HOME", "/home/me"),
        ];
        assert_eq!(
            dir_from(Kind::Config, true, vars(set)),
            Path::new("R").join("amsil")
        );
        assert_eq!(
            dir_from(Kind::Data, true, vars(set)),
            Path::new("L").join("amsil")
        );
        assert_eq!(
            dir_from(Kind::State, true, vars(set)),
            Path::new("L").join("amsil")
        );
        assert_eq!(
            dir_from(Kind::Cache, true, vars(set)),
            Path::new("L").join("amsil").join("cache")
        );
    }
}
