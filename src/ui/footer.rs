//! The bottom line: what went wrong, or else a few keys to know.

use eframe::egui::{Align2, Rect, Ui, pos2, vec2};

use super::draw::{self, text};
use super::menu::{Menu, Page};
use crate::app::App;
use crate::system::i18n::{fill, tr};

const GAP: f32 = 28.0;

#[derive(Clone, Copy, Debug, Hash)]
enum Hint {
    NewText,
    Menu,
    Subject,
    Shortcuts,
}

const HINTS: [(&str, &str, Hint); 4] = [
    ("tab", "new text", Hint::NewText),
    ("esc", "menu", Hint::Menu),
    ("F4", "language", Hint::Subject),
    ("F1", "shortcuts", Hint::Shortcuts),
];

impl App {
    pub fn draw_footer(&mut self, ui: &Ui, alpha: f32) {
        // Trouble stays up even while typing: it is never hidden.
        if let Some(trouble) = self.trouble() {
            self.draw_trouble(ui, trouble);
        } else if alpha >= 0.05 {
            self.draw_hints(ui, alpha);
        }
    }

    fn trouble(&self) -> Option<String> {
        match (&self.store.trouble, &self.audio.trouble) {
            (Some(error), _) => Some(fill("Can't use your saved data: %1", error)),
            (_, Some(error)) => Some(fill("No sound: %1", error)),
            _ => None,
        }
    }

    fn draw_trouble(&self, ui: &Ui, trouble: String) {
        let (screen, ink) = (ui.max_rect(), self.colors.error);
        let galley = ui.painter().layout(trouble, draw::font(12.0), ink, screen.width() - 40.0);
        let middle = pos2(screen.center().x, screen.bottom() - 26.0);
        ui.painter().galley(middle - galley.size() / 2.0, galley, ink);
    }

    fn draw_hints(&mut self, ui: &Ui, alpha: f32) {
        let painter = ui.painter();
        let widths = HINTS.map(|(key, label, _)| {
            draw::width(painter, &format!("{key} {}", tr(label)), 12.0) + GAP
        });
        let y = ui.max_rect().bottom() - 26.0;
        let mut x = ui.max_rect().center().x - (widths.iter().sum::<f32>() - GAP) / 2.0;
        for ((key, label, hint), width) in HINTS.into_iter().zip(widths) {
            let rect = Rect::from_min_size(pos2(x, y - 12.0), vec2(width - GAP, 24.0));
            let response = draw::hit(ui, rect, ("hint", hint));
            let ink = if response.hovered() { self.colors.fg } else { self.colors.sub };
            let strong = self.colors.fg.gamma_multiply(0.8 * alpha);
            let key = format!("{key} ");
            let end = text(painter, pos2(x, y), Align2::LEFT_CENTER, key, 12.0, strong).right();
            let ink = ink.gamma_multiply(alpha);
            text(painter, pos2(end, y), Align2::LEFT_CENTER, tr(label), 12.0, ink);
            if response.clicked() {
                self.follow_hint(hint);
            }
            x += width;
        }
    }

    fn follow_hint(&mut self, hint: Hint) {
        match hint {
            Hint::NewText => self.restart(),
            Hint::Menu => self.menu = Some(Menu::root(&self.store.config)),
            Hint::Subject => self.open_picker(Page::Subject),
            Hint::Shortcuts => self.help = true,
        }
    }
}
