//! How often each digit appears, and the longest row of one digit.
use super::{card, same};
use crate::{
    calculation::Number,
    desktop::{
        appearance::{grouped, Palette},
        language::{Message, Texts},
    },
    explore::Statistics,
};
use eframe::egui::{self, FontId, RichText, Sense};
use std::sync::Arc;

#[derive(Default)]
pub struct Table {
    ready: Option<(Arc<Number>, Statistics)>,
}

impl Table {
    pub fn show(&mut self, ui: &mut egui::Ui, p: Palette, t: &Texts, number: &Arc<Number>) {
        if !same(self.ready.as_ref().map(|(known, _)| known), number) {
            let statistics = Statistics::of(&number.decimals);
            self.ready = Some((Arc::clone(number), statistics));
        }
        let Some((_, statistics)) = &self.ready else {
            return;
        };
        card(ui, p, |ui| {
            ui.label(RichText::new(t.statistics_counts).size(18.0).strong());
            ui.add_space(8.0);
            chart(ui, p, &statistics.counts, number.decimals.len());
            ui.add_space(8.0);
            ui.label(RichText::new(t.statistics_note).size(12.0).color(p.muted));
        });
        let run = statistics.run;
        card(ui, p, |ui| {
            ui.label(RichText::new(t.statistics_run).size(18.0).strong());
            ui.add_space(4.0);
            let digits = char::from(b'0' + run.digit).to_string().repeat(run.length);
            ui.label(RichText::new(digits).monospace().size(30.0).color(p.accent));
            let place = Message::new(|t| t.find_position).with("position", grouped(run.place));
            ui.label(place.text(t));
        });
    }
}

/// Bars start at zero, so their lengths can be compared honestly.
fn chart(ui: &mut egui::Ui, p: Palette, counts: &[usize; 10], total: usize) {
    const ROW: f32 = 26.0;
    const DIGIT: f32 = 28.0;
    const VALUES: f32 = 170.0;
    let most = *counts.iter().max().unwrap_or(&1);
    let size = egui::vec2(ui.available_width(), ROW * 10.0);
    let (area, response) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    let full = (area.width() - DIGIT - VALUES).max(20.0);
    let mut spoken = Vec::new();
    for (digit, count) in counts.iter().enumerate() {
        let middle = area.top() + ROW * (digit as f32 + 0.5);
        let share = *count as f64 / total.max(1) as f64 * 100.0;
        let left = area.left() + DIGIT;
        let length = full * *count as f32 / most.max(1) as f32;
        let bar = egui::Rect::from_min_max(
            egui::pos2(left, middle - 8.0),
            egui::pos2(left + length, middle + 8.0),
        );
        painter.rect_filled(bar, 4.0, p.accent);
        painter.text(
            egui::pos2(area.left() + 4.0, middle),
            egui::Align2::LEFT_CENTER,
            digit,
            FontId::monospace(17.0),
            p.ink,
        );
        let value = format!("{} · {share:.2} %", grouped(*count));
        painter.text(
            egui::pos2(area.right(), middle),
            egui::Align2::RIGHT_CENTER,
            &value,
            FontId::proportional(13.0),
            p.ink,
        );
        spoken.push(format!("{digit}: {value}"));
    }
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Label, true, spoken.join(", "))
    });
}
