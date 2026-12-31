//! Which algorithm is faster, and how the time grows with the number of digits.
use super::Record;
use crate::{
    calculation,
    desktop::{
        appearance::{grouped, Palette, Theme},
        language::{Message, Texts},
        seconds, title, ALGORITHMS,
    },
    Algorithm,
};
use eframe::egui::{self, Align, Color32, FontId, Layout, RichText, Sense, Stroke};
use std::collections::BTreeMap;

/// The best time of an algorithm for a number of digits, in seconds.
type Times = BTreeMap<usize, Vec<(Algorithm, f64)>>;

#[derive(Default)]
pub struct Chart {
    /// The number of digits that a person has chosen for the race.
    digits: Option<usize>,
}

fn times(records: &[Record]) -> Times {
    let mut times = Times::new();
    for record in records {
        // The file keeps whole milliseconds, and zero has no place on this scale.
        let time = record.elapsed.as_secs_f64().max(0.001);
        let known = times.entry(record.digits).or_default();
        match known.iter_mut().find(|(a, _)| *a == record.algorithm) {
            Some((_, best)) => *best = best.min(time),
            None => known.push((record.algorithm, time)),
        }
    }
    for known in times.values_mut() {
        known.sort_by(|a, b| a.1.total_cmp(&b.1));
    }
    times
}

/// The race with the most algorithms; of equal ones, that with more digits.
fn most_interesting(times: &Times) -> Option<usize> {
    let race = times
        .iter()
        .max_by_key(|(digits, known)| (known.len(), **digits));
    race.map(|(digits, _)| *digits)
}

fn color(algorithm: Algorithm, theme: Theme, p: Palette) -> Color32 {
    let pick = |light: [u8; 3], dark: [u8; 3]| {
        let [r, g, b] = if theme == Theme::Light { light } else { dark };
        Color32::from_rgb(r, g, b)
    };
    match algorithm {
        Algorithm::ChudnovskyBinarySplitting => p.accent,
        Algorithm::BorweinQuadratic => pick([30, 110, 210], [90, 160, 250]),
        Algorithm::MachinFormula => pick([200, 120, 0], [250, 180, 60]),
        _ => pick([0, 140, 110], [60, 200, 160]),
    }
}

/// Powers of ten around the values: 0.015 and 48 give from -2 to 2.
fn decades(values: impl Iterator<Item = f64> + Clone) -> (i32, i32) {
    let low = values.clone().fold(f64::MAX, f64::min).log10();
    let high = values.fold(f64::MIN, f64::max).log10();
    // A value exactly on the mark belongs to it despite the error of the logarithm.
    let (low, high) = ((low + 1e-9).floor() as i32, (high - 1e-9).ceil() as i32);
    (low, high.max(low + 1))
}

/// 0.001, 0.1 or 100.
fn mark(power: i32) -> String {
    let decimals = (-power).max(0) as usize;
    format!("{:.decimals$}", 10f64.powi(power))
}

/// 1.4, 27 or 3 227.
fn ratio(value: f64) -> String {
    if value < 10.0 {
        format!("{value:.1}")
    } else {
        grouped(value.round() as usize)
    }
}

impl Chart {
    /// Returns what a person wants to measure for the race.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        p: Palette,
        theme: Theme,
        t: &Texts,
        records: &[Record],
        free: bool,
    ) -> Option<(Algorithm, usize)> {
        let times = times(records);
        let digits = self
            .digits
            .filter(|digits| times.contains_key(digits))
            .or_else(|| most_interesting(&times))?;
        let mut measure = None;
        card(ui, p, |ui| {
            ui.label(RichText::new(t.race_title).size(18.0).strong());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().button_padding = egui::vec2(8.0, 6.0);
                ui.label(RichText::new(t.drawing_digits).color(p.muted));
                for count in times.keys() {
                    let label = RichText::new(grouped(*count)).size(12.0);
                    if ui.selectable_label(*count == digits, label).clicked() {
                        self.digits = Some(*count);
                    }
                }
            });
            ui.add_space(8.0);
            measure = race(ui, p, theme, t, digits, &times[&digits], free);
        });
        let grows = ALGORITHMS
            .iter()
            .any(|algorithm| line(&times, *algorithm).count() > 1);
        if grows {
            card(ui, p, |ui| {
                ui.label(RichText::new(t.growth_title).size(18.0).strong());
                ui.add_space(8.0);
                growth(ui, p, theme, t, &times);
            });
        }
        measure
    }
}

fn card(ui: &mut egui::Ui, p: Palette, content: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(p.soft)
        .corner_radius(16)
        .inner_margin(20)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui);
        });
    ui.add_space(12.0);
}

