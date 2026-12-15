//! One frame: events in, time forward, everything drawn.

use std::time::Duration;

use eframe::egui::{self, Event, Ui};

use super::input::KeyPress;
use super::{App, Screen};

impl App {
    pub fn frame(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let (events, now, dt, focused) =
            ctx.input(|i| (i.events.clone(), i.time, i.stable_dt.min(0.05), i.focused));
        self.now = now;
        self.settle();
        // Time may have run out since the last frame, before these keys.
        self.advance_time(&ctx);
        for event in events {
            self.handle(&ctx, event);
        }
        self.top_up();
        self.play_pending(&ctx);
        if let Some(left) = self.audio.rest(now, focused) {
            wait(&ctx, left);
        }
        self.fade_to_theme(&ctx, dt);
        self.draw(ui, dt);
    }

    fn advance_time(&mut self, ctx: &egui::Context) {
        if self.session.running() {
            self.session.tick(self.now);
            if self.session.finished() {
                self.finish();
            } else if let Some(left) = self.session.remaining(self.now) {
                wait(ctx, left);
            }
        } else if self.session.mode == crate::typing::Mode::Daily
            && self.screen == Screen::Practice
            && self.practice_day != self.today()
        {
            self.restart();
        }
    }

    fn handle(&mut self, ctx: &egui::Context, event: Event) {
        match event {
            Event::Key { key, physical_key, pressed, repeat, modifiers } => {
                let physical = physical_key.unwrap_or(key);
                self.key(ctx, KeyPress { key, physical, pressed, repeat, modifiers });
            }
            Event::Text(_) if std::mem::take(&mut self.input.swallow) => {}
            Event::Text(text) => self.text(ctx, &text),
            Event::WindowFocused(true) if !self.store.config.muted => self.audio.wake(self.now),
            Event::WindowFocused(false) => self.input.keys.clear(),
            _ => {}
        }
    }

    fn play_pending(&mut self, ctx: &egui::Context) {
        let now = self.now;
        let due: Vec<_> = self.pending.extract_if(.., |entry| entry.0 <= now).collect();
        for (_, sound) in due {
            self.sound(sound);
        }
        if let Some((at, _)) = self.pending.first() {
            wait(ctx, at - now);
        }
    }

    fn fade_to_theme(&mut self, ctx: &egui::Context, dt: f32) {
        let goal = self.palette();
        if self.colors == goal || !self.store.config.motion {
            self.colors = goal;
            self.glide.fading = 0.0;
            return;
        }
        self.colors = self.colors.toward(goal, 1.0 - (-dt * 14.0).exp());
        self.glide.fading += dt;
        if self.glide.fading > 0.5 {
            // 8-bit steps stop short of the goal; land on it.
            self.colors = goal;
        }
        ctx.request_repaint();
    }

    fn draw(&mut self, ui: &mut Ui, dt: f32) {
        ui.painter().rect_filled(ui.max_rect(), 0.0, self.colors.bg);
        match self.screen {
            Screen::Practice => self.draw_practice(ui, dt),
            Screen::Result => self.draw_result(ui),
            Screen::Stats => self.draw_stats(ui),
        }
        if self.menu.is_some() {
            self.draw_menu(ui);
        }
        if self.help {
            self.draw_help(ui);
        }
    }
}

/// Draws again after a while, even if nothing happens until then.
pub fn wait(ctx: &egui::Context, seconds: f64) {
    ctx.request_repaint_after(Duration::from_secs_f64(seconds.max(0.001)));
}
