//! Clipped drawing primitives in square pixels. Coordinates are inclusive.
pub(super) type Rgb = (u8, u8, u8);

pub(super) fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let channel = |x: u8, y: u8| (x as f32 * (1.0 - t) + y as f32 * t) as u8;
    (channel(a.0, b.0), channel(a.1, b.1), channel(a.2, b.2))
}

pub(crate) struct Canvas {
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) pixels: Vec<Rgb>,
}

impl Canvas {
    pub(super) fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![(0, 0, 0); width * height],
        }
    }

    /// Nearest-neighbour sampling keeps the edges of pixel art sharp.
    pub(super) fn fit(self, width: usize, height: usize) -> Self {
        if (width, height) == (self.width, self.height) {
            return self;
        }
        let mut output = Self::new(width, height);
        for (y, row) in output.pixels.chunks_exact_mut(width).enumerate() {
            let top = ((2 * y + 1) * self.height / (2 * height)) * self.width;
            for (x, pixel) in row.iter_mut().enumerate() {
                *pixel = self.pixels[top + (2 * x + 1) * self.width / (2 * width)];
            }
        }
        output
    }

    pub(super) fn set(&mut self, x: i32, y: i32, color: Rgb) {
        if (x as usize) < self.width && (y as usize) < self.height {
            self.pixels[y as usize * self.width + x as usize] = color;
        }
    }

    pub(super) fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        ((x as usize) < self.width && (y as usize) < self.height)
            .then(|| self.pixels[y as usize * self.width + x as usize])
    }

    /// Blend a soft elliptical pool of light into the existing pixels.
    pub(super) fn glow(
        &mut self,
        (x, y): (i32, i32),
        (rx, ry): (i32, i32),
        color: Rgb,
        opacity: f32,
    ) {
        if rx < 1 || ry < 1 {
            return;
        }
        for dy in -ry..=ry {
            let v = (dy as f32 / ry as f32).powi(2);
            for dx in -rx..=rx {
                let light = 1.0 - v - (dx as f32 / rx as f32).powi(2);
                if light > 0.0 {
                    if let Some(old) = self.get(x + dx, y + dy) {
                        self.set(x + dx, y + dy, mix(old, color, light * light * opacity));
                    }
                }
            }
        }
    }

    pub(super) fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgb) {
        let left = x0.max(0);
        let right = x1.min(self.width as i32 - 1);
        if left > right {
            return;
        }
        for y in y0.max(0)..=y1.min(self.height as i32 - 1) {
            let start = y as usize * self.width;
            self.pixels[start + left as usize..=start + right as usize].fill(color);
        }
    }

    /// Scanline fill with inclusive edges. Skip the lower endpoint of each
    /// edge when finding intersections so shared vertices count only once.
    pub(super) fn polygon(&mut self, points: &[(i32, i32)], color: Rgb) {
        let Some(mut start) = points.last().copied() else {
            return;
        };
        let (mut top, mut bottom) = (start.1, start.1);
        for &end in points {
            self.line(start.0, start.1, end.0, end.1, color);
            top = top.min(end.1);
            bottom = bottom.max(end.1);
            start = end;
        }
        let mut crossings = Vec::with_capacity(points.len());
        for y in top.max(0)..bottom.min(self.height as i32) {
            crossings.clear();
            for &(x1, y1) in points {
                let (x0, y0) = start;
                if (y0 <= y) != (y1 <= y) {
                    let t = (y - y0) as f32 / (y1 - y0) as f32;
                    crossings.push(x0 + ((x1 - x0) as f32 * t).round() as i32);
                }
                start = (x1, y1);
            }
            crossings.sort_unstable();
            let (pairs, _) = crossings.as_chunks::<2>();
            for &[left, right] in pairs {
                self.rect(left, y, right, y, color);
            }
        }
    }

    pub(super) fn oval(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, color: Rgb) {
        if ry == 0 {
            self.rect(cx - rx, cy, cx + rx, cy, color);
            return;
        }
        for dy in -ry..=ry {
            let t = dy as f32 / (ry as f32 + 0.35);
            let dx = ((rx as f32 + 0.25) * (1.0 - t * t).sqrt()).round() as i32;
            self.rect(cx - dx, cy + dy, cx + dx, cy + dy, color);
        }
    }

    pub(super) fn line(&mut self, mut x: i32, mut y: i32, x1: i32, y1: i32, color: Rgb) {
        let dx = (x1 - x).abs();
        let dy = -(y1 - y).abs();
        let sx = (x1 - x).signum();
        let sy = (y1 - y).signum();
        let mut err = dx + dy;
        loop {
            self.set(x, y, color);
            if x == x1 && y == y1 {
                break;
            }
            let twice = 2 * err;
            if twice >= dy {
                err += dy;
                x += sx;
            }
            if twice <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    pub(super) fn gradient(&mut self, y0: i32, y1: i32, top: Rgb, bottom: Rgb) {
        for y in y0.max(0)..=y1.min(self.height as i32 - 1) {
            let t = (y - y0) as f32 / (y1 - y0).max(1) as f32;
            self.rect(0, y, self.width as i32 - 1, y, mix(top, bottom, t));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const WHITE: Rgb = (255, 255, 255);
    #[test]
    fn clipped_concave_polygon_preserves_the_opening() {
        let mut c = Canvas::new(8, 8);
        let shape = [
            (-1, -1),
            (8, -1),
            (8, 7),
            (5, 7),
            (5, 2),
            (2, 2),
            (2, 7),
            (-1, 7),
        ];
        c.polygon(&shape, WHITE);
        for y in 0..8 {
            for x in 0..8 {
                let inside = y <= 2 || !(3..5).contains(&x);
                assert_eq!(c.get(x, y) == Some(WHITE), inside, "({x},{y})");
            }
        }
        let mut reversed = shape;
        reversed.reverse();
        let mut other = Canvas::new(8, 8);
        other.polygon(&reversed, WHITE);
        assert_eq!(c.pixels, other.pixels);
    }

    #[test]
    fn glow_falls_off_without_crossing_its_radius() {
        let mut c = Canvas::new(6, 4);
        c.glow((0, 0), (4, 2), WHITE, 1.);
        assert_eq!(c.get(0, 0), Some(WHITE));
        assert_eq!(c.get(2, 0), c.get(0, 1));
        assert!(c.get(2, 0).unwrap().0 > 0);
        assert_eq!(c.get(0, 2), Some((0, 0, 0)));
        assert_eq!(c.get(4, 0), Some((0, 0, 0)));
    }
}
