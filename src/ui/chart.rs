//! One line on one axis from zero, with a crosshair that reads out the values.

use eframe::egui::{Align2, Id, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui, pos2, vec2};

use super::draw::{Corners, text, tooltip};
use super::theme::{Palette, mix};

const STEPS: [f32; 7] = [5.0, 10.0, 20.0, 25.0, 50.0, 100.0, 200.0];

pub struct Chart<'a> {
    pub colors: Palette,
    pub corners: Corners,
    /// The main line.
    pub line: &'a [f32],
    /// Faint single points behind it, one per step.
    pub dots: &'a [f32],
    /// Steps marked along the baseline, with how many mistakes each had.
    pub slips: &'a [u32],
    pub tip: &'a dyn Fn(usize) -> String,
    pub ends: [String; 2],
}

/// Turns steps and values into places on screen.
struct Scale {
    plot: Rect,
    count: usize,
    step: f32,
    top: f32,
}

impl Scale {
    fn x(&self, i: usize) -> f32 {
        match self.count {
            0 | 1 => self.plot.center().x,
            n => self.plot.left() + self.plot.width() * i as f32 / (n - 1) as f32,
        }
    }

    fn y(&self, value: f32) -> f32 {
        self.plot.bottom() - self.plot.height() * value / self.top
    }

    fn point(&self, (i, value): (usize, &f32)) -> Pos2 {
        pos2(self.x(i), self.y(*value))
    }

    /// The step closest to the pointer.
    fn nearest(&self, x: f32) -> usize {
        let t = ((x - self.plot.left()) / self.plot.width()).clamp(0.0, 1.0);
        (t * self.count.saturating_sub(1) as f32).round() as usize
    }
}

impl Chart<'_> {
    pub fn draw(&self, ui: &Ui, rect: Rect) {
        let painter = ui.painter();
        let scale = self.scale(rect);
        self.draw_axis(painter, &scale);
        let quiet = mix(self.colors.bg, self.colors.sub, 0.75);
        for dot in self.dots.iter().enumerate() {
            painter.circle_filled(scale.point(dot), 2.5, quiet);
        }
        self.draw_line(painter, &scale);
        for (i, _) in self.slips.iter().enumerate().filter(|(_, count)| **count > 0) {
            self.draw_slip(painter, pos2(scale.x(i), scale.plot.bottom() - 9.0));
        }
        let area = ui.interact(scale.plot.expand(8.0), Id::unique("chart"), Sense::HOVER);
        if let Some(pointer) = area.hover_pos().filter(|_| scale.count > 0) {
            self.draw_crosshair(ui, &scale, scale.nearest(pointer.x));
        }
    }

    fn scale(&self, rect: Rect) -> Scale {
        let peak = self.line.iter().chain(self.dots).copied().fold(10.0, f32::max);
        let step = STEPS.into_iter().find(|step| peak / step <= 4.0).unwrap_or(500.0);
        Scale {
            plot: Rect::from_min_max(rect.min + vec2(40.0, 8.0), rect.max - vec2(8.0, 26.0)),
            count: self.line.len().max(self.dots.len()),
            step,
            top: (peak / step).ceil() * step,
        }
    }

    fn draw_axis(&self, painter: &Painter, scale: &Scale) {
        let (colors, plot) = (&self.colors, scale.plot);
        for n in 0..=(scale.top / scale.step) as usize {
            let level = n as f32 * scale.step;
            let y = scale.y(level);
            let faint = mix(colors.bg, colors.sub, if n == 0 { 0.6 } else { 0.22 });
            painter.hline(plot.x_range(), y, Stroke::new(1.0, faint));
            let at = pos2(plot.left() - 10.0, y);
            text(painter, at, Align2::RIGHT_CENTER, level as i32, 11.0, colors.sub);
        }
        let below = plot.bottom() + 10.0;
        let [first, last] = &self.ends;
        text(painter, pos2(plot.left(), below), Align2::LEFT_TOP, first, 11.0, colors.sub);
        text(painter, pos2(plot.right(), below), Align2::RIGHT_TOP, last, 11.0, colors.sub);
    }

    fn draw_line(&self, painter: &Painter, scale: &Scale) {
        let points: Vec<Pos2> = self.line.iter().enumerate().map(|at| scale.point(at)).collect();
        if let [only] = points[..] {
            painter.circle_filled(only, 4.0, self.colors.accent);
        } else {
            self.fill(painter, &points, scale.plot.bottom());
            painter.add(Shape::line(points, Stroke::new(2.0, self.colors.accent)));
        }
    }

    fn fill(&self, painter: &Painter, points: &[Pos2], bottom: f32) {
        let mut mesh = eframe::egui::Mesh::default();
        for (i, &point) in points.iter().enumerate() {
            mesh.colored_vertex(point, self.colors.accent.gamma_multiply(0.16));
            mesh.colored_vertex(pos2(point.x, bottom), eframe::egui::Color32::TRANSPARENT);
            if i > 0 {
                let v = 2 * i as u32;
                mesh.add_triangle(v - 2, v - 1, v);
                mesh.add_triangle(v - 1, v + 1, v);
            }
        }
        painter.add(mesh);
    }

    fn draw_slip(&self, painter: &Painter, at: Pos2) {
        let stroke = Stroke::new(1.5, self.colors.error);
        painter.line_segment([at + vec2(-3.0, -3.0), at + vec2(3.0, 3.0)], stroke);
        painter.line_segment([at + vec2(-3.0, 3.0), at + vec2(3.0, -3.0)], stroke);
    }

    fn draw_crosshair(&self, ui: &Ui, scale: &Scale, i: usize) {
        let (painter, x) = (ui.painter(), scale.x(i));
        painter.vline(x, scale.plot.y_range(), Stroke::new(1.0, self.colors.sub));
        if let Some(value) = self.line.get(i) {
            let edge = Stroke::new(2.0, self.colors.bg);
            painter.circle(scale.point((i, value)), 4.5, self.colors.accent, edge);
        }
        let at = pos2(x, scale.plot.top() + 4.0);
        tooltip(ui, at, &(self.tip)(i), &self.colors, self.corners);
    }
}
