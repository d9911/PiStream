//! Appearance: the theme and the language.
use super::card;
use crate::desktop::{
    appearance::{Palette, Theme},
    fonts,
    language::Language,
    App,
};
use eframe::egui::{self, Rect, RichText, Sense, Stroke, StrokeKind};

impl App {
    pub(super) fn look_section(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let t = self.language.texts();
        card(ui, p, t.appearance, |ui| self.theme_choice(ui, ctx, p));
        card(ui, p, t.language, |ui| self.language_list(ui));
    }
    /// The globe and the names of the languages in themselves help those who cannot read the rest.
    pub(in crate::desktop) fn language_choice(&mut self, ui: &mut egui::Ui, id: &str) {
        let t = self.language.texts();
        let old = self.preferences.language;
        egui::ComboBox::from_id_salt(id)
            .selected_text(format!("🌐 {}", self.language.name()))
            .height(480.0)
            .show_ui(ui, |ui| {
                let system = format!("🌐 {}", t.language_system);
                ui.selectable_value(&mut self.preferences.language, None, system);
                for language in Language::ALL {
                    let chosen = &mut self.preferences.language;
                    ui.selectable_value(chosen, Some(language), language.name());
                }
            });
        if old != self.preferences.language {
            self.follow_language(ui.ctx());
        }
    }
    fn language_list(&mut self, ui: &mut egui::Ui) {
        let system = format!("🌐 {}", self.language.texts().language_system);
        let old = self.preferences.language;
        ui.horizontal_wrapped(|ui| {
            let chosen = &mut self.preferences.language;
            ui.selectable_value(chosen, None, system);
            for language in Language::ALL {
                ui.selectable_value(chosen, Some(language), language.name());
            }
        });
        if old != self.preferences.language {
            self.follow_language(ui.ctx());
        }
    }
    fn follow_language(&mut self, ctx: &egui::Context) {
        let chosen = self.preferences.language;
        self.language = chosen.unwrap_or_else(Language::of_system);
        fonts::apply(ctx, self.language);
        self.save_preferences();
    }
    fn theme_choice(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let t = self.language.texts();
        let old = self.preferences.theme;
        ui.horizontal(|ui| {
            for theme in [Theme::Light, Theme::Dark] {
                let selected = self.preferences.theme == theme;
                if theme_picture(ui, theme, theme.title(t), selected, p).clicked() {
                    self.preferences.theme = theme;
                }
                ui.add_space(8.0);
            }
        });
        if old != self.preferences.theme {
            self.preferences.theme.apply(ctx);
            self.save_preferences();
        }
    }
}

/// A small window in the colors of the theme with the name below.
fn theme_picture(
    ui: &mut egui::Ui,
    theme: Theme,
    title: &str,
    selected: bool,
    p: Palette,
) -> egui::Response {
    ui.vertical(|ui| {
        let (area, response) = ui.allocate_exact_size(egui::vec2(176.0, 108.0), Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, selected, title)
        });
        let own = theme.palette();
        let at = |x: f32, y: f32, width: f32, height: f32| {
            Rect::from_min_size(area.min + egui::vec2(x, y), egui::vec2(width, height))
        };
        let painter = ui.painter();
        painter.rect_filled(area, 12.0, own.canvas);
        painter.rect_filled(at(14.0, 14.0, 12.0, 12.0), 4.0, own.accent);
        painter.rect_filled(at(32.0, 17.0, 52.0, 6.0), 3.0, own.ink);
        painter.rect_filled(at(14.0, 38.0, 52.0, 56.0), 6.0, own.soft);
        painter.rect_filled(at(21.0, 48.0, 30.0, 5.0), 2.0, own.muted);
        painter.rect_filled(at(21.0, 76.0, 38.0, 10.0), 4.0, own.primary_button);
        painter.rect_filled(at(76.0, 38.0, 86.0, 56.0), 6.0, own.soft);
        for (row, width) in [66.0, 66.0, 40.0].into_iter().enumerate() {
            let y = 50.0 + 12.0 * row as f32;
            painter.rect_filled(at(86.0, y, width, 5.0), 2.0, own.ink);
        }
        let edge = if selected {
            Stroke::new(2.0, p.accent)
        } else if response.hovered() || response.has_focus() {
            Stroke::new(1.5, p.ink)
        } else {
            Stroke::new(1.0, p.border)
        };
        painter.rect_stroke(area, 12.0, edge, StrokeKind::Outside);
        let title = RichText::new(title);
        ui.label(if selected {
            title.strong()
        } else {
            title.color(p.muted)
        });
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    })
    .inner
}
