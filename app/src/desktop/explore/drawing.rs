//! The picture of the digits: choice, zoom and saving.
use super::{
    card, picture,
    picture::{Style, View},
    same,
};
use crate::{
    calculation::Number,
    desktop::{
        appearance::{grouped, primary, Palette, Theme},
        language::Texts,
        App,
    },
};
use eframe::egui::{self, Align, Layout, RichText, Sense, TextureHandle};
use std::sync::{
    mpsc::{self, Receiver, TryRecvError},
    Arc,
};

const AMOUNTS: [usize; 4] = [1_000, 10_000, 100_000, 1_000_000];
/// The long side of the picture on the screen; a saved one is larger.
const SCREEN: u32 = 2000;
/// Seconds without a change before the visible part is drawn once more.
const PAUSE: f64 = 0.25;
const LARGEST: f32 = 60.0;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Format {
    #[default]
    Square,
    Desktop,
    Phone,
}

impl Format {
    const ALL: [Self; 3] = [Self::Square, Self::Desktop, Self::Phone];

    fn title(self, t: &Texts) -> &'static str {
        match self {
            Self::Square => t.format_square,
            Self::Desktop => t.format_desktop,
            Self::Phone => t.format_phone,
        }
    }
    fn size(self) -> [u32; 2] {
        match self {
            Self::Square => [3000, 3000],
            Self::Desktop => [3840, 2160],
            Self::Phone => [1440, 3120],
        }
    }
    fn on_screen(self) -> [u32; 2] {
        let [width, height] = self.size();
        let long = width.max(height);
        [width * SCREEN / long, height * SCREEN / long]
    }
}

#[derive(Clone)]
struct Choice {
    number: Arc<Number>,
    style: Style,
    format: Format,
    amount: usize,
    theme: Theme,
    view: View,
}

impl Choice {
    fn same(&self, other: &Self) -> bool {
        same(Some(&self.number), &other.number)
            && (self.style, self.format, self.amount) == (other.style, other.format, other.amount)
            && (self.theme, self.view) == (other.theme, other.view)
    }
    fn draw(&self, size: [u32; 2]) -> Option<resvg::tiny_skia::Pixmap> {
        let decimals = &self.number.decimals;
        let digits = &decimals[..self.amount.min(decimals.len())];
        picture::draw(self.style, digits, size, self.theme, self.view)
    }
}

pub struct Drawing {
    style: Style,
    format: Format,
    amount: usize,
    /// The whole picture, and the visible part of it once more, sharp.
    whole: Option<(Choice, TextureHandle)>,
    part: Option<(Choice, TextureHandle)>,
    drawn: Option<(Choice, Receiver<egui::ColorImage>)>,
    view: View,
    /// When the view was changed last, in the time of egui.
    moved: f64,
}

impl Default for Drawing {
    fn default() -> Self {
        Self {
            style: Style::default(),
            format: Format::default(),
            amount: AMOUNTS[1],
            whole: None,
            part: None,
            drawn: None,
            view: View::WHOLE,
            moved: 0.0,
        }
    }
}

