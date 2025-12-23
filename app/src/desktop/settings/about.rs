//! About: the version, the pages of the project and the terms.
use super::{card, small};
use crate::desktop::{appearance::Palette, folder, language::Message, App};
use eframe::egui;

const PROJECT: &str = "https://github.com/d9911/PiStream";
const CHANGES: &str = "https://github.com/d9911/PiStream/blob/master/docs/CHANGELOG.md";
const RELEASES: &str = "https://github.com/d9911/PiStream/releases";
const NEW_ISSUE: &str = "https://github.com/d9911/PiStream/issues/new";
const AUTHOR: &str = "https://d9911.org/";

impl App {
    pub(super) fn about_section(&mut self, ui: &mut egui::Ui, p: Palette) {
        let t = self.language.texts();
        card(ui, p, t.about, |ui| {
            ui.label(format!(
                "PiStreamTerminal {} · Denis Gutsuliak · {}",
                env!("CARGO_PKG_VERSION"),
                t.license
            ));
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                for (title, address) in [
                    (t.link_project, PROJECT),
                    (t.link_changes, CHANGES),
                    (t.link_releases, RELEASES),
                    (t.link_issue, NEW_ISSUE),
                    (t.link_author, AUTHOR),
                ] {
                    // A link moves to the next line whole.
                    let title = title.replace(' ', "\u{a0}");
                    ui.hyperlink_to(title, address).on_hover_text(address);
                }
            });
            if let Some(folder) = folder::settings() {
                let path = Message::new(|t| t.settings_folder).with("path", folder.display());
                small(ui, p, path.text(t));
            }
        });
        card(ui, p, t.terms, |ui| {
            ui.label(t.terms_text);
        });
    }
}
