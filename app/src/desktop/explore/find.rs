//! The search for a date or a number.
use super::{card, same, MORE};
use crate::{
    calculation::Number,
    desktop::{
        appearance::{grouped, Palette, Theme},
        language::{Language, Message, Texts},
        App,
    },
    explore::{self, Refusal, Wanted},
};
use eframe::egui::{self, FontId, RichText, TextFormat, TextureHandle};
use std::sync::Arc;

/// Numbers that are nice to look for first.
const EXAMPLES: [&str; 4] = ["999999", "123456", "2026", "31.12.99"];
/// Digits shown on each side of the found number.
const MARGIN: usize = 180;

#[derive(Default)]
pub struct Find {
    text: String,
    /// Answer for the text and the number it was looked for in.
    answer: Option<(String, Arc<Number>, Answer)>,
    /// Which of the places is shown.
    chosen: usize,
    preview: Option<(Look, TextureHandle)>,
}

#[derive(Clone)]
enum Answer {
    Nothing,
    Refused(Refusal),
    Found {
        digits: String,
        places: Vec<usize>,
    },
    Missing {
        length: usize,
        others: Vec<(String, usize)>,
    },
}

/// Everything that changes the picture to share.
#[derive(Clone, PartialEq)]
struct Look {
    text: String,
    place: usize,
    theme: Theme,
    language: Language,
}

impl Find {
    fn update(&mut self, number: &Arc<Number>) {
        if let Some((text, known, _)) = &self.answer {
            if *text == self.text && same(Some(known), number) {
                return;
            }
        }
        let answer = match Wanted::parse(&self.text) {
            Err(refusal) => Answer::Refused(refusal),
            Ok(None) => Answer::Nothing,
            Ok(Some(wanted)) => {
                let places = explore::places(&number.decimals, &wanted.digits);
                if places.is_empty() {
                    Answer::Missing {
                        length: wanted.digits.len(),
                        others: wanted.others(&number.decimals),
                    }
                } else {
                    Answer::Found {
                        digits: wanted.digits,
                        places,
                    }
                }
            }
        };
        self.answer = Some((self.text.clone(), Arc::clone(number), answer));
        self.chosen = 0;
    }
    fn look_for(&mut self, text: &str) {
        self.text = text.into();
    }
}

