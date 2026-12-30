//! Segunda leitura estrutural de ligaduras impressas.
//! Separa a evidência das cabeças e a de suas conexões, conservando as
//! alturas propostas pelo leitor geométrico. Não usa um modelo treinado.
use crate::{
    Image, Mark, Staff,
    font::raster,
    music::Match,
    templates::{faces, templates},
};
use std::{collections::HashMap, sync::OnceLock};

struct Detail {
    index: usize,
    unit: f32,
    origin: f32,
    cols: Vec<u128>,
    heads: Vec<(f32, f32)>,
}

fn class(pitches: &[i32]) -> &'static [usize] {
    static CLASSES: OnceLock<HashMap<Vec<i32>, Vec<usize>>> = OnceLock::new();
    CLASSES
        .get_or_init(|| {
            let mut index = HashMap::<Vec<i32>, Vec<usize>>::new();
            for (i, t) in templates().iter().enumerate() {
                if (2..=4).contains(&t.pitches.len()) {
                    index.entry(t.pitches.clone()).or_default().push(i);
                }
            }
            index
        })
        .get(pitches)
        .map_or(&[], Vec::as_slice)
}

fn bits(a: i32, b: i32) -> u128 {
    let a = a.clamp(0, 128) as u32;
    let b = b.clamp(0, 128) as u32;
    if a >= b {
        return 0;
    }
    u128::MAX.checked_shl(a).unwrap_or(0) & u128::MAX.checked_shr(128 - b).unwrap_or(0)
}

fn ink(cols: &[u128], a: i32, b: i32, rows: u128) -> u32 {
    (a.max(0)..b.min(cols.len() as i32))
        .map(|x| (cols[x as usize] & rows).count_ones())
        .sum()
}

/// Centros das cabeças em cada altura esperada. A janela maximiza a
/// quantidade de tinta local ao invés de depender de uma largura fixa.
/// Impõe ordem horizontal aos centros, admitindo o empilhamento no pes.
/// Em um porrectus, a posição intermediária pode corresponder à extremidade
/// inferior da diagonal (não há uma cabeça quadrada independente).
fn heads(cols: &[u128], origin: f32, unit: f32, pitches: &[i32]) -> Vec<(f32, f32)> {
    let n = cols.len();
    let radius = (unit * 0.22).round() as i32;
    let mut scores = vec![0_f32; n];
    let mut paths = vec![vec![0; n]; pitches.len()];
    for (i, &pitch) in pitches.iter().enumerate() {
        let y = origin - pitch as f32 * unit / 2.;
        let rows = bits(y.round() as i32 - radius, y.round() as i32 + radius + 1);
        let mut next = vec![f32::NEG_INFINITY; n];
        let mut previous_best = (f32::NEG_INFINITY, 0);
        for x in 0..n {
            let local = ink(cols, x as i32 - radius, x as i32 + radius + 1, rows) as f32;
            // A primeira e a última cabeça não podem estar ambas no
            // meio da ligação se a largura do glifo comporta várias.
            let edge = if i == 0 {
                (x as f32 - unit * 0.6).max(0.)
            } else if i + 1 == pitches.len() {
                (n.saturating_sub(x + 1) as f32 - unit * 0.6).max(0.)
            } else {
                0.
            };
            let local = local - edge * unit * 0.15;
            if i == 0 {
                next[x] = local;
                continue;
            }
            // Uma nota de outra altura pode compartilhar a mesma
            // coluna, mas não deve atravessar uma cabeça anterior.
            if scores[x] > previous_best.0 {
                previous_best = (scores[x], x);
            }
            next[x] = previous_best.0 + local;
            paths[i][x] = previous_best.1;
        }
        scores = next;
    }
    let Some(mut x) = scores
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map(|(x, _)| x)
    else {
        return vec![];
    };
    let mut out = vec![];
    for (i, &pitch) in pitches.iter().enumerate().rev() {
        out.push((x as f32, origin - pitch as f32 * unit / 2.));
        x = paths[i][x];
    }
    out.reverse();
    out
}

