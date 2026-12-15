//! Single-weight icons in a 20 point square.
use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, vec2};

#[derive(Clone, Copy, Hash, Debug, PartialEq)]
pub enum Icon {
    Board,
    Lesson,
    Timer,
    Words,
    Daily,
    Heart,
    Stats,
    Sound,
    Mute,
    Settings,
    Target,
    Bolt,
    Search,
    Retry,
}

type Path = &'static [(i8, i8)];

const BOOK: Path = &[
    (0, 7),
    (-3, 5),
    (-8, 5),
    (-8, -6),
    (-3, -6),
    (0, -4),
    (3, -6),
    (8, -6),
    (8, 5),
    (3, 5),
    (0, 7),
    (0, -4),
];
const HEART: Path = &[
    (0, 7),
    (-7, 0),
    (-8, -3),
    (-7, -5),
    (-5, -7),
    (-2, -7),
    (0, -5),
    (2, -7),
    (5, -7),
    (7, -5),
    (8, -3),
    (7, 0),
    (0, 7),
];
const SPEAKER: Path = &[(-8, -3), (-5, -3), (0, -7), (0, 7), (-5, 3), (-8, 3), (-8, -3)];
const LOOP: Path =
    &[(-7, -1), (-4, -5), (0, -6), (4, -5), (7, -1), (7, 2), (4, 6), (0, 7), (-4, 6)];

impl Icon {
    pub fn draw(self, p: &Painter, at: Pos2, ink: Color32) {
        let stroke = Stroke::new(1.6, ink);
        for pairs in self.paths() {
            let points = pairs.iter().map(|&(x, y)| at + vec2(x as f32, y as f32)).collect();
            p.add(Shape::line(points, stroke));
        }
        match self {
            Self::Board => board(p, at, ink),
            Self::Timer => {
                p.circle_stroke(at + vec2(0.0, 1.0), 6.5, stroke);
            }
            Self::Daily => {
                let rect = Rect::from_center_size(at, vec2(15.0, 14.0));
                p.rect_stroke(rect, 3.0, stroke, StrokeKind::Middle);
            }
            Self::Search => {
                p.circle_stroke(at - vec2(1.5, 1.5), 5.5, stroke);
            }
            Self::Target => {
                for r in [7.0, 3.0] {
                    p.circle_stroke(at, r, stroke);
                }
            }
            Self::Settings => sliders(p, at, stroke),
            _ => {}
        }
    }

    fn paths(self) -> &'static [Path] {
        match self {
            Self::Lesson => &[BOOK],
            Self::Timer => &[&[(-3, -8), (3, -8)], &[(0, 1), (3, -2)]],
            Self::Words => {
                &[&[(-6, -3), (-6, -6), (6, -6), (6, -3)], &[(0, -6), (0, 6)], &[(-3, 6), (3, 6)]]
            }
            Self::Daily => &[
                &[(-7, -2), (7, -2)],
                &[(-4, -9), (-4, -5)],
                &[(4, -9), (4, -5)],
                &[(-3, 2), (-1, 4), (3, 0)],
            ],
            Self::Heart => &[HEART],
            Self::Stats => &[&[(-6, 7), (-6, 0)], &[(0, 7), (0, -7)], &[(6, 7), (6, -3)]],
            Self::Sound => {
                &[SPEAKER, &[(3, -3), (4, 0), (3, 3)], &[(6, -6), (8, -2), (8, 2), (6, 6)]]
            }
            Self::Mute => &[SPEAKER, &[(3, -3), (9, 3)], &[(3, 3), (9, -3)]],
            Self::Bolt => &[&[(2, -8), (-6, 1), (0, 1), (-2, 8), (6, -2), (1, -2), (2, -8)]],
            Self::Search => &[&[(3, 3), (8, 8)]],
            Self::Retry => &[&[(-7, -7), (-7, -1), (-1, -1)], LOOP],
            Self::Board | Self::Target | Self::Settings => &[],
        }
    }
}

fn sliders(p: &Painter, at: Pos2, stroke: Stroke) {
    for (y, x) in [(-6.0, -3.0), (0.0, 4.0), (6.0, -2.0)] {
        let knob = at + vec2(x, y);
        p.hline(at.x - 8.0..=knob.x - 2.0, knob.y, stroke);
        p.hline(knob.x + 2.0..=at.x + 8.0, knob.y, stroke);
        p.circle_stroke(knob, 2.0, stroke);
    }
}

fn board(p: &Painter, at: Pos2, ink: Color32) {
    p.rect_stroke(
        Rect::from_center_size(at, vec2(23.0, 16.0)),
        3.0,
        Stroke::new(2.0, ink),
        StrokeKind::Middle,
    );
    for x in [-7.5, -2.5, 2.5, 7.5] {
        for y in [-3.5, 0.0] {
            p.circle_filled(at + vec2(x, y), 1.0, ink);
        }
    }
    p.hline(at.x - 5.0..=at.x + 5.0, at.y + 4.0, Stroke::new(1.8, ink));
}
