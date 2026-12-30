//! Languages of the window. To add one: a file like `en.rs`, terms in `assets/terms`, a line in
//! `Language`, and glyphs with `tools/subset_fonts.py` if the script is new.
mod de;
mod en;
mod es;
mod fr;
mod hi;
mod ja;
mod ko;
mod pt;
mod ru;
mod texts;
mod uk;
mod zh;

pub use texts::Texts;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    English,
    Spanish,
    Portuguese,
    German,
    French,
    Korean,
    Japanese,
    Chinese,
    Hindi,
    Ukrainian,
    Russian,
}

impl Language {
    pub const ALL: [Self; 11] = [
        Self::English,
        Self::Spanish,
        Self::Portuguese,
        Self::German,
        Self::French,
        Self::Korean,
        Self::Japanese,
        Self::Chinese,
        Self::Hindi,
        Self::Ukrainian,
        Self::Russian,
    ];

    /// The code of ISO 639-1, also the word in the settings file.
    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es",
            Self::Portuguese => "pt",
            Self::German => "de",
            Self::French => "fr",
            Self::Korean => "ko",
            Self::Japanese => "ja",
            Self::Chinese => "zh",
            Self::Hindi => "hi",
            Self::Ukrainian => "uk",
            Self::Russian => "ru",
        }
    }
    /// The language names itself, so its speakers find it in a list they cannot read.
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Spanish => "Español",
            Self::Portuguese => "Português",
            Self::German => "Deutsch",
            Self::French => "Français",
            Self::Korean => "한국어",
            Self::Japanese => "日本語",
            Self::Chinese => "简体中文",
            Self::Hindi => "हिन्दी",
            Self::Ukrainian => "Українська",
            Self::Russian => "Русский",
        }
    }
    pub fn texts(self) -> &'static Texts {
        match self {
            Self::English => &en::TEXTS,
            Self::Spanish => &es::TEXTS,
            Self::Portuguese => &pt::TEXTS,
            Self::German => &de::TEXTS,
            Self::French => &fr::TEXTS,
            Self::Korean => &ko::TEXTS,
            Self::Japanese => &ja::TEXTS,
            Self::Chinese => &zh::TEXTS,
            Self::Hindi => &hi::TEXTS,
            Self::Ukrainian => &uk::TEXTS,
            Self::Russian => &ru::TEXTS,
        }
    }
    /// Understands `de`, `de-AT` and `de_AT.UTF-8`.
    pub fn parse(locale: &str) -> Option<Self> {
        let code = locale.split(['-', '_', '.', '@']).next()?;
        Self::ALL
            .into_iter()
            .find(|language| language.code().eq_ignore_ascii_case(code))
    }
    /// The first language of the user's system that the program speaks, otherwise English.
    pub fn of_system() -> Self {
        Self::first_known(sys_locale::get_locales())
    }
    fn first_known(locales: impl Iterator<Item = String>) -> Self {
        locales
            .filter_map(|locale| Self::parse(&locale))
            .next()
            .unwrap_or_default()
    }
}

/// A text with values, kept without a language: it follows the language chosen later.
#[derive(Clone)]
pub struct Message {
    text: fn(&Texts) -> &'static str,
    values: Vec<(&'static str, String)>,
}

impl Message {
    pub fn new(text: fn(&Texts) -> &'static str) -> Self {
        Self {
            text,
            values: Vec::new(),
        }
    }
    pub fn with(mut self, name: &'static str, value: impl ToString) -> Self {
        self.values.push((name, value.to_string()));
        self
    }
    pub fn text(&self, texts: &Texts) -> String {
        fill((self.text)(texts), &self.values)
    }
}

impl std::fmt::Debug for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text(&en::TEXTS))
    }
}

impl PartialEq for Message {
    fn eq(&self, other: &Self) -> bool {
        self.text(&en::TEXTS) == other.text(&en::TEXTS)
    }
}

