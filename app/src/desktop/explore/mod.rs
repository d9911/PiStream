//! The page where the digits of π are used: a search, statistics and pictures.
mod card;
mod drawing;
mod find;
mod picture;
mod statistics;

use super::{
    appearance::{grouped, primary, Palette},
    language::{Message, Texts},
    App,
};
use crate::{calculation::Number, Algorithm};
use drawing::Drawing;
use eframe::egui::{self, RichText};
use find::Find;
use std::{path::PathBuf, sync::Arc};

/// Enough for a date without the century in most cases, and ready at once.
const FIRST: usize = 1_000_000;
/// Offered when the first million was not enough.
const MORE: usize = 10_000_000;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum View {
    #[default]
    Find,
    Statistics,
    Drawing,
}

#[derive(Default)]
pub struct Explore {
    view: View,
    find: Find,
    drawing: Drawing,
    statistics: statistics::Table,
}

impl App {
    pub(super) fn explore_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let t = self.language.texts();
        ui.set_min_width(ui.available_width());
        ui.heading(t.explore_title);
        ui.add_space(4.0);
        ui.label(RichText::new(t.explore_note).color(p.muted));
        ui.add_space(16.0);
        ui.horizontal_wrapped(|ui| {
            for (view, label) in [
                (View::Find, t.find),
                (View::Statistics, t.statistics),
                (View::Drawing, t.drawing),
            ] {
                ui.selectable_value(&mut self.explore.view, view, label);
            }
        });
        ui.add_space(12.0);
        if self.session.is_some() {
            card(ui, p, |ui| self.progress(ui, p));
        }
        let Some(number) = self.current.as_ref().and_then(|r| r.number.clone()) else {
            if self.session.is_none() {
                card(ui, p, |ui| {
                    ui.label(t.explore_empty);
                    ui.add_space(8.0);
                    self.offer(ui, ctx, p, FIRST);
                });
            }
            return;
        };
        match self.explore.view {
            View::Find => self.find_view(ui, ctx, p, &number),
            View::Statistics => self.explore.statistics.show(ui, p, t, &number),
            View::Drawing => self.drawing_view(ui, p, &number),
        }
    }
    /// A button that computes digits with the fastest algorithm and stays on this page.
    fn offer(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette, digits: usize) {
        let label = Message::new(|t| t.explore_compute).with("digits", grouped(digits));
        let label = label.text(self.language.texts());
        let free = self.session.is_none();
        if ui.add_enabled(free, primary(&label, p)).clicked() {
            self.algorithm = Algorithm::ChudnovskyBinarySplitting;
            self.digits = digits.to_string();
            self.start(ctx);
        }
    }
    /// Asks where to put a PNG file and writes it there.
    fn save_picture(&mut self, name: &str, picture: impl FnOnce() -> Option<Vec<u8>>) {
        let Some(path) = ask_path(self.language.texts(), name) else {
            return;
        };
        let saved = picture()
            .ok_or_else(|| std::io::Error::other("PNG"))
            .and_then(|data| std::fs::write(&path, data));
        match saved {
            Ok(()) => self.status = Message::new(|t| t.status_saved).with("path", path.display()),
            Err(e) => self.status = Message::new(|t| t.error_save).with("error", e),
        }
    }
}

fn ask_path(t: &Texts, name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title(t.save_picture)
        .set_file_name(name)
        .add_filter(t.picture_file, &["png"])
        .save_file()
}

fn card<R>(ui: &mut egui::Ui, p: Palette, content: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let result = egui::Frame::new()
        .fill(p.soft)
        .corner_radius(16)
        .inner_margin(20)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui)
        });
    ui.add_space(12.0);
    result.inner
}

/// Tells whether two numbers are the same computation, without comparing millions of digits.
fn same(known: Option<&Arc<Number>>, number: &Arc<Number>) -> bool {
    known.is_some_and(|known| Arc::ptr_eq(known, number))
}