fn race(
    ui: &mut egui::Ui,
    p: Palette,
    theme: Theme,
    t: &Texts,
    digits: usize,
    known: &[(Algorithm, f64)],
    free: bool,
) -> Option<(Algorithm, usize)> {
    let (low, high) = decades(known.iter().map(|(_, time)| *time));
    // The shortest bar is also visible: the scale begins one mark earlier.
    let low = low - 1;
    let place = |seconds: f64| ((seconds.log10() - f64::from(low)) / f64::from(high - low)) as f32;
    let fastest = known.first()?.1;
    for (index, (algorithm, time)) in known.iter().enumerate() {
        ui.horizontal(|ui| {
            ui.spacing_mut().interact_size.y = 20.0;
            ui.label(title(t, *algorithm));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(seconds(t, *time, 3)).strong());
                if index > 0 {
                    let times = Message::new(|t| t.race_times).with("times", ratio(time / fastest));
                    ui.label(RichText::new(times.text(t)).size(12.0).color(p.muted));
                } else if known.len() > 1 {
                    ui.label(RichText::new(t.race_best).size(12.0).color(p.accent));
                }
            });
        });
        let size = egui::vec2(ui.available_width(), 14.0);
        let (area, _) = ui.allocate_exact_size(size, Sense::hover());
        let id = ui.id().with(("race", digits, title(t, *algorithm)));
        let part = ui.ctx().animate_value_with_time(id, place(*time), 0.5);
        grid(ui, area, p, high - low);
        let bar = egui::Rect::from_min_size(area.min, egui::vec2(area.width() * part, 14.0));
        ui.painter()
            .rect_filled(bar, 4.0, color(*algorithm, theme, p));
        ui.add_space(6.0);
    }
    scale(ui, p, t, low, high);
    let missing = ALGORITHMS.into_iter().filter(|algorithm| {
        let measured = known.iter().any(|(known, _)| known == algorithm);
        !measured && digits <= calculation::desktop_limit(*algorithm)
    });
    let missing: Vec<Algorithm> = missing.collect();
    if missing.is_empty() {
        return None;
    }
    let mut measure = None;
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t.race_add).size(12.0).color(p.muted));
        for algorithm in missing {
            let label = RichText::new(title(t, algorithm)).size(12.0);
            if ui.add_enabled(free, egui::Button::new(label)).clicked() {
                measure = Some((algorithm, digits));
            }
        }
    });
    measure
}

fn grid(ui: &egui::Ui, area: egui::Rect, p: Palette, steps: i32) {
    for step in 0..=steps {
        let x = area.left() + area.width() * step as f32 / steps as f32;
        let line = Stroke::new(1.0, p.border);
        ui.painter()
            .vline(x, area.top() - 2.0..=area.bottom() + 2.0, line);
    }
}

/// Marks under the bars. Each one is ten times longer than the one before.
fn scale(ui: &mut egui::Ui, p: Palette, t: &Texts, low: i32, high: i32) {
    let size = egui::vec2(ui.available_width(), 16.0);
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    for power in low..=high {
        let part = (power - low) as f32 / (high - low) as f32;
        let align = match power {
            _ if power == low => egui::Align2::LEFT_CENTER,
            _ if power == high => egui::Align2::RIGHT_CENTER,
            _ => egui::Align2::CENTER_CENTER,
        };
        let text = Message::new(|t| t.seconds).with("seconds", mark(power));
        let place = egui::pos2(area.left() + area.width() * part, area.center().y);
        let font = FontId::proportional(11.0);
        ui.painter().text(place, align, text.text(t), font, p.muted);
    }
    ui.label(RichText::new(t.race_note).size(12.0).color(p.muted));
}

/// Digits and seconds of one algorithm, from few digits to many.
fn line(times: &Times, algorithm: Algorithm) -> impl Iterator<Item = (f64, f64)> + '_ {
    times.iter().filter_map(move |(digits, known)| {
        let (_, time) = known.iter().find(|(known, _)| *known == algorithm)?;
        Some((*digits as f64, *time))
    })
}