fn detail(index: usize) -> Option<&'static Detail> {
    static CACHE: OnceLock<Vec<OnceLock<Option<Detail>>>> = OnceLock::new();
    CACHE.get_or_init(|| (0..templates().len()).map(|_| OnceLock::new()).collect())[index]
        .get_or_init(|| {
            let t = &templates()[index];
            let face = &faces()[t.font];
            let b = face.glyph_bounding_box(t.id)?;
            // Mantém o contorno inteiro inclusive nas ligaduras altas.
            // A origem é relativa à primeira nota, não ao topo do recorte.
            let height = f32::from(b.height()) / 315.;
            let unit = [48., 32., 24., 16.]
                .into_iter()
                .find(|u| height * u < 122.)?;
            let scale = unit / 315.;
            let origin = 3. + (f32::from(b.y_max) - 67.) * scale;
            let cols = raster(face, t.id, scale, origin + 67. * scale);
            if cols.is_empty() {
                return None;
            }
            let heads = heads(&cols, origin, unit, &t.pitches);
            Some(Detail {
                index,
                unit,
                origin,
                cols,
                heads,
            })
        })
        .as_ref()
}

#[derive(Clone, Copy, Default)]
struct Score {
    overlap: f32,
    norm: f32,
}

impl Score {
    fn add(&mut self, ink: f32, predicted: f32) {
        self.overlap += ink * predicted;
        self.norm += ink * ink + predicted * predicted;
    }

    fn value(self) -> f32 {
        if self.norm > 0.001 {
            2. * self.overlap / self.norm
        } else {
            0.
        }
    }
}

/// Compara a cobertura antialias na imagem e as janelas de cada cabeça.
/// A média local impede que uma grande diagonal ou uma haste longa
/// esconda a diferença entre punctum e quilisma, ou entre terminações.
fn similarity(
    model: &Detail,
    pixels: &[(f32, f32, f32)],
    gap: f32,
    cx: f32,
    cy: f32,
) -> (f32, f32) {
    let step = model.unit / gap;
    let d = step.round().max(1.) as i32;
    let tx = (model.cols.len() as f32 - 1.) / 2.;
    let mut best = (0., 0.);
    for ox in [-0.5, 0., 0.5] {
        for oy in [-0.5, 0., 0.5] {
            let mut total = Score::default();
            let mut local = [Score::default(); 4];
            for &(x, y, observed) in pixels {
                let mx = (x - cx - ox) * step + tx;
                let my = (y - cy - oy) * step + model.origin;
                let a = (mx - step / 2.).round() as i32;
                let b = (my - step / 2.).round() as i32;
                let predicted = ink(&model.cols, a, a + d, bits(b, b + d)) as f32 / (d * d) as f32;
                total.add(observed, predicted);
                for (i, &(hx, hy)) in model.heads.iter().enumerate() {
                    if (mx - hx).abs() <= model.unit * 0.38 && (my - hy).abs() <= model.unit * 0.40
                    {
                        local[i].add(observed, predicted);
                    }
                }
            }
            let global = total.value();
            let head = local[..model.heads.len()]
                .iter()
                .map(|s| s.value())
                .sum::<f32>()
                / model.heads.len() as f32;
            let combined = 0.65 * global + 0.35 * head;
            if combined > best.0 {
                best = (combined, global);
            }
        }
    }
    best
}

pub(crate) fn refine(im: &Image, staff: &Staff, mark: &mut Mark, cut_right: bool) {
    let Some(hit) = &mark.matched else { return };
    let old = &templates()[hit.index];
    if !(2..=4).contains(&old.pitches.len())
        || !mark.signs.is_empty()
        || !(9. ..=45.).contains(&staff.gap)
    {
        return;
    }
    let degree = 9 - ((hit.center_y - 32) as f32 / 8.).round() as i32;
    let Some(code) = old.gabc(degree) else { return };
    // Preserve sinais e grafias das etapas precedentes.
    if mark.code != code {
        return;
    }
    let cy = staff.top + (9. - degree as f32) * staff.gap / 2.;
    let cx = (mark.left + mark.right - 1) as f32 / 2.;
    let width = (mark.right - mark.left) as f32;
    let x0 = mark.left.saturating_sub(1);
    let x1 = (mark.right + 1).min(im.width);
    let min = *old.pitches.iter().min().unwrap();
    let max = *old.pitches.iter().max().unwrap();
    let y0 = (cy - (max as f32 / 2. + 0.9) * staff.gap).floor() as i32;
    let y1 = (cy - (min as f32 / 2. - 1.15) * staff.gap).ceil() as i32;
    let mut pixels = vec![];
    for y in y0..=y1 {
        if staff.bands.iter().any(|&(a, b)| (a..=b).contains(&y)) {
            continue;
        }
        for x in x0..x1 {
            pixels.push((x as f32, y as f32, im.ink(x, y) as f32 / 255.));
        }
    }
    let mut best = (0., 0., hit.index);
    let mut same = 0_f32;
    // Comece pela hipótese anterior. Se sua semelhança já está tão
    // próxima de 1 que nenhuma alternativa pode atingir a margem de
    // mudança, a busca restante é desnecessária.
    for i in std::iter::once(hit.index).chain(
        class(&old.pitches)
            .iter()
            .copied()
            .filter(|&i| i != hit.index),
    ) {
        let t = &templates()[i];
        // Um corte junto da nota seguinte pode apagar a extremidade
        // da última cabeça. Não infira uma liquescência nesse caso.
        if cut_right && old.suffix != t.suffix {
            continue;
        }
        let ratio = width / (t.cols.len() as f32 * staff.gap / 16.);
        if !(0.76..=1.26).contains(&ratio) {
            continue;
        }
        let Some(model) = detail(i) else { continue };
        let w = model.cols.len() as f32 / model.unit * staff.gap;
        if !(0.78..=1.24).contains(&(width / w)) {
            continue;
        }
        let (score, global) = similarity(model, &pixels, staff.gap, cx, cy);
        if t.gabc(degree).as_ref() == Some(&code) {
            same = same.max(score);
            if same > 0.984 {
                return;
            }
        }
        if score > best.0 {
            best = (score, global, model.index);
        }
    }
    let removing_quilisma =
        matches!(old.first, "w" | "W") && !matches!(templates()[best.2].first, "w" | "W");
    let margin = if removing_quilisma && old.suffix == "~" {
        0.028
    } else {
        0.016
    };
    if best.0 >= 0.92
        && best.1 >= 0.91
        && best.0 - same >= margin
        && let Some(code) = templates()[best.2].gabc(degree)
        && mark.code != code
    {
        mark.code = code;
        mark.similarity = best.1;
        mark.matched = Some(Match {
            index: best.2,
            center_y: 104 - 8 * degree,
        });
    }
}

