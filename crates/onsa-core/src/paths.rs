//! Where Onsa keeps its own things.
//!
//! The shell finds these folders once, the way its platform says to (Tauri's
//! path resolver on the desktop, the app's own storage on Android), and hands
//! them to the core. The core never asks the platform itself.

use std::path::{Path, PathBuf};

/// The application's own folders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folders {
    /// The database, the settings, and `bin/` (SPEC §7.1).
    pub data: PathBuf,
    /// The covers, and anything else that can be thrown away.
    pub cache: PathBuf,
    /// The log files.
    pub logs: PathBuf,
    /// The user's own themes live under here.
    pub config: PathBuf,
}

impl Folders {
    /// Every folder under one root, as `ONSA_DATA_DIR` asks for.
    pub fn under(root: &Path) -> Self {
        Self {
            data: root.join("data"),
            cache: root.join("cache"),
            logs: root.join("logs"),
            config: root.join("config"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_root_holds_all_four() {
        let root = Path::new("オンサ テスト");
        let folders = Folders::under(root);
        assert_eq!(folders.data, root.join("data"));
        assert_eq!(folders.cache, root.join("cache"));
        assert_eq!(folders.logs, root.join("logs"));
        assert_eq!(folders.config, root.join("config"));
    }
}
