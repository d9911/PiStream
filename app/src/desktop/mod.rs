pub mod appearance;
mod explore;
mod folder;
mod fonts;
mod history;
mod icons;
pub mod install;
mod language;
mod preferences;
mod schedule;
mod settings;
mod terms;
mod update;

use crate::{
    calculation::{self, Cancellation, Number, Problem},
    Algorithm,
};
use appearance::{grouped, primary, Palette};
use eframe::egui::{self, Align, FontId, Layout, RichText, Stroke};
use explore::Explore;
use history::{History, Record};
use icons::Icon;
use language::{Language, Message, Texts};
use preferences::Preferences;
use settings::{Check, Section};
use std::{
    sync::{
        mpsc::{self, Receiver, TryRecvError},
        Arc,
    },
    time::{Duration, Instant},
};
use update::{State, Updater};

const FAST: Algorithm = Algorithm::ChudnovskyBinarySplitting;
/// Seconds after which the program says that the computation is long.
const LONG: f64 = 10.0;
const ALGORITHMS: [Algorithm; 4] = [
    Algorithm::ChudnovskyBinarySplitting,
    Algorithm::MachinFormula,
    Algorithm::BorweinQuadratic,
    Algorithm::ChudnovskyNaive,
];
fn title(t: &Texts, a: Algorithm) -> &'static str {
    match a {
        Algorithm::ChudnovskyBinarySplitting => t.algorithm_binary,
        Algorithm::MachinFormula => t.algorithm_machin,
        Algorithm::BorweinQuadratic => t.algorithm_agm,
        _ => t.algorithm_direct,
    }
}
fn description(t: &Texts, a: Algorithm) -> &'static str {
    match a {
        Algorithm::ChudnovskyBinarySplitting => t.about_binary,
        Algorithm::MachinFormula => t.about_machin,
        Algorithm::BorweinQuadratic => t.about_agm,
        _ => t.about_direct,
    }
}
fn digits_count(t: &Texts, digits: usize) -> String {
    Message::new(|t| t.digits_count)
        .with("digits", grouped(digits))
        .text(t)
}
fn explain(problem: Problem, algorithm: Algorithm) -> Message {
    let limit = grouped(calculation::desktop_limit(algorithm));
    let text: fn(&Texts) -> &'static str = match problem {
        Problem::Stopped => |t| t.status_stopped,
        Problem::NotANumber => |t| t.error_number,
        Problem::OutOfRange | Problem::TooLarge => |t| t.error_range,
        Problem::ConsoleOnly | Problem::NoResult => |t| t.error_result,
    };
    Message::new(text).with("limit", limit)
}
/// 0:05, 12:30 or 1:20:00.
fn clock(seconds: u64) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{}:{minutes:02}:{seconds:02}", grouped(hours as usize))
    } else {
        format!("{minutes}:{seconds:02}")
    }
}
fn seconds(t: &Texts, value: f64, decimals: usize) -> String {
    Message::new(|t| t.seconds)
        .with("seconds", format!("{value:.decimals$}"))
        .text(t)
}

struct Session {
    rx: Receiver<Result<Record, Message>>,
    cancel: Arc<Cancellation>,
    started: Instant,
    algorithm: Algorithm,
}
impl Drop for Session {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}
#[derive(PartialEq, Eq, Clone, Copy)]
enum Tab {
    Calculate,
    Explore,
    History,
}

