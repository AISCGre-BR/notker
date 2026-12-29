//! OCR restrito ao alfabeto latino. Os modelos são gerados a partir da
//! Latin Modern Roman. A posição das letras serve para alinhá-las aos neumas.
use crate::{Image, Staff, font::raster};
use std::sync::OnceLock;
use ttf_parser::Face;

struct Letter {
    ch: char,
    // Cobertura a 64 pixels por em. Cada coluna começa na primeira tinta.
    mask: Vec<u128>,
}

fn alphabet() -> &'static [Letter] {
    static LETTERS: OnceLock<Vec<Letter>> = OnceLock::new();
    LETTERS.get_or_init(|| {
        let face = Face::parse(include_bytes!("../../ui/fonts/lmroman10-regular.otf"), 0).unwrap();
        "abcdefghijklmnopqrstuvwxyzáéíóúýæœǽABCDEFGHIJKLMNOPQRSTUVWXYZÁÉÍÓÚÆŒ.,:*-"
            .chars()
            .filter_map(|ch| {
                let id = face.glyph_index(ch)?;
                let mask = raster(&face, id, 64. / face.units_per_em() as f32, 64.);
                (!mask.is_empty()).then_some(Letter { ch, mask })
            })
            .collect()
    })
}

#[derive(Debug, Clone)]
pub struct Character {
    pub left: usize,
    pub right: usize,
    pub ch: char,
    pub similarity: f32,
    pub(crate) baseline: f32,
    pub(crate) cap_height: Option<f32>,
}

pub(crate) fn baseline(im: &Image, s: &Staff) -> Option<i32> {
    let mut best = (0, 0);
    for y in (s.top + 3.95 * s.gap).round() as i32..=(s.top + 5.9 * s.gap).round() as i32 {
        let score = (s.left..s.right)
            .map(|x| {
                let above = im.ink(x, y - 1);
                let below = im.ink(x, y);
                above.saturating_sub(below) as usize
            })
            .sum::<usize>();
        if score > best.0 {
            best = (score, y)
        }
    }
    (best.0 >= (s.gap * 55.) as usize).then_some(best.1)
}

// Cada modelo é reduzido à resolução da página, inclusive os pixels de borda.
struct Sample {
    ch: char,
    columns: Vec<Vec<f32>>,
    norm: f32,
    dy: f32,
}

fn samples(em: f32, above: i32, below: i32, dy: f32) -> Vec<Sample> {
    let scale = 64. / em;
    let mut all = vec![];
    for l in alphabet() {
        for offset in [-0.36, 0., 0.36, 0.65] {
            let width = (l.mask.len() as f32 / scale + offset).round().max(1.) as i32;
            let mut columns = vec![];
            let mut norm = 0.;
            for x in 0..width {
                let mut col = vec![];
                let left = ((x as f32 - offset) * scale).round() as i32;
                let right = (((x + 1) as f32 - offset) * scale).round() as i32;
                for y in -above..below {
                    let a = (64. + (y as f32 + dy) * scale).round() as u32;
                    let b = (64. + ((y + 1) as f32 + dy) * scale).round() as u32;
                    let mask = (1u128 << b) - (1u128 << a);
                    let mut ink = 0;
                    for k in left..right {
                        if let Some(col) = l.mask.get(k as usize) {
                            ink += (col & mask).count_ones()
                        }
                    }
                    let value = ink as f32 / ((right - left) as f32 * (b - a) as f32);
                    norm += value * value;
                    col.push(value);
                }
                columns.push(col);
            }
            all.push(Sample {
                ch: l.ch,
                columns,
                norm,
                dy,
            });
        }
    }
    all
}

pub(crate) fn read(im: &Image, s: &Staff) -> Vec<Character> {
    let Some(base) = baseline(im, s) else {
        return vec![];
    };

    read_at(im, s, base)
}

/// A serifa fina pode terminar alguns pixels depois da última fileira de
/// hastes. A segunda leitura só vence se a fonte e a escala coincidirem.
pub(crate) fn thin_line(im: &Image, s: &Staff, base: usize) -> Option<(Vec<Character>, usize)> {
    let mut best = None;
    let mut score = 0.;
    let depth = (s.gap * 0.16).ceil() as usize;
    for k in 0..=depth.min(6) {
        let y = base + k;
        let chars = read_at(im, s, y as i32);
        let hits: Vec<_> = chars.iter().filter(|c| c.ch.is_alphabetic()).collect();
        if hits.len() < 2 {
            continue;
        }
        let gain = hits.iter().map(|c| c.similarity - 0.82).sum::<f32>();
        if gain > score {
            score = gain;
            best = Some((chars, y));
        }
    }
    best
}

