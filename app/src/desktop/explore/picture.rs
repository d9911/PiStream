//! The digits as a picture: a path that turns with every digit, or a mosaic.
use crate::desktop::appearance::Theme;
use eframe::egui;
use resvg::tiny_skia::{
    Color, LineCap, LineJoin, Paint, PathBuilder, Pixmap, PremultipliedColorU8, Stroke, Transform,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Walk,
    Mosaic,
}

/// Colors of the digits from 0 to 9, readable on white and on black.
const COLORS: [[u8; 3]; 10] = [
    [224, 11, 65],
    [242, 84, 45],
    [247, 148, 29],
    [250, 200, 50],
    [139, 195, 74],
    [0, 168, 120],
    [0, 172, 193],
    [30, 120, 220],
    [94, 84, 200],
    [170, 60, 170],
];
/// The path changes its color so many times on the way.
const STEPS: usize = 200;

fn background(theme: Theme) -> Color {
    match theme {
        Theme::Light => Color::WHITE,
        Theme::Dark => Color::from_rgba8(22, 23, 26, 255),
    }
}

/// The visible part: how many times the picture is enlarged and which point is in the middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub zoom: f32,
    pub middle: [f32; 2],
}

impl View {
    pub const WHOLE: Self = Self {
        zoom: 1.0,
        middle: [0.5, 0.5],
    };
    /// The left top corner of the visible part, as a share of the picture.
    fn corner(self) -> [f64; 2] {
        self.middle
            .map(|middle| f64::from(middle) - 0.5 / f64::from(self.zoom))
    }
}

/// `decimals` must hold only digits.
pub fn draw(
    style: Style,
    decimals: &str,
    size: [u32; 2],
    theme: Theme,
    view: View,
) -> Option<Pixmap> {
    let mut picture = Pixmap::new(size[0], size[1])?;
    picture.fill(background(theme));
    let digits: Vec<u8> = decimals.bytes().map(|byte| byte - b'0').collect();
    match style {
        Style::Walk => walk(&mut picture, &digits, view),
        Style::Mosaic => mosaic(&mut picture, &digits, view),
    }
    Some(picture)
}

