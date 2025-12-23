//! The settings page behind the gear. To add a section: a line in `Section` and a file like `about.rs`.
mod about;
mod look;
mod updates;

pub use updates::Check;

use super::{
    appearance::Palette,
    icons::{self, Icon},
    language::{Message, Texts},
    update::State,
    App,
};
use eframe::egui::{self, Align, Layout, RichText, Sense};

const MENU_WIDTH: f32 = 224.0;
const CARD_WIDTH: f32 = 680.0;
/// In a narrower window the menu is above the section, not beside it.
const WIDE: f32 = 760.0;

#[derive(PartialEq, Eq, Clone, Copy, Default)]
pub enum Section {
    #[default]
    Look,
    Updates,
    About,
}

impl Section {
    const ALL: [Self; 3] = [Self::Look, Self::Updates, Self::About];

    fn title(self, t: &Texts) -> &'static str {
        match self {
            Self::Look => t.appearance,
            Self::Updates => t.updates,
            Self::About => t.about,
        }
    }
    fn icon(self) -> Icon {
        match self {
            Self::Look => Icon::Appearance,
            Self::Updates => Icon::Updates,
            Self::About => Icon::About,
        }
    }
}

impl App {
    pub(super) fn settings_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let t = self.language.texts();
        // The scroll bar belongs to the edge of the window, not to the cards.
        ui.set_min_width(ui.available_width());
        ui.heading(t.tab_settings);
        ui.add_space(12.0);
        if ui.available_width() < WIDE {
            ui.horizontal_wrapped(|ui| self.menu(ui, p, None));
            ui.add_space(12.0);
            self.section(ui, ctx, p);
            return;
        }
        ui.horizontal_top(|ui| {
            let column = Layout::top_down(Align::Min);
            ui.allocate_ui_with_layout(egui::vec2(MENU_WIDTH, 0.0), column, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                self.menu(ui, p, Some(MENU_WIDTH));
            });
            ui.add_space(12.0);
            let rest = egui::vec2(ui.available_width(), 0.0);
            ui.allocate_ui_with_layout(rest, column, |ui| self.section(ui, ctx, p));
        });
    }
    fn section(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        match self.section {
            Section::Look => self.look_section(ui, ctx, p),
            Section::Updates => self.updates_section(ui, ctx, p),
            Section::About => self.about_section(ui, p),
        }
    }
    fn menu(&mut self, ui: &mut egui::Ui, p: Palette, width: Option<f32>) {
        let t = self.language.texts();
        for section in Section::ALL {
            let news = section == Section::Updates && self.has_news();
            if menu_item(ui, p, section, t, self.section == section, news, width).clicked() {
                self.section = section;
            }
        }
    }
    /// A new version waits for the user.
    pub(super) fn has_news(&self) -> bool {
        matches!(self.updater.state(), State::Available(_) | State::Ready(_))
    }
    pub(super) fn save_preferences(&mut self) {
        if let Err(e) = self.preferences.save() {
            self.status = Message::new(|t| t.error_settings).with("error", e);
        }
    }
}

fn menu_item(
    ui: &mut egui::Ui,
    p: Palette,
    section: Section,
    t: &Texts,
    selected: bool,
    news: bool,
    width: Option<f32>,
) -> egui::Response {
    const ICON: f32 = 20.0;
    const EDGE: f32 = 12.0;
    let color = if selected { p.ink } else { p.muted };
    let font = egui::TextStyle::Body.resolve(ui.style());
    let title = section.title(t);
    let limit = MENU_WIDTH - ICON - 3.0 * EDGE - 14.0;
    let text = ui.painter().layout(title.into(), font, color, limit);
    let own = ICON + 3.0 * EDGE + text.size().x + if news { 14.0 } else { 0.0 };
    let size = egui::vec2(width.unwrap_or(own), text.size().y.max(ICON) + 2.0 * EDGE);
    let (area, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, title)
    });
    if selected {
        ui.painter().rect_filled(area, 10.0, p.accent_soft);
    } else if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(area, 10.0, p.soft);
    }
    let middle = area.center().y;
    let start = area.left() + EDGE;
    let icon = egui::Rect::from_center_size(
        egui::pos2(start + ICON / 2.0, middle),
        egui::Vec2::splat(ICON),
    );
    icons::paint(
        ui,
        section.icon(),
        icon,
        if selected { p.accent } else { p.muted },
    );
    let place = egui::pos2(icon.right() + EDGE, middle - text.size().y / 2.0);
    ui.painter().galley(place, text, color);
    if news {
        let dot = egui::pos2(area.right() - EDGE, middle);
        ui.painter().circle_filled(dot, 4.0, p.accent);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn card(ui: &mut egui::Ui, p: Palette, title: &str, content: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(p.soft)
        .corner_radius(16)
        .inner_margin(20)
        .show(ui, |ui| {
            let width = ui.available_width().min(CARD_WIDTH);
            ui.set_width(width);
            ui.label(RichText::new(title).size(18.0).strong());
            ui.add_space(6.0);
            content(ui);
        });
    ui.add_space(12.0);
}

fn small(ui: &mut egui::Ui, p: Palette, text: impl Into<String>) {
    ui.label(RichText::new(text).size(12.0).color(p.muted));
}
