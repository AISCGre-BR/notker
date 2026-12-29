//! Rasteriza os contornos da fonte embutida, sem FreeType ou fontes instaladas.
//! Cada coluna tem 128 bits. O bit 64 é o centro da primeira nota do modelo.
use ttf_parser::{Face, GlyphId, OutlineBuilder};

pub const UNIT: f32 = 16.;
type Point = (f32, f32);

struct Outline {
    scale: f32,
    origin: f32,
    first: Point,
    last: Point,
    crossings: Vec<Vec<f32>>,
}

impl Outline {
    fn line(&mut self, end: Point) {
        let (mut a, mut b) = (self.last, end);
        self.last = end;
        if a.1 > b.1 {
            std::mem::swap(&mut a, &mut b)
        }
        let low = self.origin - b.1 * self.scale;
        let high = self.origin - a.1 * self.scale;
        for y in (low.ceil().max(0.) as usize)..(high.ceil() as usize).min(128) {
            let x = b.0 + (a.0 - b.0) * (y as f32 - low) / (high - low);
            self.crossings[y].push(x * self.scale);
        }
    }
}

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.first = (x, y);
        self.last = self.first;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.line((x, y))
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (x0, y0) = self.last;
        for i in 1..=8 {
            let t = i as f32 / 8.;
            let s = 1. - t;
            self.line((
                s * s * x0 + 2. * s * t * x1 + t * t * x,
                s * s * y0 + 2. * s * t * y1 + t * t * y,
            ));
        }
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (x0, y0) = self.last;
        for i in 1..=12 {
            let t = i as f32 / 12.;
            let s = 1. - t;
            let at = |a, b, c, d| s * s * s * a + 3. * s * t * (s * b + t * c) + t * t * t * d;
            self.line((at(x0, x1, x2, x), at(y0, y1, y2, y)));
        }
    }
    fn close(&mut self) {
        self.line(self.first)
    }
}

pub fn raster(face: &Face<'_>, id: GlyphId, scale: f32, origin: f32) -> Vec<u128> {
    let mut outline = Outline {
        scale,
        origin,
        first: (0., 0.),
        last: (0., 0.),
        crossings: vec![vec![]; 128],
    };
    let Some(bounds) = face.outline_glyph(id, &mut outline) else {
        return vec![];
    };
    let start = (bounds.x_min as f32 * scale).floor();
    let mut cols = vec![0u128; ((bounds.x_max as f32 * scale).ceil() - start) as usize + 1];
    for (y, row) in outline.crossings.iter_mut().enumerate() {
        row.sort_by(f32::total_cmp);
        for pair in row.as_chunks::<2>().0 {
            let left = (pair[0] - start).round() as usize;
            let right = (pair[1] - start).round() as usize;
            for col in cols.iter_mut().take(right).skip(left) {
                *col |= 1 << y;
            }
        }
    }
    while cols.last() == Some(&0) {
        cols.pop();
    }
    cols.into_iter().skip_while(|&x| x == 0).collect()
}

pub fn shift(bits: u128, d: i32) -> u128 {
    if d < 0 {
        bits.checked_shr(d.unsigned_abs())
    } else {
        bits.checked_shl(d as u32)
    }
    .unwrap_or(0)
}