/// Every digit is a step in one of ten directions: 0 to the right, then around the circle by 36°.
fn walk(picture: &mut Pixmap, digits: &[u8], view: View) {
    let directions: Vec<(f64, f64)> = (0..10)
        .map(|digit| {
            let angle = f64::from(digit) * std::f64::consts::TAU / 10.0;
            (angle.cos(), -angle.sin())
        })
        .collect();
    let mut points = Vec::with_capacity(digits.len() + 1);
    let (mut x, mut y) = (0.0_f64, 0.0_f64);
    points.push((x, y));
    for digit in digits {
        let (dx, dy) = directions[usize::from(*digit)];
        x += dx;
        y += dy;
        points.push((x, y));
    }
    let range = |pick: fn(&(f64, f64)) -> f64| {
        points
            .iter()
            .map(pick)
            .fold((f64::MAX, f64::MIN), |(low, high), v| {
                (low.min(v), high.max(v))
            })
    };
    let ((left, right), (top, bottom)) = (range(|point| point.0), range(|point| point.1));
    let (width, height) = (f64::from(picture.width()), f64::from(picture.height()));
    let scale = (width * 0.9 / (right - left).max(1.0)).min(height * 0.9 / (bottom - top).max(1.0));
    let (zoom, corner) = (f64::from(view.zoom), view.corner());
    let place = |(x, y): (f64, f64)| {
        let x = (x - (left + right) / 2.0) * scale + width / 2.0;
        let y = (y - (top + bottom) / 2.0) * scale + height / 2.0;
        (
            ((x - corner[0] * width) * zoom) as f32,
            ((y - corner[1] * height) * zoom) as f32,
        )
    };
    let thin = (width.min(height) / 1400.0) as f32;
    let stroke = Stroke {
        width: ((scale * zoom) as f32 * 0.22).clamp(thin, thin * 6.0),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    let part = digits.len().div_ceil(STEPS).max(1);
    let last = digits.len().max(1);
    for start in (0..digits.len()).step_by(part) {
        let end = (start + part).min(digits.len());
        let mut path = PathBuilder::new();
        let (x, y) = place(points[start]);
        path.move_to(x, y);
        // Steps that are far outside of the visible part are not drawn.
        let edge = 4.0 * (stroke.width + (scale * zoom) as f32);
        let (far_x, far_y) = (width as f32 + edge, height as f32 + edge);
        let mut drawn = true;
        for point in &points[start + 1..=end] {
            let (x, y) = place(*point);
            let visible = x > -edge && y > -edge && x < far_x && y < far_y;
            if visible && drawn {
                path.line_to(x, y);
            } else if visible {
                path.move_to(x, y);
            }
            drawn = visible;
        }
        let mut paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        paint.set_color(between(start as f32 / last as f32));
        if let Some(path) = path.finish() {
            picture.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }
}

/// From the first color to the last one, smoothly.
fn between(part: f32) -> Color {
    let place = part.clamp(0.0, 1.0) * (COLORS.len() - 1) as f32;
    let index = (place as usize).min(COLORS.len() - 2);
    let share = place - index as f32;
    let mix = |channel: usize| {
        let [from, to] = [index, index + 1].map(|i| f32::from(COLORS[i][channel]));
        (from + (to - from) * share).round() as u8
    };
    Color::from_rgba8(mix(0), mix(1), mix(2), 255)
}

/// Digits row by row, each as a square of its own color. The last row may stay unfinished.
fn mosaic(picture: &mut Pixmap, digits: &[u8], view: View) {
    let (width, height) = (picture.width() as usize, picture.height() as usize);
    if digits.is_empty() {
        return;
    }
    // The largest square with which all digits fit.
    let ideal = (digits.len() as f64 * width as f64 / height as f64).sqrt();
    let mut columns = (ideal.floor() as usize).max(1);
    while (height as f64 / (width as f64 / columns as f64)).floor() as usize * columns
        < digits.len()
    {
        columns += 1;
    }
    let cell = width as f64 / columns as f64;
    let (zoom, corner) = (f64::from(view.zoom), view.corner());
    let gap = if cell * zoom >= 8.0 { cell * 0.08 } else { 0.0 };
    for (index, pixel) in picture.pixels_mut().iter_mut().enumerate() {
        let (x, y) = ((index % width) as f64 + 0.5, (index / width) as f64 + 0.5);
        let x = x / zoom + corner[0] * width as f64;
        let y = y / zoom + corner[1] * height as f64;
        let (column, row) = ((x / cell) as usize, (y / cell) as usize);
        let edge = |v: f64| v % cell < gap || v % cell > cell - gap;
        if gap > 0.0 && (edge(x) || edge(y)) {
            continue;
        }
        if let Some(digit) = digits.get(row * columns + column) {
            let [r, g, b] = COLORS[usize::from(*digit)];
            if let Some(color) = PremultipliedColorU8::from_rgba(r, g, b, 255) {
                *pixel = color;
            }
        }
    }
}

pub fn to_image(picture: &Pixmap) -> egui::ColorImage {
    let size = [picture.width() as usize, picture.height() as usize];
    egui::ColorImage::from_rgba_premultiplied(size, picture.data())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn color(picture: &Pixmap, x: u32, y: u32) -> [u8; 3] {
        let pixel = picture.pixel(x, y).expect("inside");
        [pixel.red(), pixel.green(), pixel.blue()]
    }

    #[test]
    fn mosaic_shows_every_digit_in_its_place() {
        let picture = draw(
            Style::Mosaic,
            "0123456789",
            [500, 200],
            Theme::Light,
            View::WHOLE,
        )
        .expect("drawn");
        for digit in 0..10_u32 {
            let place = (digit % 5 * 100 + 50, digit / 5 * 100 + 50);
            assert_eq!(color(&picture, place.0, place.1), COLORS[digit as usize]);
        }
        // The third square of the first row, enlarged five times.
        let view = View {
            zoom: 5.0,
            middle: [0.5, 0.25],
        };
        let part = draw(Style::Mosaic, "0123456789", [500, 200], Theme::Light, view);
        assert_eq!(color(&part.expect("drawn"), 250, 100), COLORS[2]);
        // All digits fit into any shape.
        for (count, size) in [
            (1, [9, 90]),
            (7, [90, 9]),
            (99_991, [300, 700]),
            (3, [50, 50]),
        ] {
            let digits = "5".repeat(count);
            let picture =
                draw(Style::Mosaic, &digits, size, Theme::Dark, View::WHOLE).expect("drawn");
            assert!(
                picture.pixels().iter().any(|p| p.red() == COLORS[5][0]),
                "{size:?}"
            );
        }
    }
    #[test]
    fn walk_stays_inside_the_picture() {
        for digits in ["0", "14159265358979", "0000000000", "05"] {
            for theme in [Theme::Light, Theme::Dark] {
                let picture =
                    draw(Style::Walk, digits, [300, 200], theme, View::WHOLE).expect("drawn");
                let empty = color(&picture, 0, 0);
                assert!((0..300).all(|x| color(&picture, x, 0) == empty));
                assert!((0..200).all(|y| color(&picture, 299, y) == empty));
                let inside = (0..300 * 200).any(|i| color(&picture, i % 300, i / 300) != empty);
                assert!(inside, "{digits}");
            }
        }
        assert!(draw(Style::Walk, "", [10, 10], Theme::Light, View::WHOLE).is_some());
    }
}
