//! A mode switcher with compact controls on small windows.
use eframe::egui::{Align2, Pos2, Rect, Ui, pos2, vec2};

use crate::app::{App, Screen};
use crate::system::i18n::tr;
use crate::typing::Mode;
use crate::ui::draw::{self, text};
use crate::ui::icon::Icon;
use crate::ui::menu::Menu;
use crate::ui::theme::mix;

const MODES: [(Icon, &str, &str); 5] = [
    (Icon::Lesson, "lesson", "lesson"),
    (Icon::Timer, "time", "time 30"),
    (Icon::Words, "words", "words 25"),
    (Icon::Daily, "daily", "daily"),
    (Icon::Heart, "survival", "survival"),
];

impl App {
    pub fn draw_header(&mut self, ui: &Ui, (left, width): (f32, f32), alpha: f32) {
        let y = ui.max_rect().top() + 38.0;
        self.logo(ui, pos2(left + 13.0, y), width, alpha);
        let sound = if self.store.config.muted { Icon::Mute } else { Icon::Sound };
        let mute = if self.store.config.muted { "Unmute" } else { "Mute all sounds" };
        for (i, (icon, label)) in [(Icon::Settings, "menu"), (sound, mute), (Icon::Stats, "stats")]
            .into_iter()
            .enumerate()
        {
            let at = pos2(left + width - 14.0 - i as f32 * 38.0, y);
            if self.action(ui, at, icon, tr(label), alpha) {
                match icon {
                    Icon::Settings => self.menu = Some(Menu::root(&self.store.config)),
                    Icon::Stats => self.screen = Screen::Stats,
                    _ => self.toggle_mute(),
                }
            }
        }
        let center = pos2(left + width * 0.5 - if width < 580.0 { 40.0 } else { 0.0 }, y);
        self.mode_bar(ui, center, width >= 770.0, alpha);
    }

    fn logo(&self, ui: &Ui, mark: Pos2, width: f32, alpha: f32) {
        let c = self.colors;
        Icon::Board.draw(ui.painter(), mark, c.accent.gamma_multiply(alpha));
        if width >= 580.0 {
            let at = mark + vec2(22.0, -1.0);
            text(ui.painter(), at, Align2::LEFT_CENTER, "frappe", 22.0, c.fg.gamma_multiply(alpha));
        }
    }

    fn action(&self, ui: &Ui, at: Pos2, icon: Icon, label: &str, alpha: f32) -> bool {
        let rect = Rect::from_center_size(at, vec2(34.0, 34.0));
        let response = draw::hit(ui, rect, icon);
        let mut ink = if icon == Icon::Mute { self.colors.error } else { self.colors.sub };
        if response.hovered() {
            ui.painter().rect_filled(rect, 9.0, self.colors.panel);
            draw::tooltip(
                ui,
                rect.left_bottom() + vec2(-10.0, 6.0),
                label,
                &self.colors,
                self.corners,
            );
            ink = self.colors.fg;
        }
        icon.draw(ui.painter(), at, ink.gamma_multiply(alpha));
        response.clicked()
    }

    fn mode_width(&self, ui: &Ui, label: &'static str) -> f32 {
        draw::width(ui.painter(), tr(label), 13.0) + 50.0
    }

    fn mode_bar(&mut self, ui: &Ui, center: Pos2, wide: bool, alpha: f32) {
        let widths =
            MODES.map(|(_, label, _)| if wide { self.mode_width(ui, label) } else { 39.0 });
        let bar = Rect::from_center_size(center, vec2(widths.iter().sum::<f32>() + 8.0, 42.0));
        ui.painter().rect_filled(bar, 13.0, self.colors.panel.gamma_multiply(alpha));
        let mut x = bar.left() + 4.0;
        for ((icon, label, mode), w) in MODES.into_iter().zip(widths) {
            let rect = Rect::from_min_size(pos2(x, center.y - 17.0), vec2(w, 34.0));
            let on = std::mem::discriminant(&Mode::parse(mode))
                == std::mem::discriminant(&self.session.mode);
            let response = draw::hit(ui, rect, icon);
            let state = (on, response.hovered());
            let item = (icon, wide.then_some(tr(label)));
            self.draw_mode(ui, rect, item, state, alpha);
            if response.hovered() && !wide {
                let at = rect.left_bottom() + vec2(-12.0, 8.0);
                draw::tooltip(ui, at, tr(label), &self.colors, self.corners);
            }
            if response.clicked() && !on {
                self.set_mode(mode);
            }
            x += w;
        }
    }

    fn draw_mode(
        &self,
        ui: &Ui,
        rect: Rect,
        (icon, label): (Icon, Option<&str>),
        (on, hover): (bool, bool),
        alpha: f32,
    ) {
        let c = self.colors;
        let ink = if on {
            ui.painter().rect_filled(rect, 9.0, c.accent.gamma_multiply(alpha));
            c.on_accent()
        } else if hover {
            ui.painter().rect_filled(rect, 9.0, mix(c.panel, c.fg, 0.07));
            c.fg
        } else {
            mix(c.sub, c.fg, 0.32)
        }
        .gamma_multiply(alpha);
        let mut at = rect.center();
        if let Some(label) = label {
            at.x = rect.left() + 20.0;
            text(ui.painter(), at + vec2(16.0, 0.0), Align2::LEFT_CENTER, label, 13.0, ink);
        }
        icon.draw(ui.painter(), at, ink);
    }
}