/// Puts the values in place of their names in braces.
fn fill(text: &str, values: &[(&str, String)]) -> String {
    let mut result = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{') {
        result.push_str(before);
        let (name, after) = after.split_once('}').unwrap_or((after, ""));
        if let Some((_, value)) = values.iter().find(|(known, _)| *known == name) {
            result.push_str(value);
        }
        rest = after;
    }
    result + rest
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui;

    /// Names in braces, sorted. The whole constant is read through its source file.
    fn sources() -> [(Language, &'static str); 11] {
        [
            (Language::English, include_str!("en.rs")),
            (Language::Spanish, include_str!("es.rs")),
            (Language::Portuguese, include_str!("pt.rs")),
            (Language::German, include_str!("de.rs")),
            (Language::French, include_str!("fr.rs")),
            (Language::Korean, include_str!("ko.rs")),
            (Language::Japanese, include_str!("ja.rs")),
            (Language::Chinese, include_str!("zh.rs")),
            (Language::Hindi, include_str!("hi.rs")),
            (Language::Ukrainian, include_str!("uk.rs")),
            (Language::Russian, include_str!("ru.rs")),
        ]
    }
    fn placeholders(source: &str) -> Vec<(String, Vec<String>)> {
        let mut found = Vec::new();
        let body = source.split_once("Texts {").expect("constant").1;
        let mut key = String::new();
        for line in body.lines() {
            if let Some((name, _)) = line.trim().split_once(':') {
                if line.starts_with("    ") && !line.starts_with("     ") {
                    key = name.to_string();
                }
            }
            let mut names: Vec<String> = line
                .split('{')
                .skip(1)
                .filter_map(|part| part.split_once('}').map(|(name, _)| name.to_string()))
                .collect();
            names.sort();
            if !names.is_empty() {
                found.push((key.clone(), names));
            }
        }
        found
    }

    #[test]
    fn translations_keep_the_same_values() {
        let expected = placeholders(sources()[0].1);
        assert!(expected.len() > 20);
        for (language, source) in sources() {
            assert_eq!(placeholders(source), expected, "{language:?}");
        }
    }
    #[test]
    fn every_letter_of_every_language_can_be_drawn() {
        for (language, source) in sources() {
            let context = egui::Context::default();
            super::super::fonts::apply(&context, language);
            // Fonts are ready after the first frame.
            let _ = context.run_ui(egui::RawInput::default(), |_| {});
            let names: String = Language::ALL.map(Language::name).concat();
            let missing: String = (source.to_string() + language.texts().terms_text + &names)
                .chars()
                .filter(|letter| !letter.is_control() && !letter.is_whitespace())
                .filter(|letter| {
                    !context.fonts_mut(|fonts| {
                        fonts.has_glyph(&egui::FontId::proportional(14.0), *letter)
                    })
                })
                .collect();
            assert_eq!(missing, "", "{language:?}: run tools/subset_fonts.py");
        }
    }
    #[test]
    fn the_language_of_the_system_is_recognised() {
        for (locale, language) in [
            ("de-AT", Some(Language::German)),
            ("pt_BR.UTF-8", Some(Language::Portuguese)),
            ("zh-Hans-CN", Some(Language::Chinese)),
            ("UK", Some(Language::Ukrainian)),
            ("C", None),
            ("", None),
            ("eng", None),
        ] {
            assert_eq!(Language::parse(locale), language, "{locale}");
        }
        let first = |list: &[&str]| Language::first_known(list.iter().map(|l| l.to_string()));
        assert_eq!(first(&["it-IT", "fr-FR", "en-US"]), Language::French);
        assert_eq!(first(&["it-IT"]), Language::English);
        assert_eq!(first(&[]), Language::English);
    }
    #[test]
    fn values_are_filled_in_once() {
        let message = Message::new(|t| t.error_no_file)
            .with("version", "1.2.3")
            .with("system", "{version}");
        let text = message.text(Language::English.texts());
        assert!(text.contains("1.2.3") && text.contains("({version})"));
    }
}
