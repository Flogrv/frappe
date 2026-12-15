//! Draws the menu: a search line with the items that match under it.

use eframe::egui::{self, Align2, Id, Pos2, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};

use super::{Command, GROUPS, Group, Item, Menu, Page};
use crate::app::App;
use crate::system::i18n::tr;
use crate::ui::draw::{self, centered, text};
use crate::ui::icon::Icon;
use crate::ui::theme::{Palette, mix};

const ROW: f32 = 36.0;
/// The search line.
fn head(page: Page) -> f32 {
    if page == Page::Root { 98.0 } else { 56.0 }
}

/// What the pointer did to the items this frame.
#[derive(Default)]
struct Pointed {
    moved: Option<usize>,
    chosen: Option<Command>,
}

impl App {
    pub fn draw_menu(&mut self, ui: &mut Ui) {
        let Some(menu) = &self.menu else { return };
        let items = self.items(menu);
        let outside = self.draw_veil(ui, menu.page);
        let rows = items.len().clamp(1, rows_that_fit(ui.max_rect()));
        let rect = panel_rect(ui.max_rect(), menu.page, rows);
        let group = self.menu_header(ui, rect, menu, items.is_empty());
        let head = head(menu.page);
        let top = menu.top.min(items.len().saturating_sub(rows));
        let top = top.clamp((menu.at + 1).saturating_sub(rows), menu.at);
        let mut pointed = Pointed { moved: scrolled(ui, menu.at, items.len()), chosen: None };
        for (i, item) in items.iter().enumerate().skip(top).take(rows) {
            let corner = rect.min + vec2(8.0, head + (i - top) as f32 * ROW);
            let row = Rect::from_min_size(corner, vec2(rect.width() - 16.0, ROW));
            self.point_at(ui, row, i, item, &mut pointed);
            self.draw_item(ui, row, item, i == menu.at);
        }
        self.scroll_indicator(ui, rect, head, (top, rows, items.len()));
        if let Some(menu) = &mut self.menu {
            menu.top = top;
            if let Some(group) = group {
                menu.select_group(group);
                return;
            }
        }
        self.follow_pointer(ui.ctx(), pointed, outside && !pointer_in(ui, rect));
    }

    fn menu_header(&self, ui: &Ui, rect: Rect, menu: &Menu, empty: bool) -> Option<Group> {
        let c = &self.colors;
        let p = ui.painter();
        draw::panel(p, rect, c, self.corners);
        Icon::Search.draw(p, rect.min + vec2(27.0, 28.0), c.accent);
        let clip = rect.shrink2(vec2(16.0, 0.0));
        self.draw_query(&p.with_clip_rect(clip), rect.min + vec2(52.0, 28.0), menu);
        if empty {
            self.draw_no_match(p, rect.min + vec2(22.0, head(menu.page) + ROW / 2.0));
        }
        self.menu_groups(ui, rect, menu)
    }

    fn menu_groups(&self, ui: &Ui, rect: Rect, menu: &Menu) -> Option<Group> {
        let c = &self.colors;
        let p = ui.painter();
        if menu.page != Page::Root {
            return None;
        }
        let width = (rect.width() - 24.0) / GROUPS.len() as f32;
        for (i, (group, label)) in GROUPS.into_iter().enumerate() {
            let min = rect.min + vec2(12.0 + i as f32 * width, 53.0);
            let area = Rect::from_min_size(min, vec2(width - 2.0, 33.0));
            let hit = draw::hit(ui, area, ("group", i));
            let active = group == menu.group && menu.query.is_empty();
            if active || hit.hovered() {
                let fill = mix(c.panel, c.accent, if active { 0.14 } else { 0.05 });
                p.rect_filled(area, 8.0, fill);
            }
            let ink = if active { c.accent } else { c.sub };
            text(p, area.center(), Align2::CENTER_CENTER, tr(label), 13.0, ink);
            if hit.clicked() {
                return Some(group);
            }
        }
        None
    }

    fn scroll_indicator(
        &self,
        ui: &Ui,
        rect: Rect,
        head: f32,
        (top, rows, total): (usize, usize, usize),
    ) {
        if total <= rows {
            return;
        }
        let step = ROW * rows as f32 / total as f32;
        let at = rect.right_top() + vec2(-7.0, head + step * top as f32);
        let bar = Rect::from_min_size(at, vec2(3.0, step * rows as f32));
        ui.painter().rect_filled(bar, 2.0, self.colors.sub.gamma_multiply(0.65));
    }

    /// Dims the screen behind. Returns whether it was clicked.
    fn draw_veil(&self, ui: &Ui, page: Page) -> bool {
        let screen = ui.max_rect();
        // Themes are judged by the screen behind, so leave that one clear.
        let veil = if page == Page::Theme { 0.25 } else { 0.7 };
        ui.painter().rect_filled(screen, 0.0, self.colors.bg.gamma_multiply(veil));
        ui.interact(screen, Id::unique("veil"), Sense::CLICK | Sense::HOVER).clicked()
    }

