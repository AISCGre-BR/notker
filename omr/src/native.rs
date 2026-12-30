//! Segunda comparação de figuras simples na resolução da página.
//! Em vez de reduzir a imagem a 16 bits por entrelinha, integra a
//! cobertura dos contornos vetoriais em cada pixel observado.
use crate::{
    Image, Mark, Staff,
    font::raster,
    music::Match,
    templates::{faces, templates},
};
use std::sync::OnceLock;

const DETAIL: f32 = 48.;
const ORIGIN: f32 = 64.;

struct Sample {
    index: usize,
    cols: Vec<u128>,
}

fn samples() -> &'static [Sample] {
    static SAMPLES: OnceLock<Vec<Sample>> = OnceLock::new();
    SAMPLES.get_or_init(|| {
        templates()
            .iter()
            .enumerate()
            .filter_map(|(index, t)| {
                if t.pitches.len() != 1 || matches!(t.first, "x" | "y" | "#") {
                    return None;
                }
                let scale = DETAIL / 315.;
                let cols = raster(&faces()[t.font], t.id, scale, ORIGIN + 67. * scale);
                (!cols.is_empty()).then_some(Sample { index, cols })
            })
            .collect()
    })
}

// Integra uma célula de pixel na máscara de alta resolução. O corte
// pelo intervalo é conservador nas extremidades do contorno.
fn coverage(cols: &[u128], x: i32, y: i32, dx: i32, dy: i32) -> f32 {
    let a = y.clamp(0, 128) as u32;
    let b = (y + dy).clamp(0, 128) as u32;
    if a >= b {
        return 0.;
    }
    let bits =
        (u128::MAX.checked_shl(a).unwrap_or(0)) & (u128::MAX.checked_shr(128 - b).unwrap_or(0));
    let mut n = 0;
    for i in x.max(0)..(x + dx).min(cols.len() as i32) {
        n += (cols[i as usize] & bits).count_ones();
    }
    n as f32 / (dx * dy) as f32
}

/// Revisão apenas quando a correspondência subpixel é claramente
/// melhor que a figura anterior. Nenhuma altura é alterada.
pub(crate) fn refine(im: &Image, staff: &Staff, mark: &mut Mark, isolated: bool) {
    let Some(hit) = &mark.matched else { return };
    let old = &templates()[hit.index];
    if old.pitches.len() != 1
        || !mark.signs.is_empty()
        || mark.similarity >= 0.97 && !(isolated && old.first == "diamond")
        || matches!(old.first, "x" | "y" | "#")
        || !(9. ..=45.).contains(&staff.gap)
    {
        return;
    }
    let Some(degree) = mark.code.chars().next().and_then(|c| {
        crate::templates::SCALE
            .iter()
            .position(|&p| p == c.to_ascii_lowercase() as u8)
    }) else {
        return;
    };
    let cy = staff.top + (9. - degree as f32) * staff.gap / 2.;
    let cx = (mark.left + mark.right - 1) as f32 / 2.;
    let width = (mark.right - mark.left) as f32;
    let x0 = mark.left.saturating_sub(1);
    let x1 = (mark.right + 1).min(im.width);
    let y0 = (cy - staff.gap * 1.25).floor() as i32;
    let y1 = (cy + staff.gap * 1.25).ceil() as i32;
    let mut pixels = Vec::new();
    let mut norm = 0.;
    for y in y0..=y1 {
        // A linha não pertence ao glifo. Não a compare com o contorno.
        if staff.bands.iter().any(|&(a, b)| (a..=b).contains(&y)) {
            continue;
        }
        for x in x0..x1 {
            let ink = im.ink(x, y) as f32 / 255.;
            pixels.push((x as f32, y as f32, ink));
            norm += ink * ink;
        }
    }
    if norm < 3. {
        return;
    }
    let step = DETAIL / staff.gap;
    let dx = step.round().max(1.) as i32;
    let mut best = (0., hit.index);
    let mut same = 0_f32;
    let mut diamonds = [(0_f32, hit.index); 3];
    for sample in samples() {
        let t = &templates()[sample.index];
        let w = sample.cols.len() as f32 / step;
        if !(0.70..=1.35).contains(&(width / w)) {
            continue;
        }
        let mut score = 0_f32;
        // A posição da borda dentro do pixel varia entre imagens.
        for ox in [-0.5, 0., 0.5] {
            for oy in [-0.5, 0., 0.5] {
                let mut overlap = 0.;
                let mut energy = 0.;
                let tx = (sample.cols.len() as f32 - 1.) / 2.;
                for &(x, y, ink) in &pixels {
                    let i = ((x - cx - ox) * step + tx - step / 2.).round() as i32;
                    let j = ((y - cy - oy) * step + ORIGIN - step / 2.).round() as i32;
                    let p = coverage(&sample.cols, i, j, dx, dx);
                    overlap += ink * p;
                    energy += p * p;
                }
                score = score.max(2. * overlap / (norm + energy));
            }
        }
        if isolated && t.first == "diamond" && t.suffix.is_empty() {
            let at = if t.name.starts_with("Ascendens") {
                2
            } else if t.name.starts_with("Descendens") {
                1
            } else {
                0
            };
            if score > diamonds[at].0 {
                diamonds[at] = (score, sample.index);
            }
        }
        if old.first == t.first && old.suffix == t.suffix {
            same = same.max(score);
        }
        if score > best.0 {
            best = (score, sample.index);
        }
    }
    // Variações muito pequenas de uma impressão não bastam para indicar
    // mudança de figura. O ganho é medido contra todas as fontes da classe.
    if best.0 >= 0.92
        && best.0 - same >= 0.045
        && let Some(code) = templates()[best.1].gabc(degree as i32)
        && code != mark.code
    {
        mark.code = code;
        mark.similarity = best.0;
        mark.matched = Some(Match {
            index: best.1,
            center_y: 104 - 8 * degree as i32,
        });
    }
    // Isolado, o inclinatum não precisa deduzir sua orientação do
    // movimento melódico vizinho. Em grupos, conserve a grafia automática
    // GABC: o losango pode ter exatamente a mesma aparência.
    if isolated && mark.code.len() == 1 && mark.code.as_bytes()[0].is_ascii_uppercase() {
        let (orientation, &(score, index)) = diamonds
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.0.total_cmp(&b.1.0))
            .unwrap();
        let next = diamonds
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != orientation)
            .map(|(_, v)| v.0)
            .fold(0., f32::max);
        // Contornos muito nítidos distinguem a inclinação por uma
        // margem pequena. Em imagens degradadas exija diferença maior.
        let margin = if score >= 0.97 { 0.010 } else { 0.025 };
        if orientation != 0 && score >= 0.93 && score - next >= margin {
            mark.code.push(if orientation == 1 { '0' } else { '1' });
            mark.similarity = score;
            mark.matched = Some(Match {
                index,
                center_y: 104 - 8 * degree as i32,
            });
        }
    }
}
