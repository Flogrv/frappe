//! Small drawing pieces shared by every screen.

use eframe::egui::{
    Align2, Color32, CornerRadius, FontId, Id, Painter, Pos2, Rect, Response, Sense, Stroke,
    StrokeKind, Ui, Vec2, pos2, vec2,
};

use super::theme::{Palette, mix};
use crate::system::i18n::tr;

const LINK_SIZE: f32 = 14.0;

pub fn font(size: f32) -> FontId {
    FontId::monospace(size)
}

/// Corners match the windows; small pieces never round more than 8.
#[derive(Clone, Copy)]
pub struct Corners(pub f32);

impl Corners {
    pub fn panel(self) -> CornerRadius {
        CornerRadius::same(self.0.clamp(15.0, 24.0) as u8)
    }

    pub fn small(self) -> CornerRadius {
        CornerRadius::same(self.0.clamp(5.0, 8.0) as u8)
    }
}

pub fn text(
    painter: &Painter,
    at: Pos2,
    anchor: Align2,
    text: impl ToString,
    size: f32,
    color: Color32,
) -> Rect {
    painter.text(at, anchor, text, font(size), color)
}

pub fn width(painter: &Painter, text: &str, size: f32) -> f32 {
    painter.layout_no_wrap(text.to_string(), font(size), Color32::PLACEHOLDER).size().x
}

/// The middle of the window, with margins: its left edge and its width.
pub fn column(screen: Rect, widest: f32) -> (f32, f32) {
    let margin = (screen.width() * 0.06).clamp(20.0, 80.0);
    let width = (screen.width() - margin * 2.0).min(widest);
    (screen.center().x - width / 2.0, width)
}

pub fn centered(screen: Rect, size: Vec2) -> Rect {
    Rect::from_center_size(screen.center(), size.min(screen.size() - vec2(24.0, 24.0)))
}

/// A hit area that never takes keyboard focus: Space must always type, not
/// press whatever was clicked last.
pub fn hit(ui: &Ui, rect: Rect, id: impl std::hash::Hash + std::fmt::Debug) -> Response {
    ui.interact(rect, Id::unique(id), Sense::CLICK)
        .on_hover_cursor(eframe::egui::CursorIcon::PointingHand)
}

/// Words in a row that work as buttons.
pub struct Links<'a> {
    pub ui: &'a Ui,
    pub colors: Palette,
    pub alpha: f32,
    /// Where the next one starts.
    pub at: Pos2,
}

impl Links<'_> {
    /// Adds a word with a gap after it. Returns whether it was clicked.
    pub fn add(&mut self, label: &str, on: bool, gap: f32) -> bool {
        let painter = self.ui.painter();
        let size = vec2(width(painter, label, LINK_SIZE), 20.0);
        let rect = Rect::from_min_size(self.at - vec2(0.0, 10.0), size);
        let id = ("link", label, self.at.x as i32);
        let response = hit(self.ui, rect.expand2(vec2(7.0, 6.0)), id);
        let color = match (on, response.hovered()) {
            (true, _) => self.colors.accent,
            (false, true) => self.colors.fg,
            _ => self.colors.sub,
        };
        let ink = color.gamma_multiply(self.alpha);
        text(painter, rect.left_center(), Align2::LEFT_CENTER, label, LINK_SIZE, ink);
        self.at.x = rect.right() + gap;
        response.clicked()
    }

    /// Adds a word that ends at `right`.
    pub fn add_at_right(&mut self, label: &str, right: f32) -> bool {
        self.at.x = right - width(self.ui.painter(), label, LINK_SIZE);
        self.add(label, false, 0.0)
    }
}

pub fn tooltip(ui: &Ui, at: Pos2, label: &str, colors: &Palette, corners: Corners) {
    let painter = ui
        .ctx()
        .layer_painter(eframe::egui::LayerId::new(eframe::egui::Order::Tooltip, Id::unique("tip")));
    let galley = painter.layout_no_wrap(label.to_string(), font(12.0), colors.fg);
    let size = galley.size() + vec2(20.0, 14.0);
    let screen = ui.max_rect().shrink(8.0);
    let mut min = at + vec2(12.0, 0.0);
    if min.x + size.x > screen.right() {
        min.x = at.x - size.x - 12.0;
    }
    min.x = min.x.max(screen.left());
    min.y = min.y.clamp(screen.top(), (screen.bottom() - size.y).max(screen.top()));
    let rect = Rect::from_min_size(min, size);
    painter.rect(
        rect,
        corners.small(),
        mix(colors.bg, colors.fg, 0.1),
        Stroke::new(1.0, mix(colors.bg, colors.sub, 0.5)),
        StrokeKind::Inside,
    );
    painter.galley(rect.min + vec2(10.0, 7.0), galley, colors.fg);
}

/// A panel that floats above the screen.
pub fn panel(painter: &Painter, rect: Rect, colors: &Palette, corners: Corners) {
    let edge = Stroke::new(1.0, mix(colors.bg, colors.sub, 0.32));
    let fill = mix(colors.bg, colors.fg, 0.04);
    painter.rect(rect, corners.panel(), fill, edge, StrokeKind::Inside);
}

/// A number with its name underneath.
pub struct Figure {
    pub value: String,
    pub label: &'static str,
    pub size: f32,
    pub ink: Color32,
}

impl Figure {
    pub fn draw(&self, painter: &Painter, at: Pos2, colors: &Palette) {
        let number = text(painter, at, Align2::LEFT_TOP, &self.value, self.size, self.ink);
        let below = pos2(at.x, number.bottom() + 2.0);
        text(painter, below, Align2::LEFT_TOP, tr(self.label), 12.0, colors.sub);
    }
}
