//! Updates: the state of the newest version, its installation and the automatic check.
use super::{card, small};
use crate::desktop::{
    appearance::{primary, Palette},
    install,
    language::Message,
    schedule::{self, Frequency},
    update::{self, State},
    App,
};
use eframe::egui::{self, RichText};
use std::{path::Path, time::Duration};

/// Who started the running check for updates.
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Check {
    User,
    Schedule,
}

impl App {
    pub(super) fn updates_section(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let t = self.language.texts();
        card(ui, p, t.updates, |ui| {
            self.update_state(ui, ctx, p);
            if let Some(time) = self.preferences.updates_checked.and_then(schedule::local) {
                small(
                    ui,
                    p,
                    Message::new(|t| t.last_check).with("time", time).text(t),
                );
            }
        });
        card(
            ui,
            p,
            t.auto_check.trim_end_matches([':', '：', ' ', '\u{a0}']),
            |ui| {
                self.schedule_choice(ui, p);
            },
        );
    }
    fn check_updates(&mut self, ctx: &egui::Context, by: Check) {
        self.update_attempted = Some(schedule::now());
        self.checking = Some(by);
        self.updater.check(ctx);
    }
    /// Notes the end of a check and starts the next one when the user's choice asks for it.
    pub(in crate::desktop) fn follow_schedule(&mut self, ctx: &egui::Context) {
        let state = self.updater.state();
        if let Some(by) = self.checking {
            match state {
                State::Checking => return,
                State::Failed(_) if by == Check::Schedule => self.updater.forget_error(),
                State::UpToDate | State::Available(_) => {
                    self.preferences.updates_checked = Some(schedule::now());
                    if self.preferences.updates != Frequency::Never {
                        self.save_preferences();
                    }
                }
                _ => {}
            }
            self.checking = None;
            return;
        }
        let Self {
            preferences,
            update_attempted,
            ..
        } = self;
        if preferences.updates == Frequency::Never {
            return;
        }
        let due = preferences.updates.is_due(
            preferences.updates_checked,
            *update_attempted,
            schedule::now(),
        );
        // An offer, a download or an error on the screen is not replaced by a new check.
        if due && matches!(state, State::Idle | State::UpToDate) {
            self.check_updates(ctx, Check::Schedule);
        }
        ctx.request_repaint_after(Duration::from_secs(10 * 60));
    }
    fn schedule_choice(&mut self, ui: &mut egui::Ui, p: Palette) {
        let t = self.language.texts();
        let mut chosen = self.preferences.updates;
        ui.horizontal_wrapped(|ui| {
            for frequency in Frequency::ALL {
                ui.selectable_value(&mut chosen, frequency, frequency.title(t));
            }
        });
        if chosen != self.preferences.updates {
            self.preferences.updates = chosen;
            if chosen == Frequency::Start {
                // The program has already started, so the first check waits for the next time.
                self.update_attempted = Some(schedule::now());
            }
            self.save_preferences();
        }
        let note = if chosen == Frequency::Never {
            t.auto_off
        } else {
            t.auto_on
        };
        small(ui, p, note);
    }
    fn update_state(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let t = self.language.texts();
        let current = env!("CARGO_PKG_VERSION");
        match self.updater.state() {
            State::Idle => {
                ui.label(
                    Message::new(|t| t.installed)
                        .with("version", current)
                        .text(t),
                );
                if ui.button(t.check).clicked() {
                    self.check_updates(ctx, Check::User);
                }
            }
            State::Checking => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(t.checking);
                });
            }
            State::UpToDate => {
                ui.label(Message::new(|t| t.latest).with("version", current).text(t));
                if ui.button(t.check_again).clicked() {
                    self.check_updates(ctx, Check::User);
                }
            }
            State::Available(release) => {
                ui.label(
                    RichText::new(
                        Message::new(|t| t.new_version)
                            .with("version", &release.version)
                            .text(t),
                    )
                    .size(18.0)
                    .strong(),
                );
                ui.label(
                    Message::new(|t| t.offer)
                        .with("version", current)
                        .with("size", megabytes(release.size))
                        .text(t),
                );
                ui.horizontal(|ui| {
                    if ui.add(primary(t.download, p)).clicked() {
                        self.updater.download(ctx, release);
                    }
                    ui.hyperlink_to(t.whats_new, update::RELEASES_PAGE);
                });
            }
            State::Downloading(release) => {
                let received = self.updater.received();
                ui.label(
                    Message::new(|t| t.downloading)
                        .with("version", &release.version)
                        .text(t),
                );
                ui.add(
                    egui::ProgressBar::new(received as f32 / release.size as f32).text(
                        Message::new(|t| t.megabytes)
                            .with("received", megabytes(received))
                            .with("size", megabytes(release.size))
                            .text(t),
                    ),
                );
                if ui.button(t.cancel).clicked() {
                    self.updater.cancel();
                }
                ctx.request_repaint_after(Duration::from_millis(100));
            }
            State::Ready(path) => self.install_choice(ui, ctx, p, &path),
            State::Failed(error) => {
                ui.colored_label(p.error, error.text(t));
                ui.horizontal(|ui| {
                    if ui.button(t.check_again).clicked() {
                        self.check_updates(ctx, Check::User);
                    }
                    ui.hyperlink_to(t.open_releases, update::RELEASES_PAGE);
                });
            }
        }
    }
    fn install_choice(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette, path: &Path) {
        let t = self.language.texts();
        ui.label(RichText::new(t.downloaded).size(18.0).strong());
        let way = install::way();
        ui.label(match way {
            install::Way::WindowsUpdate => t.way_windows,
            install::Way::WindowsInstaller => t.way_portable,
            install::Way::MacImage => t.way_mac,
            install::Way::AppImage(_) | install::Way::LinuxSetup(_) => t.way_appimage,
            install::Way::LinuxCommand => t.way_command,
        });
        if way == install::Way::LinuxCommand {
            let command = update::linux_command(path);
            ui.label(RichText::new(&command).monospace());
            if ui.button(t.copy_command).clicked() {
                ctx.copy_text(command);
            }
            return;
        }
        ui.label(t.history_lost);
        let title = match way {
            install::Way::WindowsUpdate
            | install::Way::AppImage(_)
            | install::Way::LinuxSetup(_) => t.update_now,
            _ => t.install_now,
        };
        if ui
            .add_enabled(self.session.is_none(), primary(title, p))
            .on_disabled_hover_text(t.wait_computation)
            .clicked()
        {
            match install::start(&way, path, &self.after_exit) {
                Ok(()) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                Err(e) => {
                    self.update_error = Some(Message::new(|t| t.error_install).with("error", e))
                }
            }
        }
        if let Some(error) = &self.update_error {
            ui.colored_label(p.error, error.text(t));
            ui.label(
                Message::new(|t| t.file_here)
                    .with("path", path.display())
                    .text(t),
            );
        }
    }
}

fn megabytes(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / 1_000_000.0)
}
