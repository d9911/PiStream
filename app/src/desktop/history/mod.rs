//! Finished computations. Each one is a text file in the folder `history`, so a person can open,
//! copy or delete it without the program. The name of the file says what was computed and when.
mod chart;

use super::{
    appearance::Palette,
    digits_count, folder,
    icons::{self, Icon},
    language::{Message, Texts},
    seconds, title, App, Tab, ALGORITHMS,
};
use crate::{calculation::Number, Algorithm};
use chart::Chart;
use chrono::{Local, NaiveDateTime, Timelike};
use eframe::egui::{self, Align, Layout, RichText, Stroke};
use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    time::Duration,
};

const FOLDER: &str = "history";
const LIMIT: usize = 10;
const TIME: &str = "%Y-%m-%d_%H-%M-%S";
/// The digits before the rounded one can differ from π too, if nines were rounded up. So many
/// exact ones are written under the number.
const END: usize = 20;
const END_TITLE: &str = "Exact end of the number: ";

#[derive(Clone, Debug)]
pub struct Record {
    pub algorithm: Algorithm,
    pub digits: usize,
    pub elapsed: Duration,
    /// In the time of this computer.
    time: NaiveDateTime,
    /// In the list only when the file could not be written.
    pub number: Option<Arc<Number>>,
}

impl Record {
    pub fn new(algorithm: Algorithm, digits: usize, elapsed: Duration, number: Number) -> Self {
        let time = Local::now().naive_local();
        Self {
            algorithm,
            digits,
            elapsed,
            time: time.with_nanosecond(0).unwrap_or(time),
            number: Some(Arc::new(number)),
        }
    }
    /// Only the time for today, otherwise also the date.
    pub fn when(&self) -> String {
        let today = self.time.date() == Local::now().date_naive();
        let format = if today { "%H:%M:%S" } else { "%Y-%m-%d %H:%M" };
        self.time.format(format).to_string()
    }
    fn file_name(&self) -> String {
        format!(
            "{}_{}_{}-digits_{}-ms.txt",
            self.time.format(TIME),
            name(self.algorithm),
            self.digits,
            self.elapsed.as_millis()
        )
    }
    /// Other files in the folder are not touched and not shown.
    fn parse(file_name: &str) -> Option<Self> {
        let parts: Vec<&str> = file_name.strip_suffix(".txt")?.split('_').collect();
        let [day, clock, algorithm, digits, milliseconds] = parts[..] else {
            return None;
        };
        let digits = digits.strip_suffix("-digits")?.parse().ok()?;
        let milliseconds = milliseconds.strip_suffix("-ms")?.parse().ok()?;
        Some(Self {
            algorithm: ALGORITHMS.into_iter().find(|a| name(*a) == algorithm)?,
            digits: Some(digits).filter(|digits| *digits > 0)?,
            elapsed: Duration::from_millis(milliseconds),
            time: NaiveDateTime::parse_from_str(&format!("{day}_{clock}"), TIME).ok()?,
            number: None,
        })
    }
}

/// The word in the name of the file.
fn name(algorithm: Algorithm) -> &'static str {
    match algorithm {
        Algorithm::ChudnovskyBinarySplitting => "binary-splitting",
        Algorithm::MachinFormula => "machin",
        Algorithm::BorweinQuadratic => "agm",
        _ => "direct",
    }
}

/// The number is in the first line, alone, so it is easy to use it somewhere else.
fn contents(number: &Number) -> String {
    let start = number.decimals.len().saturating_sub(END);
    format!(
        "{}\n\nPiStreamTerminal {}. The last digit is rounded.\n{END_TITLE}{}\n",
        number.rounded,
        env!("CARGO_PKG_VERSION"),
        &number.decimals[start..]
    )
}

/// `None` if a person has changed the file.
fn read(text: &str, digits: usize) -> Option<Number> {
    let rounded = text.lines().next()?;
    let end = text.lines().find_map(|line| line.strip_prefix(END_TITLE))?;
    let decimals = rounded.strip_prefix("3.")?;
    let only_digits = |text: &str| text.bytes().all(|byte| byte.is_ascii_digit());
    let fits = decimals.len() == digits && end.len() == digits.min(END);
    if !fits || !only_digits(decimals) || !only_digits(end) {
        return None;
    }
    Some(Number {
        rounded: rounded.to_string(),
        decimals: format!("{}{end}", &decimals[..digits - end.len()]),
    })
}

#[derive(Default)]
pub struct History {
    folder: Option<PathBuf>,
    /// The newest one is the first.
    records: Vec<Record>,
    chart: Chart,
    /// The button "Clear" was pressed once and waits for the second time.
    asked: bool,
}