impl Drawing {
    /// Pictures are drawn in a thread of their own: a million steps take a moment.
    fn prepare(&mut self, ctx: &egui::Context, choice: Choice) {
        if let Some((wanted, receiver)) = &self.drawn {
            match receiver.try_recv() {
                Ok(image) => {
                    let texture =
                        ctx.load_texture("pi-drawing", image, egui::TextureOptions::LINEAR);
                    let ready = Some((wanted.clone(), texture));
                    if wanted.view == View::WHOLE {
                        self.whole = ready;
                    } else {
                        self.part = ready;
                    }
                    self.drawn = None;
                }
                Err(TryRecvError::Disconnected) => self.drawn = None,
                Err(TryRecvError::Empty) => return,
            }
        }
        let has = |ready: &Option<(Choice, TextureHandle)>, wanted: &Choice| {
            ready.as_ref().is_some_and(|(known, _)| known.same(wanted))
        };
        let whole = Choice {
            view: View::WHOLE,
            ..choice.clone()
        };
        if !has(&self.whole, &whole) {
            self.start(ctx, whole);
        } else if choice.view != View::WHOLE && !has(&self.part, &choice) {
            // The sharp part is drawn when the view stays still for a moment.
            let still = ctx.input(|input| input.time) - self.moved;
            if still >= PAUSE {
                self.start(ctx, choice);
            } else {
                ctx.request_repaint_after_secs((PAUSE - still) as f32);
            }
        }
    }
    fn start(&mut self, ctx: &egui::Context, choice: Choice) {
        let (sender, receiver) = mpsc::channel();
        let (work, ctx) = (choice.clone(), ctx.clone());
        let started = std::thread::Builder::new()
            .name("pistream-drawing".into())
            .spawn(move || {
                if let Some(picture) = work.draw(work.format.on_screen()) {
                    let _ = sender.send(picture::to_image(&picture));
                }
                ctx.request_repaint();
            });
        if started.is_ok() {
            self.drawn = Some((choice, receiver));
        }
    }
    fn choice(&self, number: &Arc<Number>, theme: Theme) -> Choice {
        Choice {
            number: Arc::clone(number),
            style: self.style,
            format: self.format,
            amount: self.amount,
            theme,
            view: self.view,
        }
    }
    /// Returns true when the picture has to be saved.
    fn choices(&mut self, ui: &mut egui::Ui, p: Palette, t: &Texts, available: usize) -> bool {
        ui.horizontal_wrapped(|ui| {
            for (style, label) in [
                (Style::Walk, t.drawing_walk),
                (Style::Mosaic, t.drawing_mosaic),
            ] {
                ui.selectable_value(&mut self.style, style, label);
            }
        });
        let about = match self.style {
            Style::Walk => t.about_walk,
            Style::Mosaic => t.about_mosaic,
        };
        ui.label(RichText::new(about).size(12.0).color(p.muted));
        ui.add_space(12.0);
        ui.label(RichText::new(t.drawing_digits).strong());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().button_padding = egui::vec2(8.0, 6.0);
            ui.spacing_mut().item_spacing.x = 6.0;
            for amount in AMOUNTS {
                let label = RichText::new(grouped(amount)).size(12.0);
                let button = egui::Button::selectable(self.amount == amount, label);
                if ui.add_enabled(amount <= available, button).clicked() {
                    self.amount = amount;
                }
            }
        });
        ui.add_space(12.0);
        ui.label(RichText::new(t.drawing_format).strong());
        for format in Format::ALL {
            let label = format.title(t);
            if ui
                .selectable_value(&mut self.format, format, label)
                .clicked()
            {
                self.view = View::WHOLE;
            }
        }
        ui.add_space(12.0);
        let size = egui::vec2(ui.available_width(), 44.0);
        ui.add(primary(t.save_picture, p).min_size(size)).clicked()
    }
    fn show(
        &mut self,
        ui: &mut egui::Ui,
        p: Palette,
        t: &Texts,
        number: &Arc<Number>,
        theme: Theme,
    ) {
        self.prepare(ui.ctx(), self.choice(number, theme));
        ui.vertical_centered(|ui| self.canvas(ui, p, t, theme));
        ui.add_space(4.0);
        ui.label(RichText::new(t.drawing_zoom).size(12.0).color(p.muted));
    }
    fn canvas(&mut self, ui: &mut egui::Ui, p: Palette, t: &Texts, theme: Theme) {
        let [width, height] = self.format.on_screen().map(|side| side as f32);
        // The whole picture fits under the header and the tabs of an ordinary window.
        let height_left = (ui.ctx().content_rect().height() - 372.0).clamp(300.0, 1200.0);
        let room = egui::vec2(ui.available_width(), height_left);
        let scale = (room.x / width).min(room.y / height);
        let size = egui::vec2(width * scale, height * scale);
        let (area, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Image, true, t.drawing));
        let before = self.view;
        self.move_view(ui, area, &response);
        if self.view != before {
            self.moved = ui.input(|input| input.time);
        }
        ui.painter().rect_filled(area, 0.0, p.canvas);
        let current = |ready: &&(Choice, TextureHandle)| {
            ready.0.format == self.format && ready.0.theme == theme
        };
        let paint = |texture: &TextureHandle, part: egui::Rect| {
            let white = egui::Color32::WHITE;
            ui.painter().image(texture.id(), area, part, white);
        };
        let everything = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
        let whole = self.whole.as_ref().filter(current);
        let part = self.part.as_ref().filter(current).filter(|(part, _)| {
            // Only a part of the picture that is shown now.
            let of = whole.is_some_and(|(whole, _)| {
                (whole.style, whole.amount) == (part.style, part.amount)
                    && same(Some(&whole.number), &part.number)
            });
            of && part.view == self.view
        });
        if let Some((_, texture)) = part {
            paint(texture, everything);
        } else if let Some((_, texture)) = whole {
            let middle = egui::Pos2::from(self.view.middle);
            let size = egui::Vec2::splat(1.0 / self.view.zoom);
            paint(texture, egui::Rect::from_center_size(middle, size));
        }
        let edge = egui::Stroke::new(1.0, p.border);
        ui.painter()
            .rect_stroke(area, 0.0, edge, egui::StrokeKind::Outside);
        if self
            .drawn
            .as_ref()
            .is_some_and(|(drawn, _)| drawn.view == View::WHOLE)
        {
            let place = egui::Rect::from_center_size(area.center(), egui::Vec2::splat(36.0));
            ui.put(place, egui::Spinner::new().size(36.0));
        }
    }
}

