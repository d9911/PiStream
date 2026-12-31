//! Fonts for the languages that the built-in font of egui does not cover.
//! The files hold only the letters used in the translations, see `tools/subset_fonts.py`.
use super::language::Language;
use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontTweak};
use resvg::usvg::fontdb;
use std::sync::Arc;

const EXTRA: [(Language, &[u8]); 4] = [
    (
        Language::Chinese,
        include_bytes!("../../assets/fonts/chinese.otf"),
    ),
    (
        Language::Japanese,
        include_bytes!("../../assets/fonts/japanese.otf"),
    ),
    (
        Language::Korean,
        include_bytes!("../../assets/fonts/korean.otf"),
    ),
    (
        Language::Hindi,
        include_bytes!("../../assets/fonts/hindi.ttf"),
    ),
];

/// The built-in font draws π like the Cyrillic letter "п".
const PI: &[u8] = include_bytes!("../../assets/fonts/pi.ttf");

/// Chinese and Japanese draw some shared characters differently: the chosen language wins.
fn ordered(language: Language) -> [(Language, &'static [u8]); 4] {
    let mut order = EXTRA;
    order.sort_by_key(|(of, _)| *of != language);
    order
}

/// The same fonts for pictures that are saved to a file.
pub fn for_pictures(language: Language) -> fontdb::Database {
    let mut fonts = fontdb::Database::new();
    let own = FontDefinitions::default();
    // The first font that knows a letter wins, so the order is that of the window.
    let mut names = own.families[&FontFamily::Proportional].clone();
    names.extend(own.families[&FontFamily::Monospace].clone());
    names.dedup();
    for font in names.iter().filter_map(|name| own.font_data.get(name)) {
        fonts.load_font_data(font.font.to_vec());
    }
    for (_, data) in ordered(language) {
        fonts.load_font_data(data.to_vec());
    }
    fonts.load_font_data(PI.to_vec());
    fonts
}

pub fn apply(ctx: &egui::Context, language: Language) {
    let mut fonts = FontDefinitions::default();
    for (of, data) in ordered(language) {
        let name = of.code().to_string();
        let mut font = FontData::from_static(data);
        if of == Language::Hindi {
            // Its marks above the letters need more room than a line of this size has.
            font = font.tweak(FontTweak {
                scale: 0.95,
                y_offset_factor: 0.12,
                ..Default::default()
            });
        }
        fonts.font_data.insert(name.clone(), Arc::new(font));
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            fonts.families.entry(family).or_default().push(name.clone());
        }
    }
    fonts
        .font_data
        .insert("pi".into(), Arc::new(FontData::from_static(PI)));
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "pi".into());
    ctx.set_fonts(fonts);
}
