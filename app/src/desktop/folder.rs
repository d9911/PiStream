//! The folder of the user where the program keeps its few settings.
use std::{env, path::PathBuf};

/// A system message, like the other reasons why a file cannot be written.
pub const NO_FOLDER: &str = "no settings folder";

pub fn settings() -> Option<PathBuf> {
    let variable = |name| {
        env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if cfg!(target_os = "windows") {
        variable("LOCALAPPDATA").map(|p| p.join("PiStreamTerminal"))
    } else if cfg!(target_os = "macos") {
        variable("HOME").map(|p| p.join("Library/Application Support/PiStreamTerminal"))
    } else {
        variable("XDG_CONFIG_HOME")
            .or_else(|| variable("HOME").map(|p| p.join(".config")))
            .map(|p| p.join("pistreamterminal"))
    }
}
