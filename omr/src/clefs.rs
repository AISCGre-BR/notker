//! Claves no interior da pauta. As alturas permitidas são as quatro linhas,
//! e a forma precisa corresponder aos contornos da fonte inteira.
use crate::{
    Staff,
    font::{UNIT, raster, shift},
    templates::{center, faces},
};
use std::sync::OnceLock;

struct Model {
    key: char,
    cols: Vec<u128>,
    ink: i32,
}

fn models() -> &'static [Model] {
    static MODELS: OnceLock<Vec<Model>> = OnceLock::new();
    MODELS.get_or_init(|| {
        let mut models = vec![];
        for face in faces() {
            for (key, ch) in [
                ('c', '\u{e00a}'),
                ('f', '\u{e039}'),
                ('c', '\u{e00b}'),
                ('f', '\u{e03a}'),
            ] {
                let Some(id) = face.glyph_index(ch) else {
                    continue;
                };
                let scale = UNIT / 315.;
                // A fonte coloca o centro da clave meia entrelinha acima
                // da origem da nota. O bit 64 representa a linha da clave.
                let cols = raster(face, id, scale, 64. + UNIT / 2. + 67. * scale);
                if !cols.is_empty() {
                    let (_, ink) = center(&cols);
                    models.push(Model { key, cols, ink });
                }
            }
        }
        models
    })
}

pub(crate) fn identify(cols: &[u128], staff: &Staff) -> Option<(String, f32)> {
    let width = cols.len() as f32 * UNIT / staff.gap;
    if !(6.5..=20.).contains(&width) {
        return None;
    }
    let (_, total) = center(cols);
    let mut best = 0.86;
    let mut found = None;
    for model in models() {
        let ratio = width / model.cols.len() as f32;
        if !(0.76..=1.24).contains(&ratio) {
            continue;
        }
        let expected = model.ink as f32 * cols.len() as f32 / model.cols.len() as f32;
        for row in 0..4 {
            for offset in -1..=1 {
                let delta = 32 + row * 16 - 64 + offset;
                let overlap = cols
                    .iter()
                    .enumerate()
                    .map(|(i, col)| {
                        let j = (2 * i + 1) * model.cols.len() / (2 * cols.len());
                        (col & shift(model.cols[j], delta)).count_ones()
                    })
                    .sum::<u32>();
                let score =
                    2. * overlap as f32 / (total as f32 + expected) - 0.24 * (ratio - 1.).abs();
                if score > best {
                    best = score;
                    found = Some((format!("{}{}", model.key, 4 - row), score));
                }
            }
        }
    }
    found
}

/// A clave de fá pode ter duas faixas desconectadas; o custos que a
/// precede também pode tocar a clave. Procure a forma completa pelo
/// seu limite direito, sem aceitar um lobo isolado da clave de fá.
pub(crate) fn ending(cols: &[u128], end: usize, staff: &Staff) -> Option<(usize, String, f32)> {
    let min = (staff.gap * 0.45).ceil() as usize;
    let max = (staff.gap * 1.25).ceil() as usize;
    let mut best = None;
    let mut quality = 0.90;
    for width in (min..=max.min(end)).rev() {
        let start = end - width;
        if cols[start] == 0 {
            continue;
        }
        if let Some((code, score)) = identify(&cols[start..end], staff) {
            let rank = score + if code.starts_with('f') { 0.025 } else { 0. };
            if rank > quality {
                quality = rank;
                best = Some((start, code, score));
            }
        }
    }
    best
}