fn read_at(im: &Image, s: &Staff, base: i32) -> Vec<Character> {
    // A leitura usa até 24 px por em, mesmo em páginas grandes.
    let em = (s.gap * 1.25).min(24.);
    let step = s.gap * 1.25 / em;
    let above = (em * 0.8).ceil() as i32;
    let below = (em * 0.21).ceil() as i32;
    let n = ((s.right - s.left) as f32 / step).floor() as usize;
    let pixel = |i: usize| s.left + (i as f32 * step).round() as usize;
    let mut cols = vec![];
    let mut energy = vec![0.];
    for i in 0..n {
        let mut col = vec![];
        let mut sum = 0.;
        for y in -above..below {
            let top = base + (y as f32 * step).round() as i32;
            let bottom = base + ((y + 1) as f32 * step).round() as i32;
            let mut value = 0.;
            for x in pixel(i)..pixel(i + 1) {
                for row in top..bottom {
                    value += im.ink(x, row) as f32 / 255.;
                }
            }
            value /= ((pixel(i + 1) - pixel(i)) as i32 * (bottom - top)) as f32;
            col.push(value);
            sum += value * value;
        }
        cols.push(col);
        energy.push(energy[i] + sum);
    }
    let density = |y: usize| cols.iter().map(|col| col[y]).sum::<f32>();
    let peak = (0..above as usize).map(density).fold(1., f32::max);
    let dy = 1. - (density(above as usize - 1) / peak).clamp(0.07, 0.97);
    let mut models = samples(em, above, below, dy);
    // A linha de base estimada pode cair entre dois pixels de borda.
    models.extend(samples(em, above, below, (dy - 0.32).max(-0.2)));
    let mut score = vec![0.; n + 1];
    let mut back = vec![None; n + 1];
    for i in 0..n {
        if score[i] > score[i + 1] {
            score[i + 1] = score[i];
            back[i + 1] = None;
        }
        if energy[i + 1] - energy[i] < 0.025 {
            continue;
        }
        for sample in &models {
            let end = i + sample.columns.len();
            if end > n {
                continue;
            }
            let ink = energy[end] - energy[i];
            if ink < 0.35 * sample.norm || ink > 2.6 * sample.norm {
                continue;
            }
            let mut dot = 0.;
            for (c, t) in cols[i..end].iter().zip(&sample.columns) {
                for (a, b) in c.iter().zip(t) {
                    dot += a * b;
                }
            }
            let sim = 2. * dot / (ink + sample.norm);
            // A programação dinâmica também permite pular manchas e lacunas.
            let gain = 2. * dot - sample.norm - 0.09 * ink - 0.18;
            if sim > 0.64 && score[i] + gain > score[end] {
                score[end] = score[i] + gain;
                back[end] = Some((i, sample.ch, sim, sample.dy));
            }
        }
    }
    let mut text = vec![];
    let mut i = n;
    while i > 0 {
        if let Some((start, ch, similarity, dy)) = back[i] {
            text.push(Character {
                ch,
                left: pixel(start),
                right: pixel(i),
                similarity,
                baseline: base as f32 - dy * step,
                cap_height: None,
            });
            i = start;
        } else {
            i -= 1
        }
    }
    text.reverse();
    text
}

/// A capitular costuma ficar à esquerda da primeira pauta, fora da linha
/// normal de texto. Recorta a faixa grande para não incorporar o modo.
/// No Triplex, a letra e a capitular ficam abaixo dos neumas de São Galo.
pub(crate) fn initial(im: &Image, s: &Staff, base: Option<usize>) -> Option<Character> {
    let left = s.left.saturating_sub((s.gap * 6.) as usize);
    let top = s.top.round() as i32;
    let bottom = base.map_or(top + (5.6 * s.gap) as i32, |y| {
        (y as f32 + 0.6 * s.gap) as i32
    });
    let mut rows = top..bottom;
    let mut best = 0.;
    let mut letter = None;
    let dark = |x, y| im.ink(x, y) > 100;
    let occupied = |y| (left..s.left).any(|x| dark(x, y));
    while let Some(a) = rows.find(|&y| occupied(y)) {
        let b = rows.find(|&y| !occupied(y)).unwrap_or(bottom);
        if ((b - a) as f32) < 1.9 * s.gap {
            continue;
        }
        let col = |x: &usize| (a..b).any(|y| dark(*x, y));
        let l = (left..s.left).find(col)?;
        let r = (left..s.left).rfind(col)? + 1;
        if (s.left - r) as f32 > s.gap * 1.6 {
            continue;
        }
        for t in alphabet().iter().filter(|l| l.ch.is_ascii_uppercase()) {
            let bits = t.mask.iter().fold(0, |val, c| val | *c);
            let first = bits.trailing_zeros() as usize;
            let h = 128 - bits.leading_zeros() as usize - first;
            let ratio = (r - l) as f32 * h as f32 / ((b - a) as usize * t.mask.len()) as f32;
            if !(0.72..=1.38).contains(&ratio) {
                continue;
            }
            let mut common = 0;
            let mut total = 0;
            for (i, &mask) in t.mask.iter().enumerate() {
                let x = l + (2 * i + 1) * (r - l) / (2 * t.mask.len());
                for j in 0..h {
                    let y = a + ((2 * j + 1) * (b - a) as usize / (2 * h)) as i32;
                    let pixel = dark(x, y);
                    let ink = mask & (1 << (first + j)) != 0;
                    common += usize::from(pixel && ink);
                    total += usize::from(pixel) + usize::from(ink);
                }
            }
            let sim = 2. * common as f32 / total as f32;
            if sim > best && sim > 0.67 {
                best = sim;
                letter = Some(Character {
                    ch: t.ch,
                    left: l,
                    right: r,
                    similarity: sim,
                    baseline: b as f32,
                    cap_height: Some((b - a) as f32),
                });
            }
        }
    }
    letter
}