fn growth(ui: &mut egui::Ui, p: Palette, theme: Theme, t: &Texts, times: &Times) {
    let (left, right) = decades(times.keys().map(|digits| *digits as f64));
    let (low, high) = decades(times.values().flatten().map(|(_, time)| *time));
    let size = egui::vec2(ui.available_width(), 260.0);
    let (area, response) = ui.allocate_exact_size(size, Sense::hover());
    let plot = egui::Rect::from_min_max(
        area.min + egui::vec2(58.0, 8.0),
        area.max - egui::vec2(28.0, 24.0),
    );
    let small = FontId::proportional(11.0);
    let part = |value: f64, from: i32, to: i32| {
        ((value.log10() - f64::from(from)) / f64::from(to - from)) as f32
    };
    let place = |(digits, time): (f64, f64)| {
        egui::pos2(
            plot.left() + plot.width() * part(digits, left, right),
            plot.bottom() - plot.height() * part(time, low, high),
        )
    };
    let edge = Stroke::new(1.0, p.border);
    for power in left..=right {
        let x = place((10f64.powi(power), 10f64.powi(low))).x;
        ui.painter().vline(x, plot.y_range(), edge);
        let below = egui::pos2(x, plot.bottom() + 12.0);
        let text = grouped(10usize.pow(power.max(0) as u32));
        let align = egui::Align2::CENTER_CENTER;
        ui.painter()
            .text(below, align, text, small.clone(), p.muted);
    }
    for power in low..=high {
        let y = place((10f64.powi(left), 10f64.powi(power))).y;
        ui.painter().hline(plot.x_range(), y, edge);
        let text = Message::new(|t| t.seconds).with("seconds", mark(power));
        let beside = egui::pos2(plot.left() - 8.0, y);
        let align = egui::Align2::RIGHT_CENTER;
        ui.painter()
            .text(beside, align, text.text(t), small.clone(), p.muted);
    }
    let pointer = response.hover_pos();
    let mut nearest: Option<(f32, String)> = None;
    for algorithm in ALGORITHMS {
        let color = color(algorithm, theme, p);
        let points: Vec<_> = line(times, algorithm).collect();
        let places = points.iter().map(|point| place(*point)).collect();
        ui.painter()
            .add(egui::Shape::line(places, Stroke::new(2.5, color)));
        for (digits, time) in points {
            let point = place((digits, time));
            ui.painter().circle_filled(point, 5.0, color);
            let away = pointer.map_or(f32::MAX, |pointer| pointer.distance(point));
            if away < nearest.as_ref().map_or(24.0, |(known, _)| *known) {
                let name = title(t, algorithm);
                let digits = grouped(digits as usize);
                nearest = Some((away, format!("{name}\n{digits} · {}", seconds(t, time, 3))));
            }
        }
    }
    if let Some((_, text)) = nearest {
        response.on_hover_text_at_pointer(text);
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().interact_size.y = 20.0;
        for algorithm in ALGORITHMS {
            if line(times, algorithm).next().is_some() {
                let dot = egui::vec2(10.0, 10.0);
                let (dot, _) = ui.allocate_exact_size(dot, Sense::hover());
                let color = color(algorithm, theme, p);
                ui.painter().circle_filled(dot.center(), 5.0, color);
                ui.label(RichText::new(title(t, algorithm)).size(12.0));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calculation::Number;
    use std::time::Duration;

    fn record(algorithm: Algorithm, digits: usize, milliseconds: u64) -> Record {
        let number = Number {
            rounded: String::new(),
            decimals: String::new(),
        };
        Record::new(
            algorithm,
            digits,
            Duration::from_millis(milliseconds),
            number,
        )
    }

    #[test]
    fn the_best_times_race() {
        use Algorithm::{BorweinQuadratic, ChudnovskyBinarySplitting, MachinFormula};
        let times = times(&[
            record(MachinFormula, 100_000, 48_408),
            record(BorweinQuadratic, 100_000, 44),
            record(BorweinQuadratic, 100_000, 43),
            record(ChudnovskyBinarySplitting, 100_000, 15),
            record(ChudnovskyBinarySplitting, 1_000_000, 0),
        ]);
        assert_eq!(
            times[&100_000],
            [
                (ChudnovskyBinarySplitting, 0.015),
                (BorweinQuadratic, 0.043),
                (MachinFormula, 48.408)
            ]
        );
        assert_eq!(times[&1_000_000], [(ChudnovskyBinarySplitting, 0.001)]);
        assert_eq!(most_interesting(&times), Some(100_000));
        assert_eq!(line(&times, ChudnovskyBinarySplitting).count(), 2);
        assert_eq!(ratio(48.408 / 0.015), "3 227");
    }
    #[test]
    fn the_scale_covers_all_values() {
        for (values, expected) in [
            (vec![0.015, 48.4], (-2, 2)),
            (vec![0.001], (-3, -2)),
            (vec![1000.0, 100_000.0], (3, 5)),
            (vec![5.0], (0, 1)),
        ] {
            assert_eq!(decades(values.iter().copied()), expected, "{values:?}");
        }
        assert_eq!(
            (mark(-3), mark(0), mark(2)),
            ("0.001".into(), "1".into(), "100".into())
        );
        assert_eq!((ratio(1.44), ratio(27.4)), ("1.4".into(), "27".into()));
    }
}