impl App {
    pub(super) fn find_view(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: Palette,
        number: &Arc<Number>,
    ) {
        let t = self.language.texts();
        card(ui, p, |ui| {
            ui.label(RichText::new(t.find_label).strong());
            let field = egui::TextEdit::singleline(&mut self.explore.find.text)
                .font(FontId::proportional(26.0))
                .margin(egui::vec2(12.0, 8.0))
                .hint_text(RichText::new("31.12.1999").size(26.0));
            ui.add_sized([ui.available_width().min(420.0), 44.0], field);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(t.find_examples).size(12.0).color(p.muted));
                for example in EXAMPLES {
                    let label = RichText::new(example).size(12.0);
                    if ui
                        .selectable_label(self.explore.find.text == example, label)
                        .clicked()
                    {
                        self.explore.find.look_for(example);
                    }
                }
            });
        });
        self.explore.find.update(number);
        let Some((_, _, answer)) = self.explore.find.answer.clone() else {
            return;
        };
        let total = number.decimals.len();
        match answer {
            Answer::Nothing => {
                ui.label(RichText::new(basis(t, total)).color(p.muted));
            }
            Answer::Refused(refusal) => {
                let text = match refusal {
                    Refusal::NotDigits => Message::new(|t| t.find_wrong),
                    Refusal::TooLong => {
                        Message::new(|t| t.find_long).with("limit", explore::LONGEST)
                    }
                };
                ui.colored_label(p.error, text.text(t));
            }
            Answer::Found { digits, places } => self.found(ui, p, number, &digits, &places),
            Answer::Missing { length, others } => {
                card(ui, p, |ui| {
                    let nothing = Message::new(|t| t.find_nothing).with("digits", grouped(total));
                    ui.label(RichText::new(nothing.text(t)).size(20.0).strong());
                    let chance = percent(explore::chance(length, total));
                    let chance = Message::new(|t| t.find_chance).with("percent", chance);
                    ui.label(RichText::new(chance.text(t)).color(p.muted));
                    if !others.is_empty() {
                        ui.add_space(12.0);
                        ui.label(t.find_shorter);
                        ui.horizontal_wrapped(|ui| {
                            for (part, place) in &others {
                                let place = Message::new(|t| t.find_position)
                                    .with("position", grouped(*place));
                                let label = format!("{part} · {}", place.text(t));
                                if ui.button(label).clicked() {
                                    self.explore.find.look_for(part);
                                }
                            }
                        });
                    }
                    if total < MORE {
                        ui.add_space(12.0);
                        self.offer(ui, ctx, p, MORE);
                    }
                });
            }
        }
    }
    fn found(
        &mut self,
        ui: &mut egui::Ui,
        p: Palette,
        number: &Arc<Number>,
        digits: &str,
        places: &[usize],
    ) {
        let t = self.language.texts();
        let find = &mut self.explore.find;
        let place = places[find.chosen];
        card(ui, p, |ui| {
            let title = Message::new(|t| t.find_position).with("position", grouped(place));
            ui.label(RichText::new(title.text(t)).size(26.0).strong());
            let count = Message::new(|t| t.find_count)
                .with("digits", grouped(number.decimals.len()))
                .with("count", grouped(places.len()));
            ui.label(RichText::new(count.text(t)).color(p.muted));
            ui.add_space(12.0);
            digits_around(ui, p, number, place, digits.len());
            if places.len() > 1 {
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    let back = egui::Button::new(t.find_previous);
                    if ui.add_enabled(find.chosen > 0, back).clicked() {
                        find.chosen -= 1;
                    }
                    let next = egui::Button::new(t.find_next);
                    if ui
                        .add_enabled(find.chosen + 1 < places.len(), next)
                        .clicked()
                    {
                        find.chosen += 1;
                    }
                    let counter =
                        format!("{} / {}", grouped(find.chosen + 1), grouped(places.len()));
                    ui.label(RichText::new(counter).color(p.muted));
                });
            }
        });
        self.share(ui, p, number, digits, place);
    }
    fn share(
        &mut self,
        ui: &mut egui::Ui,
        p: Palette,
        number: &Arc<Number>,
        digits: &str,
        place: usize,
    ) {
        let t = self.language.texts();
        let theme = self.preferences.theme;
        let look = Look {
            text: self.explore.find.text.trim().to_string(),
            place,
            theme,
            language: self.language,
        };
        let picture = || {
            super::card::draw(&super::card::Card {
                title: &look.text,
                line: &Message::new(|t| t.share_line)
                    .with("position", grouped(place))
                    .text(t),
                around: explore::around(&number.decimals, place, digits.len(), 60),
                language: look.language,
                palette: theme.palette(),
            })
        };
        let find = &mut self.explore.find;
        if find
            .preview
            .as_ref()
            .is_none_or(|(known, _)| *known != look)
        {
            find.preview = picture().map(|pixels| {
                let image = super::picture::to_image(&pixels);
                let options = egui::TextureOptions::LINEAR;
                (
                    look.clone(),
                    ui.ctx().load_texture("pi-card", image, options),
                )
            });
        }
        let preview = find.preview.as_ref().map(|(_, texture)| texture.clone());
        let save = card(ui, p, |ui| {
            ui.label(RichText::new(t.share_title).size(18.0).strong());
            ui.add_space(8.0);
            if let Some(texture) = preview {
                let width = ui.available_width().min(520.0);
                let size = egui::vec2(width, width * super::card::HEIGHT / super::card::WIDTH);
                ui.add(egui::Image::new((texture.id(), size)).corner_radius(12));
            }
            ui.add_space(8.0);
            ui.button(t.save_picture).clicked()
        });
        if save {
            let name = format!("pi-{digits}.png");
            self.save_picture(&name, || picture()?.encode_png().ok());
        }
    }
}

fn basis(t: &Texts, digits: usize) -> String {
    Message::new(|t| t.explore_basis)
        .with("digits", grouped(digits))
        .text(t)
}

/// 63, 9.5 or 0.01: as many places as it takes to see a small chance.
fn percent(chance: f64) -> String {
    let percent = chance * 100.0;
    match percent {
        10.0.. => format!("{percent:.0}"),
        1.0.. => format!("{percent:.1}"),
        0.001.. => format!("{percent:.3}"),
        _ => "< 0.001".into(),
    }
}

fn digits_around(ui: &mut egui::Ui, p: Palette, number: &Number, place: usize, length: usize) {
    let [before, found, after] = explore::around(&number.decimals, place, length, MARGIN);
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = ui.available_width();
    job.wrap.break_anywhere = true;
    let format = |color, background| TextFormat {
        font_id: FontId::monospace(18.0),
        color,
        background,
        line_height: Some(28.0),
        ..Default::default()
    };
    let start = if before.len() + 1 == place {
        "3."
    } else {
        "…"
    };
    let clear = egui::Color32::TRANSPARENT;
    job.append(start, 0.0, format(p.muted, clear));
    job.append(before, 0.0, format(p.muted, clear));
    job.append(found, 0.0, format(egui::Color32::WHITE, p.primary_button));
    job.append(after, 0.0, format(p.muted, clear));
    job.append("…", 0.0, format(p.muted, clear));
    ui.add(egui::Label::new(job).wrap().selectable(true));
}

#[cfg(test)]
mod tests {
    use super::percent;

    #[test]
    fn small_chances_are_not_shown_as_zero() {
        for (chance, text) in [
            (1.0, "100"),
            (0.632, "63"),
            (0.0952, "9.5"),
            (0.0001, "0.010"),
            (1e-9, "< 0.001"),
        ] {
            assert_eq!(percent(chance), text);
        }
    }
}