/// Propostas de alturas para uma faixa que a programação dinâmica
/// desmembrou em várias figuras. O encaixe binário global dá a lista
/// curta; a comparação independente das cabeças decide depois.
fn shortlist(cols: &[u128], width: f32) -> Vec<(usize, i32, f32)> {
    use crate::{font::shift, templates::center};
    let (cy, total) = center(cols);
    let mut list = vec![];
    for (i, t) in templates().iter().enumerate() {
        if !(2..=4).contains(&t.pitches.len()) {
            continue;
        }
        let tw = t.cols.len() as f32;
        let ratio = width / tw;
        if !(0.72..=1.30).contains(&ratio) {
            continue;
        }
        let expected = t.ink as f32 * cols.len() as f32 / tw;
        let bound = 2. * expected.min(total as f32) / (expected + total as f32);
        if bound < 0.77 {
            continue;
        }
        let degree = 9 - ((cy - t.center + 32) as f32 / 8.).round() as i32;
        for degree in degree - 1..=degree + 1 {
            if t.pitches.iter().any(|&p| !(0..13).contains(&(degree + p))) {
                continue;
            }
            let delta = 40 - degree * 8;
            let mut best = 0_f32;
            for offset in -1..=1 {
                let overlap = cols
                    .iter()
                    .enumerate()
                    .map(|(k, &col)| {
                        let j = (2 * k + 1) * t.cols.len() / (2 * cols.len());
                        (col & shift(t.cols[j], delta + offset)).count_ones()
                    })
                    .sum::<u32>();
                best = best.max(
                    2. * overlap as f32 / (expected + total as f32) - 0.16 * (ratio - 1.).abs(),
                );
            }
            if best >= 0.76 {
                list.push((i, degree, best));
            }
        }
    }
    list.sort_unstable_by(|a, b| b.2.total_cmp(&a.2));
    // Evite que variantes de haste da mesma fonte lotem toda a lista.
    let mut seen = HashMap::new();
    list.retain(|&(i, degree, _)| {
        let key = (templates()[i].font, templates()[i].gabc(degree).unwrap());
        let count = seen.entry(key).or_insert(0);
        *count += 1;
        *count <= 2
    });
    list.truncate(16);
    list
}

