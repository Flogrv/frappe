//! Drives the real app without a window: events in, frames out, and a small
//! software renderer to look at them.
#![allow(dead_code)]

mod pixels;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Event, Key, Modifiers, Pos2, RawInput, Rect, TextureId, Vec2, epaint};
use frappe::app::{App, Folders};
use frappe::system::desktop::Desktop;

pub struct Rig {
    pub ctx: egui::Context,
    pub app: App,
    pub desktop: Arc<Mutex<Desktop>>,
    pub time: f64,
    pub size: Vec2,
    pub scale: f32,
    pub dir: PathBuf,
    textures: HashMap<TextureId, epaint::ColorImage>,
    output: Option<egui::FullOutput>,
}

pub fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("frappe-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

impl Rig {
    pub fn new(name: &str, desktop: Desktop) -> Self {
        let dir = scratch(name);
        std::fs::create_dir_all(dir.join("config")).unwrap();
        std::fs::write(dir.join("config/config.json"), r#"{"board": "auto"}"#).unwrap();
        Rig::at(&dir, desktop)
    }

    pub fn at(dir: &Path, desktop: Desktop) -> Self {
        let ctx = egui::Context::default();
        let desktop = Arc::new(Mutex::new(desktop));
        let folders = Folders {
            themes: vec![PathBuf::from("/usr/share/omarchy/themes")],
            config: dir.join("config"),
            data: dir.join("data"),
        };
        let mut rig = Rig {
            app: App::new(&ctx, desktop.clone(), &folders, true),
            ctx,
            desktop,
            time: 1.0,
            size: egui::vec2(1040.0, 720.0),
            scale: 1.5,
            dir: dir.into(),
            textures: HashMap::new(),
            output: None,
        };
        rig.rest();
        rig
    }

    pub fn frame(&mut self, events: Vec<Event>) {
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            time: Some(self.time),
            predicted_dt: 1.0 / 60.0,
            events,
            focused: true,
            ..Default::default()
        };
        let viewport = input.viewports.entry(input.viewport_id).or_default();
        viewport.native_pixels_per_point = Some(self.scale);
        let app = &mut self.app;
        let mut output = self.ctx.run_ui(input, |ui| app.frame(ui));
        for (id, deltas) in &output.textures_delta.set {
            for delta in deltas {
                self.load_texture(*id, delta);
            }
        }
        output.textures_delta.clear();
        self.output = Some(output);
        self.time += 1.0 / 60.0;
    }

    fn load_texture(&mut self, id: TextureId, delta: &epaint::ImageDelta) {
        let epaint::ImageData::Color(image) = &delta.image;
        let Some([x, y]) = delta.pos else {
            self.textures.insert(id, (**image).clone());
            return;
        };
        let whole = self.textures.get_mut(&id).unwrap();
        let [width, height] = image.resolution();
        for row in 0..height {
            for col in 0..width {
                whole[(x + col, y + row)] = image[(col, row)];
            }
        }
    }

    /// Lets animations finish.
    pub fn rest(&mut self) {
        for _ in 0..70 {
            self.frame(vec![]);
        }
    }

    pub fn key(&mut self, key: Key, modifiers: Modifiers) {
        for pressed in [true, false] {
            self.frame(vec![Event::Key {
                key,
                physical_key: Some(key),
                pressed,
                repeat: false,
                modifiers,
            }]);
        }
    }

    pub fn press(&mut self, key: Key) {
        self.key(key, Modifiers::NONE);
    }

    pub fn text(&mut self, text: &str) {
        for ch in text.chars() {
            self.frame(vec![Event::Text(ch.to_string())]);
        }
    }

    /// Types the expected text, slipping on every `slip`th key (0 for never).
    pub fn type_along(&mut self, count: usize, gap: f64, slip: usize) {
        for i in 1..=count {
            let Some(ch) = self.app.session.expected().filter(|_| !self.app.session.finished())
            else {
                break;
            };
            // An uneven hand, like a real one.
            self.time += gap * (0.75 + 0.5 * ((i * 7 % 11) as f64 / 10.0)) - 1.0 / 60.0;
            let wrong = slip > 0 && i % slip == 0 && ch != ' ';
            if ch == '\n' {
                self.press(Key::Enter);
            } else {
                self.text(&if wrong { "¤".to_string() } else { ch.to_string() });
            }
        }
    }

    pub fn point(&mut self, x: f32, y: f32) {
        self.frame(vec![Event::PointerMoved(Pos2::new(x, y))]);
    }
}
