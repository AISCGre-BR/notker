//! Separação do Triplex impresso na ordem Laon, pauta, São Galo, letra.
//! Todas as coordenadas estão no plano retificado, em pixels.
use crate::{Image, Staff};

#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub left: usize,
    pub right: usize,
    pub top: usize,
    pub bottom: usize,
}
impl Region {
    pub fn width(self) -> usize {
        self.right - self.left
    }
    pub fn height(self) -> usize {
        self.bottom - self.top
    }
}

#[derive(Debug)]
pub struct Triplex {
    pub laon: Vec<Region>,
    pub gall: Vec<Region>,
    pub text: Vec<Region>,
    pub baseline: usize,
    /// Corpo da letra impressa, em pixels.
    pub(crate) em: Option<f32>,
}

// A tinta da letra termina em muitas colunas na mesma altura. Procuramos
// também antes da faixa esperada para evitar trocar uma letra normal por
// uma tradução ou pela pauta seguinte.
fn baseline(im: &Image, s: &Staff, rows: std::ops::Range<usize>) -> Option<usize> {
    let depth = (s.gap * 0.12).ceil() as i32;
    let mut best = (0, 0);
    for y in rows.take_while(|&y| y < im.height) {
        let ink = |x, dy| im.ink(x, y as i32 + dy) > 115;
        let votes = (s.left..s.right)
            .filter(|&x| ink(x, -1) && !ink(x, depth) && ink(x, -depth))
            .count();
        if votes > best.0 {
            best = (votes, y)
        }
    }
    (best.0 >= ((s.gap / 3.) as usize).max(6)).then_some(best.1)
}

// Com a pauta identificada, dois pixels de desnível ainda bastam para
// unir as notas. Mede a deriva das linhas sem usar as colunas das hastes.
pub(crate) fn fine_slope(im: &Image, staves: &[Staff]) -> Option<f32> {
    let mut slopes = Vec::new();
    for s in staves {
        let radius = (s.gap * 0.24).ceil() as i32;
        for k in 0..4 {
            let row = (s.top + k as f32 * s.gap).round() as i32;
            let (mut n, mut sx, mut sy, mut xx, mut xy) = (0., 0., 0., 0., 0.);
            for x in s.left..s.right {
                let (mut total, mut sum) = (0., 0.);
                for dy in -radius..=radius {
                    let weight = im.ink(x, row + dy).saturating_sub(40) as f64;
                    total += weight;
                    sum += dy as f64 * weight;
                }
                if total < 80. || total > f64::from(s.gap) * 50. {
                    continue;
                }
                let x = x as f64;
                let y = sum / total;
                n += 1.;
                sx += x;
                sy += y;
                xx += x * x;
                xy += x * y;
            }
            if n > 10. {
                slopes.push(((n * xy - sx * sy) / (n * xx - sx * sx)) as f32)
            }
        }
    }
    slopes.sort_by(f32::total_cmp);
    let slope = *slopes.get(slopes.len() / 2)?;
    ((1.0..=im.width as f32 * 0.053).contains(&(slope.abs() * im.width as f32))).then_some(slope)
}

pub(crate) fn candidates(im: &Image, staves: &[Staff]) -> Vec<Option<usize>> {
    let limit = |i: usize, s: &Staff| {
        staves
            .get(i + 1)
            .map_or(im.height, |next| (next.top - s.gap * 1.3) as usize)
    };
    let mut bases: Vec<_> = staves
        .iter()
        .enumerate()
        .map(|(i, s)| {
            baseline(
                im,
                s,
                (s.top + 4. * s.gap).round() as usize
                    ..((s.top + 9.5 * s.gap).round() as usize).min(limit(i, s)),
            )
        })
        .collect();
    // Poucas sílabas podem perder a votação para um neuma. Volte a procurar
    // perto da altura habitual, sem ultrapassar o limite da pauta seguinte.
    let mut depths: Vec<_> = staves
        .iter()
        .zip(&bases)
        .filter_map(|(s, b)| Some(((*b)? as f32 - s.top) / s.gap))
        .collect();
    depths.sort_by(f32::total_cmp);
    if depths.len() >= 3 {
        let median = depths[depths.len() / 2];
        if median >= 6. {
            for (i, (s, b)) in staves.iter().zip(&mut bases).enumerate() {
                if b.is_none_or(|y| (y as f32) < s.top + 6. * s.gap) {
                    let y = s.top + s.gap * median;
                    let range =
                        (y - 0.45 * s.gap) as usize..((y + 0.45 * s.gap) as usize).min(limit(i, s));
                    if let Some(row) = baseline(im, s, range) {
                        *b = Some(row);
                    }
                }
            }
        }
    }
    bases
}

// Componente de 8 vizinhos. Um traço ligado à pauta continua a pertencer
// à música mesmo se ultrapassar a primeira ou a última linha.
fn components(im: &Image, area: Region, mut visit: impl FnMut(Region, &[usize])) {
    let w = area.width();
    let mut seen = vec![false; w * area.height()];
    let mut pixels = vec![];
    for y in area.top..area.bottom {
        for x in area.left..area.right {
            let key = |x, y| (y - area.top) * w + (x - area.left);
            if seen[key(x, y)] || im.ink(x, y as i32) < 128 {
                continue;
            }
            let mut r = Region {
                left: x,
                right: x + 1,
                top: y,
                bottom: y + 1,
            };
            seen[key(x, y)] = true;
            pixels.clear();
            pixels.push(y * im.width + x);
            let mut i = 0;
            while i < pixels.len() {
                let (cx, cy) = (pixels[i] % im.width, pixels[i] / im.width);
                i += 1;
                for yy in cy.saturating_sub(1).max(area.top)..=(cy + 1).min(area.bottom - 1) {
                    for xx in cx.saturating_sub(1).max(area.left)..=(cx + 1).min(area.right - 1) {
                        if !seen[key(xx, yy)] && im.ink(xx, yy as i32) >= 128 {
                            seen[key(xx, yy)] = true;
                            pixels.push(yy * im.width + xx);
                            r.left = r.left.min(xx);
                            r.right = r.right.max(xx + 1);
                            r.top = r.top.min(yy);
                            r.bottom = r.bottom.max(yy + 1);
                        }
                    }
                }
            }
            visit(r, &pixels);
        }
    }
}