/// Reúne somente uma faixa contínua com contorno de ligadura completo.
/// Aceitar uma proposta exige que ela explique a imagem inteira melhor
/// que as partes independentes, inclusive as cabeças que a partição
/// interpretava como notas adicionais.
pub(crate) fn recover(
    im: &Image,
    staff: &Staff,
    cols: &[u128],
    left: usize,
    parts: &[Mark],
) -> Option<Mark> {
    let width = cols.len() as f32 * 16. / staff.gap;
    if !(1..=4).contains(&parts.len())
        || parts.len() == 1 && parts[0].similarity >= 0.90
        || !(12. ..=68.).contains(&width)
        || !(9. ..=45.).contains(&staff.gap)
        || parts
            .iter()
            .any(|m| !m.is_note() || !m.signs.is_empty() || m.matched.is_none())
    {
        return None;
    }
    let old_pitches = parts
        .iter()
        .flat_map(|part| {
            let m = part.matched.as_ref().unwrap();
            let degree = 9 - ((m.center_y - 32) as f32 / 8.).round() as i32;
            templates()[m.index].pitches.iter().map(move |p| degree + p)
        })
        .collect::<Vec<_>>();
    if old_pitches.len() < 2 || old_pitches.len() > 6 || parts.len() > 1 && old_pitches.len() < 3 {
        return None;
    }
    let mask = cols.iter().fold(0, |a, c| a | c);
    let lo = mask.trailing_zeros() as f32;
    let hi = 128. - mask.leading_zeros() as f32;
    let y0 = (staff.top + (lo - 32.) * staff.gap / 16. - 2.).floor() as i32;
    let y1 = (staff.top + (hi - 32.) * staff.gap / 16. + 2.).ceil() as i32;
    let right = left + cols.len();
    let mut pixels = vec![];
    for y in y0..=y1 {
        if staff.bands.iter().any(|&(a, b)| (a..=b).contains(&y)) {
            continue;
        }
        for x in left..right {
            pixels.push((x as f32, y as f32, im.ink(x, y) as f32 / 255.));
        }
    }
    let mut baseline = 0.;
    let mut sum = 0.;
    for part in parts {
        let hit = part.matched.as_ref()?;
        let model = detail(hit.index)?;
        let degree = 9 - ((hit.center_y - 32) as f32 / 8.).round() as i32;
        let cy = staff.top + (9. - degree as f32) * staff.gap / 2.;
        let cx = (part.left + part.right - 1) as f32 / 2.;
        let portion = pixels
            .iter()
            .copied()
            .filter(|&(x, _, _)| x >= part.left as f32 && x < part.right as f32)
            .collect::<Vec<_>>();
        let weight = portion.iter().map(|p| p.2 * p.2).sum::<f32>();
        let (_, global) = similarity(model, &portion, staff.gap, cx, cy);
        baseline += global * weight;
        sum += weight;
    }
    if sum < 1. {
        return None;
    }
    baseline /= sum;
    let cx = (left + right - 1) as f32 / 2.;
    let mut best = (0., 0., 0usize, 0i32);
    for (i, degree, _) in shortlist(cols, width) {
        let t = &templates()[i];
        if t.pitches
            .iter()
            .map(|p| p + degree)
            .eq(old_pitches.iter().copied())
        {
            continue;
        }
        let Some(model) = detail(i) else { continue };
        let cy = staff.top + (9. - degree as f32) * staff.gap / 2.;
        let (combined, global) = similarity(model, &pixels, staff.gap, cx, cy);
        if combined > best.0 {
            best = (combined, global, i, degree);
        }
    }
    let margin = if parts.len() == 1 { 0.04 } else { 0.025 };
    if best.0 >= 0.93 && best.1 >= 0.94 && best.1 - baseline >= margin {
        Some(Mark {
            left,
            right,
            code: templates()[best.2].gabc(best.3)?,
            similarity: best.1,
            matched: Some(Match {
                index: best.2,
                center_y: 104 - 8 * best.3,
            }),
            signs: vec![],
        })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{bits, heads};

    #[test]
    fn recovers_head_sites_without_counting_thin_connections() {
        // Two square heads connected by a thin oblique stroke.
        let mut cols = vec![0u128; 22];
        cols[..8].fill(bits(60, 68));
        cols[14..].fill(bits(44, 52));
        for (i, col) in cols[8..14].iter_mut().enumerate() {
            *col = bits(59 - 2 * i as i32, 61 - 2 * i as i32);
        }
        let found = heads(&cols, 64., 16., &[0, 2]);
        assert_eq!(found.len(), 2);
        assert!((2. ..=6.).contains(&found[0].0));
        assert!((16. ..=20.).contains(&found[1].0));
        assert_eq!(found[0].1, 64.);
        assert_eq!(found[1].1, 48.);
    }

    #[test]
    fn admits_stacked_heads() {
        let mut cols = vec![bits(44, 52) | bits(60, 68); 8];
        cols[7] |= bits(51, 61);
        let found = heads(&cols, 64., 16., &[0, 2]);
        assert_eq!(found.len(), 2);
        assert!((found[0].0 - found[1].0).abs() <= 1.);
    }
}
