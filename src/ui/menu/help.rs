use eframe::egui::{Align2, Id, Sense, Ui, vec2};

use crate::app::App;
use crate::system::i18n::tr;
use crate::ui::draw::{self, centered, text};

const ROW: f32 = 32.0;

const SHORTCUTS: [(&str, &str); 13] = [
    ("Tab", "New text"),
    ("Ctrl R", "Retry this text"),
    ("F5", "Mode"),
    ("F6", "Mute all sounds"),
    ("Esc", "Menu, or back"),
    ("Ctrl Backspace", "Erase the word"),
    ("Enter", "Next test, from a result"),
    ("F2", "Stats"),
    ("F3", "Keyboard layout"),
    ("F4", "Language to type"),
    ("F1  ?", "Shortcuts"),
    ("Ctrl + / −", "Larger or smaller"),
    ("Ctrl Q", "Quit"),
];

impl App {
    pub fn draw_help(&mut self, ui: &mut Ui) {
        let (screen, painter, colors) = (ui.max_rect(), ui.painter(), &self.colors);
        painter.rect_filled(screen, 0.0, colors.bg.gamma_multiply(0.75));
        let panel = centered(screen, vec2(480.0, 76.0 + SHORTCUTS.len() as f32 * ROW));
        draw::panel(painter, panel, colors, self.corners);
        let title = panel.min + vec2(26.0, 32.0);
        text(painter, title, Align2::LEFT_CENTER, tr("Shortcuts"), 16.0, colors.fg);
        let step = (panel.height() - 70.0) / SHORTCUTS.len() as f32;
        for (i, (key, label)) in SHORTCUTS.into_iter().enumerate() {
            let down = 60.0 + (i as f32 + 0.5) * step;
            let left = panel.left_top() + vec2(26.0, down);
            text(painter, left, Align2::LEFT_CENTER, key, 13.0, colors.accent);
            let right = panel.right_top() + vec2(-26.0, down);
            text(painter, right, Align2::RIGHT_CENTER, tr(label), 13.0, colors.fg);
        }
        if ui.interact(screen, Id::unique("help"), Sense::CLICK).clicked() {
            self.help = false;
        }
    }
}
