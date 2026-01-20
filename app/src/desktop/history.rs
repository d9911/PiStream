//! Finished computations. A text file keeps what was computed and how long it took; the digits
//! themselves can take megabytes, so after the next start they are computed again on demand.
use super::{
    appearance::Palette,
    digits_count, folder,
    language::{Message, Texts},
    seconds, title, App, Tab, ALGORITHMS,
};
use crate::{calculation::Number, Algorithm};
use chrono::{DateTime, Local};
use eframe::egui::{self, Align, Layout, RichText, Stroke};
use std::{
    fs, io,
    path::Path,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const FILE: &str = "history";
const LIMIT: usize = 12;
/// Digits of so many last results stay in memory; short ones always stay.
const LONG_NUMBERS: usize = 3;
const SHORT: usize = 100_000;

#[derive(Clone, Debug)]
pub struct Record {
    pub algorithm: Algorithm,
    pub digits: usize,
    pub elapsed: Duration,
    /// Seconds since 1970.
    pub time: u64,
    pub number: Option<Arc<Number>>,
}

impl Record {
    pub fn new(algorithm: Algorithm, digits: usize, elapsed: Duration, number: Number) -> Self {
        let time = SystemTime::now().duration_since(UNIX_EPOCH);
        Self {
            algorithm,
            digits,
            elapsed,
            time: time.map_or(0, |time| time.as_secs()),
            number: Some(Arc::new(number)),
        }
    }
    /// Only the time for today, otherwise also the date.
    pub fn when(&self) -> String {
        let Some(time) = DateTime::from_timestamp(self.time as i64, 0) else {
            return String::new();
        };
        let time = time.with_timezone(&Local);
        let today = time.date_naive() == Local::now().date_naive();
        let format = if today { "%H:%M:%S" } else { "%Y-%m-%d %H:%M" };
        time.format(format).to_string()
    }
    fn line(&self) -> String {
        let milliseconds = self.elapsed.as_millis();
        let algorithm = name(self.algorithm);
        format!("{} {algorithm} {} {milliseconds}\n", self.time, self.digits)
    }
    /// A damaged line is left out.
    fn parse(line: &str) -> Option<Self> {
        let [time, algorithm, digits, milliseconds] = line
            .split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .ok()?;
        Some(Self {
            algorithm: ALGORITHMS.into_iter().find(|a| name(*a) == algorithm)?,
            digits: digits.parse().ok().filter(|digits| *digits > 0)?,
            elapsed: Duration::from_millis(milliseconds.parse().ok()?),
            time: time.parse().ok()?,
            number: None,
        })
    }
}

/// The word in the file.
fn name(algorithm: Algorithm) -> &'static str {
    match algorithm {
        Algorithm::ChudnovskyBinarySplitting => "binary-splitting",
        Algorithm::MachinFormula => "machin",
        Algorithm::BorweinQuadratic => "agm",
        _ => "direct",
    }
}

#[derive(Default)]
pub struct History {
    pub records: Vec<Record>,
}

impl History {
    pub fn load() -> Self {
        let text = folder::settings().and_then(|f| fs::read_to_string(f.join(FILE)).ok());
        Self::parse(&text.unwrap_or_default())
    }
    fn parse(text: &str) -> Self {
        let records = text.lines().filter_map(Record::parse).take(LIMIT);
        Self {
            records: records.collect(),
        }
    }
    pub fn add(&mut self, record: Record) -> io::Result<()> {
        self.records.insert(0, record);
        self.records.truncate(LIMIT);
        let long = self.records.iter_mut().filter(|r| r.digits > SHORT);
        for record in long.skip(LONG_NUMBERS) {
            record.number = None;
        }
        self.save()
    }
    fn clear(&mut self) -> io::Result<()> {
        self.records.clear();
        self.save()
    }
    fn save(&self) -> io::Result<()> {
        let folder = folder::settings().ok_or_else(|| io::Error::other(folder::NO_FOLDER))?;
        self.save_in(&folder)
    }
    fn save_in(&self, folder: &Path) -> io::Result<()> {
        fs::create_dir_all(folder)?;
        fs::write(folder.join(FILE), self.text())
    }
    fn text(&self) -> String {
        self.records.iter().map(Record::line).collect()
    }
}

impl App {
    pub(super) fn remember(&mut self, record: Record) {
        if let Err(e) = self.history.add(record) {
            self.status = Message::new(|t| t.error_history).with("error", e);
        }
    }
    pub(super) fn history_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let t = self.language.texts();
        ui.horizontal(|ui| {
            ui.heading(t.history_title);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let clear = egui::Button::new(t.history_clear);
                let filled = !self.history.records.is_empty();
                if ui.add_enabled(filled, clear).clicked() {
                    if let Err(e) = self.history.clear() {
                        self.status = Message::new(|t| t.error_history).with("error", e);
                    }
                }
            });
        });
        ui.label(RichText::new(t.history_note).color(p.muted));
        ui.add_space(20.0);
        if self.history.records.is_empty() {
            ui.label(t.history_empty);
        }
        let mut selected = None;
        for record in &self.history.records {
            if row(ui, p, t, record, self.session.is_none()) {
                selected = Some(record.clone());
            }
            ui.add_space(4.0);
        }
        let Some(record) = selected else { return };
        self.tab = Tab::Calculate;
        if record.number.is_some() {
            self.current = Some(record);
        } else {
            self.algorithm = record.algorithm;
            self.digits = record.digits.to_string();
            self.start(ctx);
        }
    }
}

fn row(ui: &mut egui::Ui, p: Palette, t: &Texts, record: &Record, free: bool) -> bool {
    let mut open = false;
    egui::Frame::new()
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(12)
        .inner_margin(18)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    let digits = RichText::new(digits_count(t, record.digits));
                    ui.label(digits.size(18.0).strong());
                    ui.label(RichText::new(title(t, record.algorithm)).color(p.muted));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let ready = record.number.is_some();
                    let label = if ready { t.open } else { t.compute_again };
                    open = ui
                        .add_enabled(ready || free, egui::Button::new(label))
                        .clicked();
                    let elapsed = seconds(t, record.elapsed.as_secs_f64(), 3);
                    ui.label(format!("{} · {elapsed}", record.when()));
                });
            });
        });
    open
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(digits: usize) -> Record {
        let number = Number {
            rounded: "3.1".into(),
            decimals: "1".into(),
        };
        let elapsed = Duration::from_millis(1234);
        Record::new(Algorithm::MachinFormula, digits, elapsed, number)
    }

    #[test]
    fn the_file_keeps_everything_but_the_digits() {
        let folder = std::env::temp_dir().join(format!("pistream-history-{}", std::process::id()));
        let history = History {
            records: vec![record(1000), record(5)],
        };
        history.save_in(&folder).expect("saved");
        let text = fs::read_to_string(folder.join(FILE)).expect("file");
        let loaded = History::parse(&text);
        assert_eq!(loaded.text(), history.text());
        assert_eq!(loaded.records.len(), 2);
        assert!(loaded.records.iter().all(|r| r.number.is_none()));
        fs::remove_dir_all(folder).expect("cleanup");
    }
    #[test]
    fn damaged_lines_are_left_out() {
        let text =
            "\n1 machin 10\n1 machin 0 5\n1 other 10 5\n-1 agm 1 1\n7 agm 10 5\n1 agm 1 1 1\n";
        let history = History::parse(text);
        assert_eq!(history.text(), "7 agm 10 5\n");
        let many = "7 agm 10 5\n".repeat(50);
        assert_eq!(History::parse(&many).records.len(), LIMIT);
    }
}