impl History {
    pub fn load() -> Self {
        let mut history = Self {
            folder: folder::settings().map(|folder| folder.join(FOLDER)),
            ..Self::default()
        };
        history.refresh();
        history
    }
    /// Somebody may have deleted files while the program was open.
    fn refresh(&mut self) {
        let mut records = std::mem::take(&mut self.records);
        records.retain(|record| record.number.is_some());
        if let Some(files) = self.folder.as_ref().and_then(|f| fs::read_dir(f).ok()) {
            let names = files.filter_map(|file| file.ok()?.file_name().into_string().ok());
            records.extend(names.filter_map(|name| Record::parse(&name)));
        }
        records.sort_by_key(|record| std::cmp::Reverse(record.time));
        self.records = records;
    }
    pub fn add(&mut self, mut record: Record) -> io::Result<()> {
        self.asked = false;
        let written = self.write(&record);
        if written.is_ok() {
            record.number = None;
            let name = record.file_name();
            self.records.retain(|known| known.file_name() != name);
        }
        self.records.insert(0, record);
        for old in self.records.split_off(LIMIT.min(self.records.len())) {
            self.remove_file(&old)?;
        }
        written
    }
    fn write(&self, record: &Record) -> io::Result<()> {
        let folder = self.folder.as_ref();
        let folder = folder.ok_or_else(|| io::Error::other(folder::NO_FOLDER))?;
        fs::create_dir_all(folder)?;
        let number = record.number.as_ref();
        let number = number.ok_or_else(|| io::Error::other(folder::NO_FOLDER))?;
        // An unfinished file never gets the real name.
        let partial = folder.join("unfinished.part");
        fs::write(&partial, contents(number))?;
        fs::rename(partial, folder.join(record.file_name()))
    }
    /// The digits from the file, or from the memory if there is no file.
    fn number(&self, record: &Record) -> Option<Arc<Number>> {
        if record.number.is_some() {
            return record.number.clone();
        }
        let path = self.folder.as_ref()?.join(record.file_name());
        let text = fs::read_to_string(path).ok()?;
        read(&text, record.digits).map(Arc::new)
    }
    fn remove_file(&self, record: &Record) -> io::Result<()> {
        let Some(folder) = &self.folder else {
            return Ok(());
        };
        match fs::remove_file(folder.join(record.file_name())) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
    fn remove(&mut self, index: usize) -> io::Result<()> {
        self.remove_file(&self.records[index])?;
        self.records.remove(index);
        Ok(())
    }
    fn clear(&mut self) -> io::Result<()> {
        while !self.records.is_empty() {
            self.remove(0)?;
        }
        Ok(())
    }
}

fn show_folder(folder: &Path) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let program = if cfg!(target_os = "windows") {
        "explorer.exe"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    Command::new(program).arg(folder).spawn().map(|_| ())
}

enum Action {
    Open(usize),
    Remove(usize),
    Measure(Algorithm, usize),
}

impl App {
    pub(super) fn remember(&mut self, record: Record) {
        let result = self.history.add(record);
        self.tell_history_error(result);
    }
    /// Reads the folder again when a person comes to this page.
    pub(super) fn history_opened(&mut self) {
        self.history.asked = false;
        self.history.refresh();
    }
    fn tell_history_error(&mut self, result: io::Result<()>) {
        if let Err(e) = result {
            self.status = Message::new(|t| t.error_history).with("error", e);
        }
    }
    pub(super) fn history_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let t = self.language.texts();
        ui.horizontal(|ui| {
            ui.heading(t.history_title);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                self.clear_button(ui, p, t);
                if let Some(folder) = self.history.folder.clone() {
                    let open = ui.button(t.history_folder);
                    if open.on_hover_text(folder.display().to_string()).clicked() {
                        self.tell_history_error(show_folder(&folder));
                    }
                }
            });
        });
        ui.label(RichText::new(t.history_note).color(p.muted));
        ui.add_space(20.0);
        if self.history.records.is_empty() {
            ui.label(t.history_empty);
            return;
        }
        let free = self.session.is_none();
        let theme = self.preferences.theme;
        let History { chart, records, .. } = &mut self.history;
        let mut action = chart
            .show(ui, p, theme, t, records, free)
            .map(|(algorithm, digits)| Action::Measure(algorithm, digits));
        for (index, record) in records.iter().enumerate() {
            if let Some(chosen) = row(ui, p, t, record, index) {
                action = Some(chosen);
            }
            ui.add_space(4.0);
        }
        match action {
            Some(Action::Open(index)) => self.open(index, ctx),
            Some(Action::Remove(index)) => {
                let result = self.history.remove(index);
                self.tell_history_error(result);
            }
            Some(Action::Measure(algorithm, digits)) => self.compute_again(algorithm, digits, ctx),
            None => {}
        }
    }
    /// Files are deleted for good, so the button asks once more.
    fn clear_button(&mut self, ui: &mut egui::Ui, p: Palette, t: &Texts) {
        let asked = self.history.asked;
        let label = if asked {
            RichText::new(t.history_confirm).color(p.error)
        } else {
            RichText::new(t.history_clear)
        };
        let filled = !self.history.records.is_empty();
        let button = ui.add_enabled(filled, egui::Button::new(label));
        if button.clicked() && asked {
            self.history.asked = false;
            let result = self.history.clear();
            self.tell_history_error(result);
        } else if button.clicked() {
            self.history.asked = true;
        } else if asked && button.clicked_elsewhere() {
            self.history.asked = false;
        }
    }
    fn open(&mut self, index: usize, ctx: &egui::Context) {
        let record = self.history.records[index].clone();
        if let Some(number) = self.history.number(&record) {
            self.tab = Tab::Calculate;
            self.current = Some(Record {
                number: Some(number),
                ..record
            });
        } else if self.session.is_none() {
            // The file was deleted or changed: the number is computed once more.
            self.tab = Tab::Calculate;
            self.compute_again(record.algorithm, record.digits, ctx);
        }
    }
    fn compute_again(&mut self, algorithm: Algorithm, digits: usize, ctx: &egui::Context) {
        self.algorithm = algorithm;
        self.digits = digits.to_string();
        self.start(ctx);
    }
}

