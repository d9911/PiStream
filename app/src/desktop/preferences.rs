//! The few choices the program remembers between starts. The file is plain text: `name=value`.
use super::{appearance::Theme, folder, language::Language, schedule::Frequency};
use std::{fs, io, path::Path};

use folder::NO_FOLDER;

const FILE: &str = "settings";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Preferences {
    pub theme: Theme,
    /// Nothing chosen: the language of the system.
    pub language: Option<Language>,
    /// How often the program looks for updates by itself.
    pub updates: Frequency,
    /// Time of the last answer from GitHub, in seconds since 1970.
    pub updates_checked: Option<u64>,
}

impl Preferences {
    pub fn load() -> Self {
        folder::settings()
            .and_then(|folder| fs::read_to_string(folder.join(FILE)).ok())
            .map(|text| Self::parse(&text))
            .unwrap_or_default()
    }
    /// Damaged or unknown values keep their defaults, and the default is no requests.
    fn parse(text: &str) -> Self {
        let mut preferences = Self::default();
        for (name, value) in text.lines().filter_map(|line| line.split_once('=')) {
            let value = value.trim();
            match name.trim() {
                "theme" => preferences.theme = Theme::parse(value).unwrap_or_default(),
                "language" => preferences.language = Language::parse(value),
                "updates" => preferences.updates = Frequency::parse(value).unwrap_or_default(),
                "updates-checked" => preferences.updates_checked = value.parse().ok(),
                _ => {}
            }
        }
        preferences
    }
    fn text(&self) -> String {
        let mut text = format!(
            "theme={}\nupdates={}\n",
            self.theme.name(),
            self.updates.name()
        );
        if let Some(language) = self.language {
            text.push_str(&format!("language={}\n", language.code()));
        }
        if let Some(time) = self.updates_checked {
            text.push_str(&format!("updates-checked={time}\n"));
        }
        text
    }
    pub fn save(&self) -> io::Result<()> {
        let folder = folder::settings().ok_or_else(|| io::Error::other(NO_FOLDER))?;
        self.save_in(&folder)
    }
    fn save_in(&self, folder: &Path) -> io::Result<()> {
        fs::create_dir_all(folder)?;
        fs::write(folder.join(FILE), self.text())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_are_remembered() {
        let folder = std::env::temp_dir().join(format!("pistream-settings-{}", std::process::id()));
        for theme in [Theme::Light, Theme::Dark] {
            for updates in Frequency::ALL {
                for (language, updates_checked) in
                    [(None, None), (Some(Language::Hindi), Some(2_000_000_000))]
                {
                    let saved = Preferences {
                        theme,
                        language,
                        updates,
                        updates_checked,
                    };
                    saved.save_in(&folder).expect("saved");
                    let text = fs::read_to_string(folder.join(FILE)).expect("file");
                    assert_eq!(Preferences::parse(&text), saved);
                }
            }
        }
        fs::remove_dir_all(folder).expect("cleanup");
    }
    #[test]
    fn damaged_settings_mean_no_requests() {
        for text in ["", "updates", "updates=", "updates=often", "{}", "=\n=="] {
            assert_eq!(Preferences::parse(text).updates, Frequency::Never, "{text}");
        }
        let mixed = Preferences::parse("theme=dark\r\nnew-choice=1\r\nupdates=weekly\r\n");
        assert_eq!(
            (mixed.theme, mixed.updates),
            (Theme::Dark, Frequency::Weekly)
        );
    }
}