pub struct App {
    preferences: Preferences,
    language: Language,
    brand: egui::TextureHandle,
    tab: Tab,
    /// The settings page covers the tab until it is closed.
    settings: bool,
    section: Section,
    algorithm: Algorithm,
    digits: String,
    session: Option<Session>,
    /// After the stop the same digits are computed with the fast algorithm.
    faster: bool,
    /// The result on the screen; its digits are always there.
    current: Option<Record>,
    history: History,
    explore: Explore,
    status: Message,
    error: Option<Message>,
    help: bool,
    terms_accepted: bool,
    terms_read: bool,
    updater: Updater,
    /// When this start of the program last asked GitHub, in seconds since 1970.
    update_attempted: Option<u64>,
    update_error: Option<Message>,
    checking: Option<Check>,
    after_exit: install::AfterExit,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, after_exit: install::AfterExit) -> Self {
        let preferences = Preferences::load();
        preferences.theme.apply(&cc.egui_ctx);
        let language = preferences.language.unwrap_or_else(Language::of_system);
        fonts::apply(&cc.egui_ctx, language);
        let icon = appearance::app_icon();
        let brand = cc.egui_ctx.load_texture(
            "pistream-brand",
            egui::ColorImage::from_rgba_unmultiplied(
                [icon.width as usize, icon.height as usize],
                &icon.rgba,
            ),
            egui::TextureOptions::LINEAR,
        );
        Self {
            preferences,
            language,
            brand,
            tab: Tab::Calculate,
            settings: false,
            section: Section::default(),
            algorithm: ALGORITHMS[0],
            digits: "1000".into(),
            session: None,
            faster: false,
            current: None,
            history: History::load(),
            explore: Explore::default(),
            status: Message::new(|t| t.ready),
            error: None,
            help: false,
            terms_accepted: terms::accepted(),
            terms_read: false,
            updater: Updater::default(),
            update_attempted: None,
            update_error: None,
            checking: None,
            after_exit,
        }
    }
    fn start(&mut self, ctx: &egui::Context) {
        if self.session.is_some() {
            return;
        }
        let digits = match calculation::parse_digits(
            &self.digits,
            calculation::desktop_limit(self.algorithm),
        ) {
            Ok(d) => d,
            Err(e) => {
                self.error = Some(explain(e, self.algorithm));
                return;
            }
        };
        let algorithm = self.algorithm;
        let cancel = Arc::new(Cancellation::default());
        let token = Arc::clone(&cancel);
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        let started = Instant::now();
        let spawn = std::thread::Builder::new()
            .name("pistream-calculation".into())
            .spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    calculation::compute_number(algorithm, digits, &token)
                }))
                .map_err(|_| Message::new(|t| t.error_crash))
                .and_then(|r| r.map_err(|problem| explain(problem, algorithm)))
                .map(|number| Record::new(algorithm, digits, started.elapsed(), number));
                let _ = tx.send(result);
                ctx.request_repaint();
            });
        match spawn {
            Ok(_) => {
                self.session = Some(Session {
                    rx,
                    cancel,
                    started,
                    algorithm,
                });
                self.error = None;
                self.status = Message::new(|t| t.status_computing);
            }
            Err(e) => self.error = Some(Message::new(|t| t.error_start).with("error", e)),
        }
    }
    fn poll(&mut self, ctx: &egui::Context) {
        let result = match self.session.as_ref().map(|s| s.rx.try_recv()) {
            Some(Ok(result)) => Some(result),
            Some(Err(TryRecvError::Disconnected)) => Some(Err(Message::new(|t| t.error_crash))),
            _ => None,
        };
        if let Some(result) = result {
            let cancelled = self
                .session
                .as_ref()
                .is_some_and(|s| s.cancel.is_cancelled());
            self.session = None;
            if cancelled {
                self.status = Message::new(|t| t.status_stopped);
                if std::mem::take(&mut self.faster) {
                    self.algorithm = FAST;
                    self.start(ctx);
                }
                return;
            }
            match result {
                Ok(record) => {
                    self.faster = false;
                    self.status = Message::new(|t| t.status_done)
                        .with("digits", grouped(record.digits))
                        .with("seconds", format!("{:.3}", record.elapsed.as_secs_f64()));
                    self.current = Some(record.clone());
                    self.remember(record);
                    self.error = None;
                }
                Err(e) => {
                    self.status = Message::new(|t| t.status_failed);
                    self.error = Some(e);
                }
            }
        }
    }
    fn stop(&mut self) {
        if let Some(s) = &self.session {
            s.cancel.cancel();
            self.status = Message::new(|t| t.status_stopping);
        }
    }
    fn shown_number(&self) -> Option<(usize, Arc<Number>)> {
        let record = self.current.as_ref()?;
        Some((record.digits, record.number.clone()?))
    }
    fn save(&mut self) {
        let Some((digits, number)) = self.shown_number() else {
            return;
        };
        let t = self.language.texts();
        if let Some(path) = rfd::FileDialog::new()
            .set_title(t.save_title)
            .set_file_name(format!("pi-{digits}-digits.txt"))
            .add_filter(t.text_file, &["txt"])
            .save_file()
        {
            match std::fs::write(&path, format!("{}\n", number.rounded)) {
                Ok(()) => {
                    self.status = Message::new(|t| t.status_saved).with("path", path.display())
                }
                Err(e) => self.error = Some(Message::new(|t| t.error_save).with("error", e)),
            }
        }
    }
    fn header(&mut self, root: &mut egui::Ui, p: Palette) {
        let t = self.language.texts();
        egui::Panel::top("header")
            .frame(
                egui::Frame::new()
                    .fill(p.canvas)
                    .inner_margin(egui::Margin::symmetric(28, 12)),
            )
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.image((self.brand.id(), egui::vec2(42.0, 42.0)));
                    ui.vertical(|ui| {
                        ui.label(RichText::new("PiStreamTerminal").size(20.0).strong());
                        ui.label(RichText::new(t.tagline).size(12.0).color(p.muted));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        self.gear(ui, p);
                        if ui.button(t.help).clicked() {
                            self.help = true;
                        }
                        self.language_choice(ui, "header-language");
                    });
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    for (tab, label) in [
                        (Tab::Calculate, t.tab_calculate),
                        (Tab::Explore, t.tab_explore),
                        (Tab::History, t.tab_history),
                    ] {
                        let selected = self.tab == tab && !self.settings;
                        let response = ui.add(
                            egui::Button::new(RichText::new(label).strong())
                                .frame(false)
                                .selected(selected),
                        );
                        if selected {
                            ui.painter().line_segment(
                                [response.rect.left_bottom(), response.rect.right_bottom()],
                                Stroke::new(2.0, p.ink),
                            );
                        }
                        if response.clicked() {
                            self.tab = tab;
                            if tab == Tab::History {
                                self.history_opened();
                            }
                            self.settings = false;
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        // The offer is visible from every tab; otherwise there is nothing to press.
                        if let State::Available(release) = self.updater.state() {
                            let offer = Message::new(|t| t.new_version)
                                .with("version", &release.version)
                                .text(t);
                            if ui.add(primary(&offer, p)).clicked() {
                                self.settings = true;
                                self.section = Section::Updates;
                            }
                        }
                        ui.label(RichText::new(t.offline).size(12.0).color(p.muted));
                    });
                });
            });
    }
    fn gear(&mut self, ui: &mut egui::Ui, p: Palette) {
        let title = self.language.texts().tab_settings;
        let button = egui::Button::new("")
            .selected(self.settings)
            .min_size(egui::Vec2::splat(38.0));
        let response = ui.add(button).on_hover_text(title);
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::Button, true, self.settings, title)
        });
        let place = egui::Rect::from_center_size(response.rect.center(), egui::Vec2::splat(22.0));
        icons::paint(ui, Icon::Gear, place, p.ink);
        if self.has_news() {
            let corner = response.rect.right_top() + egui::vec2(-4.0, 4.0);
            ui.painter()
                .circle(corner, 5.0, p.accent, Stroke::new(2.0, p.canvas));
        }
        if response.clicked() {
            self.settings = !self.settings;
        }
    }
    fn form(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let t = self.language.texts();
        egui::Frame::new()
            .fill(p.soft)
            .corner_radius(16)
            .inner_margin(20)
            .show(ui, |ui| {
                ui.set_min_width(252.0);
                ui.label(RichText::new(t.calculation).size(18.0).strong());
                ui.add_space(8.0);
                let running = self.session.is_some();
                ui.add_enabled_ui(!running, |ui| {
                    ui.label(RichText::new(t.algorithm).strong());
                    egui::ComboBox::from_id_salt("algorithm")
                        .width(ui.available_width())
                        .selected_text(title(t, self.algorithm))
                        .show_ui(ui, |ui| {
                            for algorithm in ALGORITHMS {
                                if ui
                                    .selectable_value(
                                        &mut self.algorithm,
                                        algorithm,
                                        title(t, algorithm),
                                    )
                                    .on_hover_text(description(t, algorithm))
                                    .clicked()
                                {
                                    ui.close();
                                }
                            }
                        })
                        .response
                        .on_hover_text(description(t, self.algorithm));
                    ui.add_space(12.0);
                    ui.label(RichText::new(t.digits_label).strong());
                    let response = ui.add_sized(
                        [ui.available_width(), 44.0],
                        egui::TextEdit::singleline(&mut self.digits)
                            .font(FontId::proportional(26.0))
                            .margin(egui::vec2(12.0, 8.0))
                            .hint_text("1000"),
                    );
                    if response.changed() {
                        self.error = None;
                    }
                    let limit = calculation::desktop_limit(self.algorithm);
                    let range = Message::new(|t| t.digits_range).with("limit", grouped(limit));
                    ui.label(RichText::new(range.text(t)).size(12.0).color(p.muted));
                    ui.scope(|ui| {
                        ui.spacing_mut().button_padding = egui::vec2(8.0, 6.0);
                        ui.spacing_mut().item_spacing.x = 6.0;
                        ui.spacing_mut().interact_size.y = 28.0;
                        ui.horizontal_wrapped(|ui| {
                            for (value, label) in [
                                (1000, "1 000"),
                                (100_000, "100 000"),
                                (1_000_000, "1 000 000"),
                                (10_000_000, "10 000 000"),
                            ] {
                                if value > limit {
                                    continue;
                                }
                                if ui
                                    .selectable_label(
                                        self.digits == value.to_string(),
                                        RichText::new(label).size(12.0),
                                    )
                                    .clicked()
                                {
                                    self.digits = value.to_string();
                                    self.error = None;
                                }
                            }
                        });
                    });
                });
                ui.add_space(16.0);
                if running {
                    let stopping = self
                        .session
                        .as_ref()
                        .is_some_and(|s| s.cancel.is_cancelled());
                    if ui
                        .add_enabled(
                            !stopping,
                            egui::Button::new(if stopping { t.stopping } else { t.stop })
                                .min_size(egui::vec2(ui.available_width(), 44.0)),
                        )
                        .clicked()
                    {
                        self.stop();
                    }
                } else if ui
                    .add(primary(t.compute, p).min_size(egui::vec2(ui.available_width(), 44.0)))
                    .clicked()
                {
                    self.start(ctx);
                }
                if let Some(error) = &self.error {
                    ui.add_space(8.0);
                    ui.colored_label(p.error, error.text(t));
                }
                ui.add_space(8.0);
                ui.label(RichText::new(t.rounding).size(12.0).color(p.muted));
            });
    }

    /// How much is done, how long the rest will take, and a button that stops it.
    fn progress(&mut self, ui: &mut egui::Ui, p: Palette) {
        let t = self.language.texts();
        let Some(session) = &self.session else { return };
        let (algorithm, stopping) = (session.algorithm, session.cancel.is_cancelled());
        let done = session.cancel.progress();
        // A long computation also shows that it moves.
        let decimals = if done > 0.0 && done < 0.01 { 2 } else { 0 };
        let percent = format!("{:.decimals$}", done * 100.0);
        let passed = session.started.elapsed().as_secs_f64();
        let message = if stopping {
            Message::new(|t| t.status_stopping)
        } else if passed > 1.0 && (0.0002..0.99).contains(&done) {
            let left = (passed * (1.0 - done) / done).ceil();
            Message::new(|t| t.progress_left).with("time", clock(left as u64))
        } else {
            Message::new(|t| t.progress)
        };
        ui.horizontal(|ui| {
            let bar = (ui.available_width() - 50.0).max(40.0);
            ui.vertical(|ui| {
                ui.set_width(bar);
                ui.add_space(6.0);
                ui.add(
                    egui::ProgressBar::new(done as f32)
                        .desired_width(bar)
                        .fill(p.accent)
                        .desired_height(8.0),
                );
                let text = message.with("percent", percent).text(t);
                ui.label(RichText::new(text).size(12.0).color(p.muted));
            });
            ui.add_enabled_ui(!stopping, |ui| {
                if icons::button(ui, Icon::Stop, t.stop_hint, p.accent).clicked() {
                    self.stop();
                }
            });
        });
        if passed > LONG && !stopping {
            ui.add_space(8.0);
            ui.label(t.long_note);
            if algorithm != FAST {
                ui.add_space(4.0);
                if ui.button(t.long_switch).clicked() {
                    self.stop();
                    self.faster = true;
                }
            }
        }
    }
    /// Short computations end before anybody could read this.
    fn running(&mut self, ui: &mut egui::Ui, p: Palette) -> bool {
        let started = self.session.as_ref().map(|session| session.started);
        if started.is_none_or(|started| started.elapsed().as_secs_f64() < 0.4) {
            return false;
        }
        egui::Frame::new()
            .fill(p.soft)
            .corner_radius(14)
            .inner_margin(20)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                self.progress(ui, p);
            });
        ui.add_space(12.0);
        true
    }

    fn result(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let t = self.language.texts();
        ui.horizontal(|ui| {
            ui.label(RichText::new(t.result).size(20.0).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add_enabled(self.current.is_some(), egui::Button::new(t.save_txt))
                    .clicked()
                {
                    self.save();
                }
                if ui
                    .add_enabled(self.current.is_some(), egui::Button::new(t.copy))
                    .clicked()
                {
                    if let Some((_, number)) = self.shown_number() {
                        ctx.copy_text(number.rounded.clone());
                        self.status = Message::new(|t| t.status_copied);
                    }
                }
            });
        });
        ui.add_space(12.0);
        let running = self.running(ui, p);
        if let Some((record, number)) = self
            .current
            .as_ref()
            .and_then(|record| Some((record, record.number.as_ref()?)))
        {
            ui.horizontal(|ui| {
                ui.label(RichText::new(digits_count(t, record.digits)).strong());
                ui.label(
                    RichText::new(format!(
                        "· {} · {}",
                        seconds(t, record.elapsed.as_secs_f64(), 3),
                        record.when()
                    ))
                    .size(13.0)
                    .color(p.muted),
                );
            });
            ui.label(
                RichText::new(title(t, record.algorithm))
                    .size(13.0)
                    .color(p.muted),
            );
            ui.add_space(16.0);
            egui::Frame::new()
                .fill(p.soft)
                .corner_radius(14)
                .inner_margin(24)
                .show(ui, |ui| {
                    ui.set_min_width((ui.available_width() - 1.0).max(0.0));
                    ui.label(RichText::new("π =").size(18.0).color(p.muted));
                    ui.add_space(8.0);
                    let count = number.rounded.len().min(2002);
                    let preview = &number.rounded[..count];
                    egui::ScrollArea::vertical()
                        .id_salt("result-digits")
                        .max_height(260.0)
                        .min_scrolled_height(180.0)
                        .show(ui, |ui| {
                            let mut job = egui::text::LayoutJob::default();
                            job.wrap.max_width = ui.available_width();
                            job.wrap.break_anywhere = true;
                            job.append(
                                preview,
                                0.0,
                                egui::TextFormat {
                                    font_id: FontId::monospace(21.0),
                                    color: p.ink,
                                    line_height: Some(32.0),
                                    ..Default::default()
                                },
                            );
                            ui.add(egui::Label::new(job).wrap().selectable(true));
                        });
                });
            ui.add_space(12.0);
            let note = if record.digits > 2000 {
                t.preview_long
            } else {
                t.preview_short
            };
            ui.label(RichText::new(note).size(12.0).color(p.muted));
        } else if !running {
            egui::Frame::new()
                .stroke(Stroke::new(1.0, p.border))
                .corner_radius(16)
                .inner_margin(32)
                .show(ui, |ui| {
                    ui.set_min_width((ui.available_width() - 1.0).max(0.0));
                    ui.vertical_centered(|ui| {
                        ui.add_space(26.0);
                        ui.image((self.brand.id(), egui::vec2(88.0, 88.0)));
                        ui.label(RichText::new(t.empty_title).size(20.0).strong());
                        ui.add_space(6.0);
                        ui.label(RichText::new(t.empty_note).color(p.muted));
                        ui.add_space(22.0);
                        ui.label(
                            RichText::new("3.141592653589793238462643383279…")
                                .monospace()
                                .size(15.0)
                                .color(p.muted),
                        );
                        ui.add_space(24.0);
                    });
                });
        }
    }
    fn terms(&mut self, root: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let t = self.language.texts();
        let frame = || {
            egui::Frame::new()
                .fill(p.canvas)
                .inner_margin(egui::Margin::symmetric(28, 16))
        };
        egui::Panel::bottom("terms-answer")
            .frame(frame())
            .show(root, |ui| {
                ui.scope(|ui| {
                    // The shared border is too pale for a lone checkbox.
                    let widgets = &mut ui.visuals_mut().widgets;
                    for state in [&mut widgets.inactive, &mut widgets.hovered] {
                        state.bg_stroke = Stroke::new(1.5, p.muted);
                        state.corner_radius = 4.into();
                    }
                    ui.checkbox(&mut self.terms_read, t.terms_agree);
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            self.terms_read,
                            egui::Button::new(t.terms_continue).min_size(egui::vec2(140.0, 44.0)),
                        )
                        .clicked()
                    {
                        self.terms_accepted = true;
                        if let Err(e) = terms::accept() {
                            self.status = Message::new(|t| t.terms_not_saved).with("error", e);
                        }
                    }
                    if ui
                        .add(egui::Button::new(t.terms_decline).min_size(egui::vec2(140.0, 44.0)))
                        .on_hover_text(t.terms_decline_hint)
                        .clicked()
                    {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        egui::CentralPanel::default()
            .frame(frame())
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(t.terms_title);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        self.language_choice(ui, "terms-language");
                    });
                });
                ui.add_space(12.0);
                egui::ScrollArea::vertical()
                    .id_salt("terms")
                    .auto_shrink(false)
                    .show(ui, |ui| ui.label(t.terms_text));
            });
    }
}