fn row(ui: &mut egui::Ui, p: Palette, t: &Texts, record: &Record, index: usize) -> Option<Action> {
    let mut action = None;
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
                    if icons::button(ui, Icon::Delete, t.history_delete, p.ink).clicked() {
                        action = Some(Action::Remove(index));
                    }
                    if ui.button(t.open).clicked() {
                        action = Some(Action::Open(index));
                    }
                    let elapsed = seconds(t, record.elapsed.as_secs_f64(), 3);
                    ui.label(format!("{} · {elapsed}", record.when()));
                });
            });
        });
    action
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calculation::{compute_number, Cancellation};

    fn record(digits: usize, minute: u32) -> Record {
        let algorithm = Algorithm::MachinFormula;
        let number = compute_number(algorithm, digits, &Cancellation::default());
        let elapsed = Duration::from_millis(1234);
        let mut record = Record::new(algorithm, digits, elapsed, number.expect("number"));
        record.time = NaiveDateTime::parse_from_str("2026-12-31_10-00-00", TIME)
            .ok()
            .and_then(|time| time.with_minute(minute))
            .expect("time");
        record
    }
    fn history(name: &str) -> History {
        let folder = std::env::temp_dir().join(format!("pistream-{name}-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("folder");
        History {
            folder: Some(folder),
            ..History::default()
        }
    }

    #[test]
    fn numbers_come_back_from_their_files() {
        let mut history = history("history");
        let folder = history.folder.clone().expect("folder");
        fs::write(folder.join("notes.txt"), "mine").expect("written");
        // At 767 digits rounding changes the nines at the end.
        for (minute, digits) in [1, 7, 19, 20, 21, 767, 1000].into_iter().enumerate() {
            history.add(record(digits, minute as u32)).expect("saved");
        }
        let mut loaded = History {
            folder: Some(folder.clone()),
            ..History::default()
        };
        loaded.refresh();
        assert_eq!(loaded.records.len(), 7);
        for (index, digits) in [1000, 767, 21, 20, 19, 7, 1].into_iter().enumerate() {
            let known = &loaded.records[index];
            assert_eq!((known.digits, known.elapsed.as_millis()), (digits, 1234));
            let number = loaded.number(known).expect("read");
            let expected = record(digits, 0).number.expect("number");
            assert_eq!(number.rounded, expected.rounded);
            assert_eq!(number.decimals, expected.decimals);
        }
        // A changed file is not shown as π.
        let changed = folder.join(loaded.records[0].file_name());
        fs::write(changed, "3.15\n").expect("written");
        assert!(loaded.number(&loaded.records[0]).is_none());
        loaded.clear().expect("deleted");
        assert_eq!(fs::read_dir(&folder).expect("folder").count(), 1);
        fs::remove_dir_all(folder).expect("cleanup");
    }
    #[test]
    fn only_the_last_ones_stay() {
        let mut history = history("limit");
        let folder = history.folder.clone().expect("folder");
        for minute in 0..15 {
            history.add(record(3, minute)).expect("saved");
        }
        assert_eq!(history.records.len(), LIMIT);
        assert_eq!(history.records[0].time.minute(), 14);
        assert_eq!(fs::read_dir(&folder).expect("folder").count(), LIMIT);
        // A person deletes a file in the folder.
        let name = history.records[4].file_name();
        fs::remove_file(folder.join(name)).expect("deleted");
        history.refresh();
        assert_eq!(history.records.len(), LIMIT - 1);
        fs::remove_dir_all(folder).expect("cleanup");
    }
    #[test]
    fn other_names_are_not_records() {
        for name in [
            "notes.txt",
            "2026-12-31_10-00-00_machin_5-digits_1-ms",
            "2026-12-31_10-00-00_other_5-digits_1-ms.txt",
            "2026-12-31_10-00-00_machin_0-digits_1-ms.txt",
            "2026-13-31_10-00-00_machin_5-digits_1-ms.txt",
        ] {
            assert!(Record::parse(name).is_none(), "{name}");
        }
    }
}
