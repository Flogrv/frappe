//! The app's state, and bringing it in line with settings and desktop.

mod frame;
mod input;
mod run;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

use crate::keyboard::Layout;
use crate::system::audio::{Audio, KeySound};
use crate::system::clock;
use crate::system::desktop::Desktop;
use crate::system::i18n;
use crate::system::store::Store;
use crate::typing::lesson;
use crate::typing::material::{Material, SUBJECTS, Subject};
use crate::typing::{Mode, Rng, Session};
use crate::ui::draw::Corners;
use crate::ui::menu::Menu;
use crate::ui::practice::Glide;
use crate::ui::theme::{self, Palette};

pub use frame::wait;
pub use input::Input;
pub use run::Finished;

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Screen {
    Practice,
    Result,
    Stats,
}

/// Where frappe looks for things and keeps them.
pub struct Folders {
    /// Omarchy's themes.
    pub themes: Vec<PathBuf>,
    pub config: PathBuf,
    pub data: PathBuf,
}

pub struct App {
    desktop: Arc<Mutex<Desktop>>,
    pub store: Store,
    pub audio: Audio,
    pub themes: Vec<(String, Palette)>,
    /// What is on screen right now, on its way to the chosen theme.
    pub colors: Palette,
    pub corners: Corners,
    pub layout: &'static Layout,
    pub subject: &'static Subject,
    pub material: Box<dyn Material>,
    pub input: Input,
    pub session: Session,
    practice_day: i64,
    /// How many characters lessons use, and the one this lesson leans on.
    pub open: usize,
    pub focus: Option<char>,
    pub finished: Option<Finished>,
    pub screen: Screen,
    pub menu: Option<Menu>,
    pub help: bool,
    pub glide: Glide,
    /// Sounds to play a moment from now, for previews.
    pending: Vec<(f64, KeySound)>,
    rng: Rng,
    pub now: f64,
    /// Seconds east of UTC.
    zone: i64,
}

impl App {
    /// `silent` leaves the sound card and the clock's time zone alone, for tests.
    pub fn new(
        ctx: &egui::Context,
        desktop: Arc<Mutex<Desktop>>,
        folders: &Folders,
        silent: bool,
    ) -> Self {
        load_font(ctx);
        let mut store = Store::open(&folders.config, &folders.data);
        // A history from before there were summaries doesn't have one yet.
        store.save_summary();
        let mut app = App::blank(
            desktop,
            store,
            theme::list(&folders.config.join("themes"), &folders.themes),
            silent,
        );
        app.settle();
        app.restart();
        app.colors = app.palette();
        app
    }

    fn blank(
        desktop: Arc<Mutex<Desktop>>,
        store: Store,
        themes: Vec<(String, Palette)>,
        silent: bool,
    ) -> Self {
        App {
            desktop,
            store,
            audio: Audio::new(silent),
            themes,
            colors: Palette::default(),
            corners: Corners(0.0),
            layout: Layout::standard(),
            subject: &SUBJECTS[0],
            material: SUBJECTS[0].load(Layout::standard()),
            input: Input::default(),
            practice_day: 0,
            session: Session::new(Mode::Lesson, &[]),
            open: lesson::START,
            focus: None,
            finished: None,
            screen: Screen::Practice,
            menu: None,
            help: false,
            glide: Glide::default(),
            pending: Vec::new(),
            rng: Rng::from_clock(),
            now: 0.0,
            zone: if silent { 0 } else { clock::zone() },
        }
    }

    pub fn palette(&self) -> Palette {
        self.palette_of(&self.store.config.theme)
    }

    /// Anything that isn't a known theme, "omarchy" included, follows the desktop.
    pub fn palette_of(&self, chosen: &str) -> Palette {
        self.themes
            .iter()
            .find(|(name, _)| name == chosen)
            .map_or_else(|| self.desktop.lock().unwrap().palette, |(_, palette)| *palette)
    }

    /// Brings everything in line with the settings and the desktop. Starts a
    /// new text only when the subject or the keyboard changed.
    pub fn settle(&mut self) {
        let desktop = self.desktop.lock().unwrap().clone();
        let config = &self.store.config;
        i18n::set_language(match config.interface.as_str() {
            "auto" => &desktop.language,
            chosen => chosen,
        });
        let layout = Layout::find(&config.board).unwrap_or(desktop.layout);
        let subject = Subject::find(&config.words).unwrap_or_else(|| usual_subject(layout));
        self.corners = Corners(desktop.rounding);
        self.input.emulated = layout != desktop.layout;
        if layout != self.layout || subject.id != self.subject.id {
            (self.layout, self.subject) = (layout, subject);
            self.material = subject.load(layout);
            self.finished = None;
            self.restart();
        }
    }

    /// The speed a character needs in lessons. Symbols take longer to reach
    /// than letters, so code asks for less.
    pub fn target(&self) -> u32 {
        let target = self.store.config.target_wpm;
        if self.material.is_code() { target * 3 / 5 } else { target }
    }

    /// The characters lessons use so far.
    pub fn open_characters(&self) -> &[char] {
        &self.material.alphabet()[..self.open]
    }

    pub fn set_mode(&mut self, mode: &str) {
        self.store.config.mode = mode.into();
        self.store.save_config();
        self.finished = None;
        self.restart();
    }
}

/// What people with this keyboard most likely want to type.
fn usual_subject(layout: &Layout) -> &'static Subject {
    let interface = if i18n::in_french() { "fr" } else { "en" };
    Subject::find(layout.language.as_deref().unwrap_or(interface)).unwrap_or(&SUBJECTS[0])
}

fn load_font(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::empty();
    let mono = FontData::from_static(include_bytes!("../../assets/JetBrainsMono-Regular.ttf"));
    fonts.font_data.insert("mono".into(), Arc::new(mono));
    for family in [FontFamily::Monospace, FontFamily::Proportional] {
        fonts.families.insert(family, vec!["mono".into()]);
    }
    ctx.set_fonts(fonts);
}