/// In a narrower window the picture is under the choices, not beside them.
const WIDE: f32 = 830.0;

impl Drawing {
    fn move_view(&mut self, ui: &egui::Ui, area: egui::Rect, response: &egui::Response) {
        if response.double_clicked() {
            self.view = View::WHOLE;
        }
        let size = area.size();
        let mut middle = egui::Vec2::from(self.view.middle);
        if response.dragged() {
            middle -= response.drag_delta() / size / self.view.zoom;
        }
        if let Some(pointer) = response.hover_pos() {
            // The wheel belongs to the picture while the pointer is over it.
            let wheel = ui.input_mut(|input| {
                let turned = std::mem::take(&mut input.smooth_scroll_delta.y);
                (turned / 200.0).exp() * input.zoom_delta()
            });
            let zoom = (self.view.zoom * wheel).clamp(1.0, LARGEST);
            // The point under the pointer stays where it is.
            let offset = (pointer - area.center()) / size;
            middle += offset / self.view.zoom - offset / zoom;
            self.view.zoom = zoom;
        }
        let half = 0.5 / self.view.zoom;
        let limits = [half, 1.0 - half].map(egui::Vec2::splat);
        self.view.middle = middle.clamp(limits[0], limits[1]).into();
    }
}

impl App {
    pub(super) fn drawing_view(&mut self, ui: &mut egui::Ui, p: Palette, number: &Arc<Number>) {
        let t = self.language.texts();
        let theme = self.preferences.theme;
        let drawing = &mut self.explore.drawing;
        let available = number.decimals.len();
        // From a short number the picture takes what there is.
        if drawing.amount > available && AMOUNTS[0] <= available {
            let fitting = AMOUNTS.into_iter().rev().find(|a| *a <= available);
            drawing.amount = fitting.unwrap_or(AMOUNTS[0]);
        }
        let mut save = false;
        if ui.available_width() < WIDE {
            save = card(ui, p, |ui| drawing.choices(ui, p, t, available));
            drawing.show(ui, p, t, number, theme);
        } else {
            ui.horizontal_top(|ui| {
                let column = Layout::top_down(Align::Min);
                ui.allocate_ui_with_layout(egui::vec2(316.0, 0.0), column, |ui| {
                    save = card(ui, p, |ui| drawing.choices(ui, p, t, available));
                });
                ui.add_space(12.0);
                let rest = egui::vec2(ui.available_width(), 0.0);
                ui.allocate_ui_with_layout(rest, column, |ui| {
                    drawing.show(ui, p, t, number, theme);
                });
            });
        }
        if save {
            // Always the whole picture, also when a part of it is on the screen.
            let choice = Choice {
                view: View::WHOLE,
                ..drawing.choice(number, theme)
            };
            let [width, height] = choice.format.size();
            let name = format!("pi-{width}x{height}.png");
            self.save_picture(&name, || choice.draw([width, height])?.encode_png().ok());
        }
    }
}