impl eframe::App for App {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        self.poll(&ctx);
        let p = self.preferences.theme.palette();
        if !self.terms_accepted {
            self.terms(root, &ctx, p);
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter)) {
            self.start(&ctx);
        }
        // Esc in an open list or in the help window closes only that.
        if (self.session.is_some() || self.settings)
            && !egui::Popup::is_any_open(&ctx)
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            if self.settings {
                self.settings = false;
            } else {
                self.stop();
            }
        }
        self.follow_schedule(&ctx);
        let t = self.language.texts();
        self.header(root, p);
        egui::Panel::bottom("status")
            .frame(
                egui::Frame::new()
                    .fill(p.canvas)
                    .inner_margin(egui::Margin::symmetric(28, 12)),
            )
            .show(root, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let text = if let Some(session) = &self.session {
                        format!(
                            "{} · {}",
                            self.status.text(t),
                            seconds(t, session.started.elapsed().as_secs_f64(), 1)
                        )
                    } else {
                        self.status.text(t)
                    };
                    ui.label(RichText::new(text).size(12.0).color(p.muted));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "v{} · {}",
                                env!("CARGO_PKG_VERSION"),
                                t.start_shortcut
                            ))
                            .size(12.0)
                            .color(p.muted),
                        );
                    });
                });
            });
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.canvas)
                    .inner_margin(egui::Margin::symmetric(28, 16)),
            )
            .show(root, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("workspace")
                    .show(ui, |ui| {
                        if self.settings {
                            return self.settings_page(ui, &ctx, p);
                        }
                        match self.tab {
                            Tab::Explore => return self.explore_page(ui, &ctx, p),
                            Tab::History => return self.history_page(ui, &ctx, p),
                            Tab::Calculate => {}
                        }
                        ui.heading(t.heading);
                        ui.add_space(4.0);
                        ui.label(RichText::new(t.subheading).color(p.muted));
                        ui.add_space(16.0);
                        if ui.available_width() >= 830.0 {
                            ui.horizontal_top(|ui| {
                                ui.allocate_ui_with_layout(
                                    egui::vec2(316.0, 0.0),
                                    Layout::top_down(Align::Min),
                                    |ui| {
                                        self.form(ui, &ctx, p);
                                    },
                                );
                                ui.add_space(12.0);
                                ui.allocate_ui_with_layout(
                                    egui::vec2(ui.available_width(), 0.0),
                                    Layout::top_down(Align::Min),
                                    |ui| {
                                        self.result(ui, &ctx, p);
                                    },
                                );
                            });
                        } else {
                            self.form(ui, &ctx, p);
                            ui.add_space(24.0);
                            self.result(ui, &ctx, p);
                        }
                    });
            });
        egui::Window::new(t.help_title)
            .open(&mut self.help)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .frame(egui::Frame::window(&ctx.global_style()).inner_margin(20))
            .show(&ctx, |ui| {
                ui.set_max_width(440.0);
                for text in [
                    t.help_about,
                    t.help_steps,
                    t.help_stop,
                    t.help_private,
                    t.help_console,
                ] {
                    ui.label(text);
                    ui.add_space(12.0);
                }
            });
        if self.session.is_some() {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }
}
