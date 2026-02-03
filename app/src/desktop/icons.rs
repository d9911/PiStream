//! Pictures of the interface. The SVG files are white; the color is given when they are drawn.
use eframe::egui::{self, Color32, Rect, TextureHandle};
use resvg::{tiny_skia, usvg};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Gear,
    Appearance,
    Updates,
    About,
    Stop,
    Delete,
}

impl Icon {
    fn source(self) -> &'static str {
        match self {
            Self::Gear => include_str!("../../assets/icons/interface/gear.svg"),
            Self::Appearance => include_str!("../../assets/icons/interface/appearance.svg"),
            Self::Updates => include_str!("../../assets/icons/interface/updates.svg"),
            Self::About => include_str!("../../assets/icons/interface/about.svg"),
            Self::Stop => include_str!("../../assets/icons/interface/stop.svg"),
            Self::Delete => include_str!("../../assets/icons/interface/delete.svg"),
        }
    }
}

pub fn paint(ui: &egui::Ui, icon: Icon, area: Rect, color: Color32) {
    // Drawn for the exact number of pixels, so it stays sharp on every screen.
    let pixels = (area.width() * ui.pixels_per_point()).round().max(1.0) as u32;
    let id = egui::Id::new((icon, pixels));
    let ready = ui.data(|data| data.get_temp::<TextureHandle>(id));
    let texture = ready.unwrap_or_else(|| {
        let texture = ui.ctx().load_texture(
            format!("{icon:?}-{pixels}"),
            image(icon, pixels),
            egui::TextureOptions::LINEAR,
        );
        ui.data_mut(|data| data.insert_temp(id, texture.clone()));
        texture
    });
    let whole = Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
    ui.painter().image(texture.id(), area, whole, color);
}

/// A square button with a picture. The title is shown over it and told to screen readers.
pub fn button(ui: &mut egui::Ui, icon: Icon, title: &str, color: Color32) -> egui::Response {
    let button = egui::Button::new("").min_size(egui::Vec2::splat(38.0));
    let response = ui.add(button).on_hover_text(title);
    let enabled = response.enabled();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, title));
    let place = Rect::from_center_size(response.rect.center(), egui::Vec2::splat(20.0));
    paint(ui, icon, place, color);
    response
}

fn image(icon: Icon, pixels: u32) -> egui::ColorImage {
    let picture = usvg::Tree::from_str(
        icon.source(),
        &usvg::Options::default(),
        &usvg::Resolvers::default(),
    )
    .expect("The bundled icon must be valid SVG");
    let mut canvas = tiny_skia::Pixmap::new(pixels, pixels).expect("The icon is not empty");
    let scale = pixels as f32 / picture.size().width();
    resvg::render(
        &picture,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut canvas.as_mut(),
    );
    egui::ColorImage::from_rgba_premultiplied([pixels as usize; 2], canvas.data())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_drawn_inside_its_edges() {
        for icon in [
            Icon::Gear,
            Icon::Appearance,
            Icon::Updates,
            Icon::About,
            Icon::Stop,
            Icon::Delete,
        ] {
            let image = image(icon, 48);
            let drawn = |x: usize, y: usize| image[(x, y)].a() > 0;
            assert!((0..48 * 48).any(|i| drawn(i % 48, i / 48)), "{icon:?}");
            for i in 0..48 {
                let edge = drawn(i, 0) || drawn(i, 47) || drawn(0, i) || drawn(47, i);
                assert!(!edge, "{icon:?}");
            }
        }
    }
}
