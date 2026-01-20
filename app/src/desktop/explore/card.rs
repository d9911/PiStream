//! A small picture to share: the number, its place in π and the digits around it.
use crate::desktop::{appearance::Palette, fonts, language::Language};
use eframe::egui::Color32;
use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg,
};

pub const WIDTH: f32 = 1200.0;
pub const HEIGHT: f32 = 630.0;
/// Ubuntu draws π like the Cyrillic letter "п", so this letter has a font of its own.
const PI: &str = "Noto Sans Light";
/// Digits in one row of the background.
const ROW: usize = 27;

pub struct Card<'a> {
    pub title: &'a str,
    pub line: &'a str,
    /// Digits before the number, the number and the digits after it.
    pub around: [&'a str; 3],
    pub language: Language,
    pub palette: Palette,
}

/// Reads SVG with the fonts of the window.
struct Reader {
    options: usvg::Options,
    font: usvg::FontdbResolver,
}

impl Reader {
    fn tree(&self, svg: &str) -> Option<usvg::Tree> {
        let resolvers = usvg::Resolvers {
            font: &self.font,
            ..Default::default()
        };
        usvg::Tree::from_str(svg, &self.options, &resolvers).ok()
    }
    /// How far the next letter stands from the beginning of the text.
    fn advance(&self, text: &str, size: f32, font: &str) -> f32 {
        let right = |text: String| {
            let text = line(0.0, 100.0, size, font, "#000", &text);
            let tree = self.tree(&document(&text));
            let area = tree.and_then(|tree| tree.root().abs_bounding_box());
            area.map_or(0.0, |area| area.right())
        };
        right(format!("{text}x")) - right("x".into())
    }
}

pub fn draw(card: &Card<'_>) -> Option<Pixmap> {
    let language = card.language;
    let reader = Reader {
        options: usvg::Options {
            font_family: "Ubuntu".into(),
            ..Default::default()
        },
        font: usvg::FontdbResolver::new(move || fonts::for_pictures(language)),
    };
    let tree = reader.tree(&svg(card, &reader))?;
    let mut picture = Pixmap::new(WIDTH as u32, HEIGHT as u32)?;
    resvg::render(&tree, Transform::identity(), &mut picture.as_mut());
    Some(picture)
}

fn document(content: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}">{content}</svg>"#
    )
}

fn line(x: f32, y: f32, size: f32, font: &str, fill: &str, text: &str) -> String {
    let text = escape(text);
    format!(
        r#"<text x="{x}" y="{y}" font-size="{size}" font-family="{font}" font-weight="300" fill="{fill}" xml:space="preserve">{text}</text>"#
    )
}

fn svg(card: &Card<'_>, reader: &Reader) -> String {
    const LEFT: f32 = 80.0;
    let color = |c: Color32| format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b());
    let p = card.palette;
    let (canvas, ink, muted) = (color(p.canvas), color(p.ink), color(p.muted));
    let (accent, pale) = (color(p.primary_button), color(p.border));
    // The title and the line shrink instead of leaving the picture.
    let fit = |text: &str, size: f32| {
        let parts = runs(text).into_iter();
        let length: f32 = parts
            .map(|(part, font)| reader.advance(part, size, font))
            .sum();
        size * ((WIDTH - 2.0 * LEFT) / length.max(1.0)).min(1.0)
    };
    let mut content = format!(r#"<rect width="100%" height="100%" fill="{canvas}"/>"#);
    content += &rows(card.around, &accent, &pale);
    content += &format!(r#"<rect y="604" width="100%" height="26" fill="{accent}"/>"#);
    let size = fit(card.title, 118.0);
    content += &line(LEFT, 170.0, size, "Ubuntu", &ink, card.title);
    let size = fit(card.line, 44.0);
    let mut x = LEFT;
    for (part, font) in runs(card.line) {
        content += &line(x, 246.0, size, font, &muted, part);
        x += reader.advance(part, size, font);
    }
    let project = "PiStreamTerminal · github.com/d9911/PiStream";
    content += &line(LEFT, 562.0, 28.0, "Ubuntu", &muted, project);
    content += &line(1078.0, 562.0, 70.0, PI, &accent, "π");
    document(&content)
}

/// Parts of the text with the font for each of them. Ubuntu has no letters of Asia, but the reader
/// finds Chinese, Japanese and Korean ones by itself.
fn runs(text: &str) -> Vec<(&str, &'static str)> {
    let font = |letter: char| match letter {
        'π' => PI,
        '\u{900}'..='\u{97f}' => "Noto Sans Devanagari",
        _ => "Ubuntu",
    };
    let mut runs = Vec::new();
    let mut start = 0;
    for (end, letter) in text.char_indices().chain([(text.len(), '\0')]) {
        let Some(first) = text[start..].chars().next() else {
            break;
        };
        if end > start && (end == text.len() || font(letter) != font(first)) {
            runs.push((&text[start..end], font(first)));
            start = end;
        }
    }
    runs
}

/// Three rows of digits with the found ones in the middle row, or as many as a long number takes.
fn rows(around: [&str; 3], accent: &str, pale: &str) -> String {
    const STEP: f32 = 38.8;
    let [before, found, after] = around;
    let left = ROW.saturating_sub(found.len()) / 2;
    let lead = (ROW + left).min(before.len());
    let shown: Vec<char> = before[before.len() - lead..]
        .chars()
        .chain(found.chars())
        .chain(after.chars())
        .take(ROW * 3)
        .collect();
    let marked = lead..lead + found.len();
    // Near the start of π there are fewer digits before the number: the rows begin later.
    let mut result = String::from(r#"<g font-family="Hack" font-size="46" text-anchor="middle">"#);
    for (index, digit) in shown.iter().enumerate() {
        let x = 80.0 + STEP * ((index % ROW) as f32 + 0.5);
        let y = 338.0 + 62.0 * (index / ROW) as f32;
        let fill = if marked.contains(&index) {
            accent
        } else {
            pale
        };
        result += &format!(r#"<text x="{x}" y="{y}" fill="{fill}">{digit}</text>"#);
    }
    result + "</g>"
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop::appearance::Theme;

    #[test]
    fn letters_keep_their_order_and_get_their_fonts() {
        let text = "π में 3";
        let parts = runs(text);
        assert_eq!(
            parts.iter().map(|(part, _)| *part).collect::<String>(),
            text
        );
        assert_eq!(parts[0], ("π", PI));
        assert_eq!(parts[2], ("में", "Noto Sans Devanagari"));
        assert_eq!(runs(""), []);
    }
    #[test]
    fn the_card_is_drawn_for_short_and_long_numbers() {
        let long = "1".repeat(40);
        for (title, around) in [
            (
                "14",
                [
                    "",
                    "14",
                    "15926535897932384626433832795028841971693993751058209",
                ],
            ),
            (long.as_str(), ["12345", long.as_str(), "67890"]),
        ] {
            for theme in [Theme::Light, Theme::Dark] {
                let palette = theme.palette();
                let card = Card {
                    title,
                    line: "position 1 <&> π",
                    around,
                    language: Language::Hindi,
                    palette,
                };
                let picture = draw(&card).expect("valid SVG");
                let has = |color: Color32| {
                    let wanted = [color.r(), color.g(), color.b()];
                    let mut pixels = picture.pixels().iter().take(1200 * 600);
                    pixels.any(|p| [p.red(), p.green(), p.blue()] == wanted)
                };
                // The found digits and the title are visible, not only the background.
                assert!(has(palette.primary_button) && has(palette.ink), "{title}");
            }
        }
    }
}