pub(crate) fn separate(
    im: &Image,
    s: &Staff,
    base: usize,
    previous: usize,
    mask: Option<&mut Image>,
) -> Option<Triplex> {
    let g = s.gap;
    // O desenho mais compacto de uma faixa NABC pode deixar a letra
    // a menos de seis entrelinhas do topo. Ainda exigimos componentes
    // independentes da pauta e uma linha de texto na validação abaixo.
    let lower = base as f32 >= s.top + 5.80 * g;
    let mut layers = Triplex {
        laon: vec![],
        gall: vec![],
        text: vec![],
        baseline: base,
        em: None,
    };
    let area = Region {
        left: s.left,
        right: s.right,
        top: ((s.top - 4.2 * g) as usize).max(previous),
        bottom: (base + (g * 0.35) as usize).min(im.height),
    };
    if area.top >= area.bottom {
        return None;
    }
    let mut remove = Vec::new();
    let mut accents = Vec::new();
    components(im, area, |r, pixels| {
        if r.top as f32 <= s.top + 3.18 * g && r.bottom as f32 >= s.top - 0.18 * g {
            return;
        }
        if !lower && r.top as f32 > s.top {
            return;
        }
        remove.extend_from_slice(pixels);
        if (pixels.len() as f32) < (g * g * 0.008).max(2.) {
            return;
        }
        if (r.bottom as f32) < s.top {
            layers.laon.push(r);
        } else if r.bottom as f32 >= base as f32 - 0.42 * g {
            layers.text.push(r);
        } else if r.bottom as f32 >= base as f32 - 1.2 * g {
            accents.push(r);
        } else {
            layers.gall.push(r);
        }
    });
    for r in accents {
        // Pontos e acentos logo acima de uma letra ficam com a letra.
        // Um sinal de São Galo no mesmo lugar é mais alto.
        if (r.height() as f32) < g * 0.42
            && let Some(letter) = layers.text.iter_mut().find(|c| {
                c.left < r.right
                    && c.right > r.left
                    && c.top >= r.bottom
                    && ((c.top - r.bottom) as f32) < g * 0.32
            })
        {
            letter.top = r.top;
            letter.left = letter.left.min(r.left);
            letter.right = letter.right.max(r.right);
        } else {
            layers.gall.push(r);
        }
    }
    // Restos de linhas suplementares e pontos junto à pauta não bastam
    // para concluir que existe uma tradição acima dela.
    if layers
        .laon
        .iter()
        .filter(|r| r.top > area.top && (r.top as f32) < s.top - 0.9 * g)
        .count()
        < 2
    {
        layers.laon.clear();
    }
    if lower && layers.text.len() < 2
        || mask.is_some() && layers.laon.is_empty() && layers.gall.len() < 2
    {
        return None;
    }
    for list in [&mut layers.laon, &mut layers.gall, &mut layers.text] {
        list.sort_by_key(|r| r.left);
    }
    if lower && let Some(mask) = mask {
        for index in remove {
            mask.gray[index] = 255;
        }
    }
    Some(layers)
}

/// Amplia somente a faixa de letra. O classificador de notas e o de neumas
/// continuam a receber a pauta na escala da digitalização.
pub(crate) fn enlarged_text(
    im: &Image,
    s: &Staff,
    row: usize,
) -> Option<(Vec<crate::Character>, Option<f32>)> {
    use ::image::{
        GrayImage,
        imageops::{FilterType, resize},
    };
    let top = row.saturating_sub((2.4 * s.gap) as usize);
    let end = (row + s.gap as usize).min(im.height);
    let strip = GrayImage::from_raw(
        im.width as u32,
        (end - top) as u32,
        im.gray[top * im.width..end * im.width].to_vec(),
    )?;
    let enlarged = resize(
        &strip,
        strip.width() * 2,
        strip.height() * 2,
        FilterType::Lanczos3,
    );
    let im = Image {
        width: im.width * 2,
        height: (end - top) * 2,
        gray: enlarged.into_raw(),
        source: None,
    };
    let mut scaled = s.clone();
    scaled.top = 2. * (s.top - top as f32);
    scaled.gap *= 2.;
    scaled.left *= 2;
    scaled.right *= 2;
    let y = (row - top) * 2;
    let d = (scaled.gap * 0.22).ceil() as usize;
    let base = baseline(&im, &scaled, y.saturating_sub(d)..y + d + 1).unwrap_or(y);
    let layer = separate(&im, &scaled, base, 0, None)?;
    let (mut chars, em) = crate::symbols::text(&im, &layer, scaled.gap);
    for c in &mut chars {
        c.left /= 2;
        c.right = c.right.div_ceil(2);
        c.baseline = c.baseline / 2. + top as f32;
        c.cap_height = c.cap_height.map(|h| h / 2.);
    }
    Some((chars, em.map(|v| v / 2.)))
}
