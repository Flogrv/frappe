//! A small software renderer, to look at a frame without a window.

use std::path::Path;

use eframe::egui::{Color32, Pos2, Rect, epaint};

use super::Rig;

impl Rig {
    pub fn save(&mut self, path: &Path) {
        let output = self.output.take().expect("a frame was drawn");
        let scale = output.pixels_per_point;
        let size = self.size * scale;
        let mut canvas = Canvas::new(size.x as usize, size.y as usize);
        for part in self.ctx.tessellate(output.shapes, scale) {
            let epaint::Primitive::Mesh(mesh) = part.primitive else { continue };
            let texture = &self.textures[&mesh.texture_id];
            for corners in mesh.indices.as_chunks::<3>().0 {
                let corners = [0, 1, 2].map(|i| mesh.vertices[corners[i] as usize]);
                let points = corners.map(|v| Pos2::new(v.pos.x * scale, v.pos.y * scale));
                canvas.fill(part.clip_rect * scale, &Triangle { corners, points }, texture);
            }
        }
        canvas.write(path);
    }
}

struct Triangle {
    corners: [epaint::Vertex; 3],
    points: [Pos2; 3],
}

fn edge(a: Pos2, b: Pos2, at: Pos2) -> f32 {
    (b.x - a.x) * (at.y - a.y) - (b.y - a.y) * (at.x - a.x)
}

impl Triangle {
    /// How much each corner weighs at a point. None outside the triangle.
    fn weights(&self, at: Pos2) -> Option<[f32; 3]> {
        let [a, b, c] = self.points;
        let area = edge(a, b, c);
        let sides = [(b, c), (c, a), (a, b)];
        let weights = sides.map(|(from, to)| edge(from, to, at) / area);
        // Top-left rule, so shared edges aren't blended twice.
        let owns = |(from, to): (Pos2, Pos2)| {
            let along = if area > 0.0 { to - from } else { from - to };
            along.y < 0.0 || (along.y == 0.0 && along.x > 0.0)
        };
        let inside = |i: usize| weights[i] > 0.0 || (weights[i] == 0.0 && owns(sides[i]));
        (0..3).all(inside).then_some(weights)
    }

    fn mix(&self, weights: [f32; 3], value: fn(&epaint::Vertex) -> f32) -> f32 {
        self.corners.iter().zip(weights).map(|(corner, weight)| value(corner) * weight).sum()
    }

    fn color(&self, weights: [f32; 3], texture: &epaint::ColorImage) -> [f32; 4] {
        let texel = sample(texture, self.mix(weights, |v| v.uv.x), self.mix(weights, |v| v.uv.y));
        [
            self.mix(weights, |v| v.color.r() as f32) * texel[0],
            self.mix(weights, |v| v.color.g() as f32) * texel[1],
            self.mix(weights, |v| v.color.b() as f32) * texel[2],
            self.mix(weights, |v| v.color.a() as f32) * texel[3],
        ]
    }
}

struct Canvas {
    width: usize,
    height: usize,
    pixels: Vec<[f32; 3]>,
}

impl Canvas {
    fn new(width: usize, height: usize) -> Self {
        Canvas { width, height, pixels: vec![[0.0; 3]; width * height] }
    }

    fn fill(&mut self, clip: Rect, triangle: &Triangle, texture: &epaint::ColorImage) {
        let [a, b, c] = triangle.points;
        if edge(a, b, c).abs() < 1e-6 {
            return;
        }
        let window =
            Rect::from_min_max(Pos2::ZERO, Pos2::new(self.width as f32, self.height as f32));
        let bounds = Rect::from_points(&triangle.points).intersect(clip).intersect(window);
        for y in bounds.top() as usize..bounds.bottom().ceil().max(0.0) as usize {
            for x in bounds.left() as usize..bounds.right().ceil().max(0.0) as usize {
                let at = Pos2::new(x as f32 + 0.5, y as f32 + 0.5);
                let inside = clip.contains(at) && at.x < clip.right() && at.y < clip.bottom();
                if let Some(weights) = triangle.weights(at).filter(|_| inside) {
                    self.blend(x, y, triangle.color(weights, texture));
                }
            }
        }
    }

    /// Colors come multiplied by their alpha.
    fn blend(&mut self, x: usize, y: usize, [r, g, b, alpha]: [f32; 4]) {
        let pixel = &mut self.pixels[y * self.width + x];
        for (under, over) in pixel.iter_mut().zip([r, g, b]) {
            *under = over + *under * (1.0 - alpha / 255.0);
        }
    }

    fn write(&self, path: &Path) {
        let byte = |v: &f32| v.round().clamp(0.0, 255.0) as u8;
        let bytes: Vec<u8> = self.pixels.iter().flatten().map(byte).collect();
        let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        let mut encoder = png::Encoder::new(file, self.width as u32, self.height as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.write_header().unwrap().write_image_data(&bytes).unwrap();
    }
}

/// The color between four texels, each channel 0 to 1.
fn sample(texture: &epaint::ColorImage, u: f32, v: f32) -> [f32; 4] {
    let [w, h] = texture.resolution();
    let (x, y) = ((u * w as f32 - 0.5).max(0.0), (v * h as f32 - 0.5).max(0.0));
    let (left, top) = ((x as usize).min(w - 1), (y as usize).min(h - 1));
    let (right, bottom) = ((left + 1).min(w - 1), (top + 1).min(h - 1));
    let get = |x, y| {
        let color: Color32 = texture[(x, y)];
        color.to_array().map(|v| v as f32 / 255.0)
    };
    let between = |a: [f32; 4], b: [f32; 4], t: f32| -> [f32; 4] {
        std::array::from_fn(|i| a[i] * (1.0 - t) + b[i] * t)
    };
    let upper = between(get(left, top), get(right, top), x.fract());
    let lower = between(get(left, bottom), get(right, bottom), x.fract());
    between(upper, lower, y.fract())
}