    fn draw_query(&self, painter: &egui::Painter, at: Pos2, menu: &Menu) {
        let mut caret = at.x - 4.0;
        if menu.query.is_empty() {
            let hint = tr(menu.page.title());
            text(painter, at, Align2::LEFT_CENTER, hint, 15.0, self.colors.sub);
        } else {
            let query = text(painter, at, Align2::LEFT_CENTER, &menu.query, 15.0, self.colors.fg);
            caret = query.right() + 2.0;
        }
        let stroke = Stroke::new(2.0, self.colors.accent);
        painter.vline(caret, (at.y - 9.0)..=(at.y + 9.0), stroke);
    }

    fn draw_no_match(&self, painter: &egui::Painter, at: Pos2) {
        let label = tr("Nothing by that name");
        text(painter, at, Align2::LEFT_CENTER, label, 14.0, self.colors.sub);
    }

    fn point_at(&self, ui: &Ui, row: Rect, i: usize, item: &Item, pointed: &mut Pointed) {
        let response = draw::hit(ui, row, ("item", i));
        let at = self.menu.as_ref().map_or(0, |menu| menu.at);
        // A menu opening under a still pointer keeps its own place.
        let pointer_moved = ui.ctx().input(|i| i.pointer.delta() != Vec2::ZERO);
        if response.hovered() && pointer_moved && i != at {
            pointed.moved = Some(i);
        }
        if response.clicked() {
            pointed.chosen = Some(item.command.clone());
        }
    }

    fn draw_item(&self, ui: &Ui, row: Rect, item: &Item, on: bool) {
        let (painter, colors) = (ui.painter(), &self.colors);
        if on {
            let fill = mix(colors.panel, colors.fg, 0.07);
            painter.rect_filled(row, self.corners.small(), fill);
        }
        let mut at = row.left_center() + vec2(14.0, 0.0);
        if let Command::Choose(Page::Theme, name) = &item.command {
            self.draw_swatch(painter, at, &self.palette_of(name));
            at.x += 54.0;
        }
        let ink = if on { colors.fg } else { mix(colors.sub, colors.fg, 0.45) };
        text(painter, at, Align2::LEFT_CENTER, &item.label, 14.0, ink);
        let ink = if on { colors.accent } else { colors.sub };
        let right = row.right_center() - vec2(14.0, 0.0);
        if matches!(item.command, Command::Toggle(_)) {
            let enabled = item.value == tr("on");
            let track = Rect::from_center_size(right - vec2(17.0, 0.0), vec2(34.0, 18.0));
            painter.rect_filled(track, 9.0, if enabled { colors.accent } else { colors.sub });
            let dot = track.center() + vec2(if enabled { 8.0 } else { -8.0 }, 0.0);
            painter.circle_filled(dot, 6.0, colors.bg);
        } else {
            text(painter, right, Align2::RIGHT_CENTER, &item.value, 13.0, ink);
        }
    }

    /// Three dots in the colors of a theme.
    fn draw_swatch(&self, painter: &egui::Painter, at: Pos2, theme: &Palette) {
        let edge = Stroke::new(1.0, mix(self.colors.bg, self.colors.sub, 0.6));
        for (n, color) in [theme.bg, theme.fg, theme.accent].into_iter().enumerate() {
            painter.circle(at + vec2(6.0 + n as f32 * 15.0, 0.0), 5.5, color, edge);
        }
    }

    fn follow_pointer(&mut self, ctx: &egui::Context, pointed: Pointed, left: bool) {
        let nothing = pointed.moved.is_none() && pointed.chosen.is_none() && !left;
        if nothing {
            return;
        }
        if let (Some(menu), Some(at)) = (&mut self.menu, pointed.moved) {
            menu.at = at;
        }
        if let Some(command) = pointed.chosen {
            self.run(ctx, command);
        } else if left {
            self.leave_menu_page();
            self.menu = None;
        } else {
            self.preview();
        }
        ctx.request_repaint();
    }
}

fn rows_that_fit(screen: Rect) -> usize {
    (((screen.height() - 140.0) / ROW) as usize).clamp(3, 13)
}

fn panel_rect(screen: Rect, page: Page, rows: usize) -> Rect {
    // The top stays put while a search makes the list shorter.
    let tallest = head(page) + 8.0 + ROW * rows_that_fit(screen) as f32;
    let mut rect = centered(screen, vec2(526.0, tallest));
    if page == Page::Theme && screen.width() > 760.0 {
        rect = Rect::from_min_max(pos2(screen.right() - 344.0, rect.top()), rect.max);
        rect.max.x = screen.right() - 24.0;
    }
    rect.with_max_y(rect.top() + head(page) + 8.0 + ROW * rows as f32)
}

/// The item the mouse wheel leads to.
fn scrolled(ui: &Ui, at: usize, count: usize) -> Option<usize> {
    let wheel = ui.ctx().input(|i| i.smooth_scroll_delta().y);
    if wheel == 0.0 || count == 0 {
        return None;
    }
    Some(if wheel < 0.0 { (at + 1).min(count - 1) } else { at.saturating_sub(1) })
}

fn pointer_in(ui: &Ui, rect: Rect) -> bool {
    ui.ctx().input(|i| i.pointer.interact_pos().is_some_and(|at| rect.contains(at)))
}
