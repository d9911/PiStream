//! Terms of use: shown once, before the first computation. The Windows installer asks the same
//! question and leaves the same mark, so its users do not answer twice.
use std::{env, fs, io, path::PathBuf};

pub const TEXT: &str = include_str!("../../packaging/terms/ru.txt");
/// Raise this number when the meaning of the terms changes: the question is then asked again.
const VERSION: &str = include_str!("../../packaging/terms/version.txt");
const MARK: &str = "accepted-terms";

fn folder() -> Option<PathBuf> {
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

fn accepted_in(folder: &std::path::Path) -> bool {
    fs::read_to_string(folder.join(MARK)).is_ok_and(|mark| mark.trim() == VERSION.trim())
}

pub fn accepted() -> bool {
    folder().is_some_and(|folder| accepted_in(&folder))
}

pub fn accept() -> io::Result<()> {
    let folder = folder().ok_or_else(|| io::Error::other("папка настроек не найдена"))?;
    accept_in(&folder)
}

fn accept_in(folder: &std::path::Path) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    fs::write(folder.join(MARK), VERSION)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn consent_is_remembered_until_the_terms_change() {
        let folder = env::temp_dir().join(format!("pistream-terms-{}", std::process::id()));
        assert!(!accepted_in(&folder));
        accept_in(&folder).expect("mark is written");
        assert!(accepted_in(&folder));
        fs::write(folder.join(MARK), "0").expect("older mark");
        assert!(!accepted_in(&folder));
        fs::remove_dir_all(folder).expect("cleanup");
    }
}
