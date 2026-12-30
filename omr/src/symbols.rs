//! Classificação de componentes isolados, independente da grade diatônica.
pub(crate) mod heights;
mod model;
use crate::{Character, Image, Region, System, Triplex, font::raster};
pub use heights::NabcHeights;
pub use model::NabcModel;
use std::sync::OnceLock;
use ttf_parser::{Face, GlyphId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tradition {
    Gall,
    Laon,
}
impl Tradition {
    pub(crate) fn face(self) -> Face<'static> {
        let data: &[u8] = match self {
            Self::Gall => include_bytes!("../../ui/fonts/gregall.ttf"),
            Self::Laon => include_bytes!("../../ui/fonts/grelaon.ttf"),
        };
        Face::parse(data, 0).unwrap()
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Gall => "São Galo",
            Self::Laon => "Laon",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Alternative {
    pub code: &'static str,
    pub glyph: GlyphId,
    pub similarity: f32,
}

#[derive(Debug)]
pub struct AncientSign {
    pub trained: bool,
    pub tradition: Tradition,
    pub region: Region,
    pub code: &'static str,
    pub similarity: f32,
    /// Altura gráfica estimada, independente da classificação da forma.
    pub height: Option<char>,
    /// Aderência à malha vertical (não é probabilidade de acerto).
    pub height_similarity: Option<f32>,
    /// Índice do grupo exportado na pauta, sem contar a clave, a partir de zero.
    pub group: Option<usize>,
    pub(crate) glyph: GlyphId,
    pub(crate) alternative: Option<Alternative>,
    /// A forma foi desambiguada pela repetição de neumas na mesma faixa.
    pub contextual: bool,
}

type Mask = [u32; 32];
fn expand(bits: &Mask) -> Mask {
    std::array::from_fn(|i| {
        let b = bits[i.saturating_sub(1)] | bits[i] | bits[(i + 1).min(31)];
        b | (b << 1) | (b >> 1)
    })
}
fn area(mask: &Mask) -> u32 {
    mask.iter().map(|c| c.count_ones()).sum()
}
fn intersect(a: &Mask, b: &Mask) -> u32 {
    a.iter().zip(b).map(|(a, b)| (a & b).count_ones()).sum()
}

#[derive(Debug)]
struct Shape {
    bits: Mask,
    spread: Mask,
    ratio: f32,
    size: u32,
}
impl Shape {
    fn new(w: usize, h: usize, ink: impl Fn(usize, usize) -> bool) -> Self {
        let bits = std::array::from_fn(|i| {
            let mut value = 0;
            for j in 0..32 {
                if ink((2 * i + 1) * w / 64, (2 * j + 1) * h / 64) {
                    value |= 1 << j
                }
            }
            value
        });
        Self {
            spread: expand(&bits),
            size: area(&bits),
            bits,
            ratio: w as f32 / h as f32,
        }
    }
    fn from_image(im: &Image, r: Region) -> Self {
        Self::new(r.width(), r.height(), |x, y| {
            im.ink(r.left + x, (r.top + y) as i32) >= 128
        })
    }
    fn from_font(face: &Face<'_>, id: GlyphId) -> Option<Self> {
        let bounds = face.glyph_bounding_box(id)?;
        let scale = 96. / f32::from(bounds.height().max(bounds.width()));
        let cols = raster(face, id, scale, 8. + scale * f32::from(bounds.y_max));
        let all = cols.iter().fold(0, |a, b| a | *b);
        if all == 0 {
            return None;
        }
        let first = all.trailing_zeros() as usize;
        let h = 128 - all.leading_zeros() as usize - first;
        Some(Self::new(cols.len(), h, |x, y| {
            cols[x] & (1 << (first + y)) != 0
        }))
    }
    /// Coincidência exata, para letras da mesma impressão.
    fn overlap(&self, other: &Self) -> f32 {
        2. * intersect(&self.bits, &other.bits) as f32 / (self.size + other.size).max(1) as f32
            - 0.19 * (self.ratio / other.ratio).ln().abs()
    }
    fn similarity(&self, other: &Self) -> f32 {
        let ratio = (self.ratio / other.ratio).ln().abs();
        if ratio > 0.85 {
            return 0.;
        }
        let common = intersect(&self.bits, &other.bits);
        let close = intersect(&self.bits, &other.spread) + intersect(&self.spread, &other.bits);
        (common as f32 + 0.5 * close as f32) / (self.size + other.size).max(1) as f32 - 0.19 * ratio
    }
}

#[derive(Debug)]
struct Pattern {
    code: &'static str,
    id: GlyphId,
    extent: f32,
    shape: Shape,
}

fn catalog(font: Tradition) -> &'static [Pattern] {
    static TABLES: OnceLock<[Vec<Pattern>; 2]> = OnceLock::new();
    &TABLES.get_or_init(|| {
        let mut tables = [vec![], vec![]];
        let fonts = [Tradition::Gall.face(), Tradition::Laon.face()];
        let mut index = 0;
        for line in include_str!("../../render/data/nabc-metrics.json").lines() {
            let Some((key, values)) = line.trim().split_once(": ") else {
                continue;
            };
            let code = key.trim_matches('"');
            if values == "{" {
                index = usize::from(code == "grelaon");
                continue;
            }
            // Adições avulsas não são neumas. Glifos que já as incluem são válidos.
            if ["pp", "su"].iter().any(|s| code.starts_with(s)) {
                continue;
            }
            let Some(c) = values
                .trim_start_matches('[')
                .split(',')
                .next()
                .and_then(|s| s.parse().ok())
                .and_then(char::from_u32)
            else {
                continue;
            };
            let face = &fonts[index];
            if let Some(id) = face.glyph_index(c)
                && let Some(shape) = Shape::from_font(face, id)
            {
                let b = face.glyph_bounding_box(id).unwrap();
                let extent = f32::from(b.width().max(b.height())) / f32::from(face.units_per_em());
                tables[index].push(Pattern {
                    code,
                    id,
                    shape,
                    extent,
                });
            }
        }
        tables
    })[usize::from(font == Tradition::Laon)]
}

impl AncientSign {
    /// Código com a altura geométrica acrescentada, se houver.
    pub fn export_code(&self) -> String {
        self.height
            .and_then(|h| heights::shifted(self.code, h))
            .unwrap_or_else(|| self.code.into())
    }
    pub(crate) fn letter(&self) -> bool {
        self.code.starts_with("ls") || self.code.starts_with("lt")
    }
}

fn identify(
    im: &Image,
    region: Region,
    gap: f32,
    tradition: Tradition,
    parts: usize,
    model: Option<&NabcModel>,
) -> Option<AncientSign> {
    let extent = region.width().max(region.height()) as f32 / gap;
    if !(0.10..=3.5).contains(&extent) {
        return None;
    }
    let source = Shape::from_image(im, region);
    let mut best = if parts > 1 { 0.69 } else { 0.62 };
    let mut hit = None;
    let mut base: Option<Alternative> = None;
    for p in catalog(tradition) {
        let scale = extent / p.extent;
        if !(0.48..=2.4).contains(&scale) {
            continue;
        }
        let score = source.similarity(&p.shape) - 0.035 * scale.ln().abs();
        if !p.code.starts_with("ls")
            && !p.code.starts_with("lt")
            && base.is_none_or(|old| score > old.similarity)
        {
            base = Some(Alternative {
                code: p.code,
                glyph: p.id,
                similarity: score,
            });
        }
        if score > best {
            best = score;
            hit = Some(p)
        }
    }
    let mut trained = false;
    if let Some((p, score)) = model.and_then(|m| m.predict(tradition, &source, extent))
        && score > best
    {
        trained = true;
        best = score;
        hit = Some(p);
    }
    hit.map(|p| AncientSign {
        trained,
        group: None,
        region,
        tradition,
        code: p.code,
        similarity: best,
        height: None,
        height_similarity: None,
        glyph: p.id,
        alternative: base.filter(|a| {
            (p.code.starts_with("ls") || p.code.starts_with("lt"))
                && a.similarity >= 0.73
                && best - a.similarity <= 0.045
        }),
        contextual: false,
    })
}

// Um único glifo pode conter pontos, traços e letras separados. Compara
// janelas de componentes e escolhe uma cobertura sem reutilizar a tinta.
pub(crate) fn ancient(
    im: &Image,
    t: &Triplex,
    gap: f32,
    model: Option<&NabcModel>,
) -> Vec<AncientSign> {
    let mut signs = Vec::new();
    for (tradition, regions) in [(Tradition::Gall, &t.gall), (Tradition::Laon, &t.laon)] {
        let mut scores = vec![0.; regions.len() + 1];
        let mut back: Vec<Option<(usize, AncientSign)>> =
            (0..=regions.len()).map(|_| None).collect();
        for (i, &first) in regions.iter().enumerate() {
            if scores[i] > scores[i + 1] {
                scores[i + 1] = scores[i];
                back[i + 1] = None;
            }
            let mut area = first;
            for (j, &next) in regions.iter().enumerate().skip(i).take(7) {
                if next.left.saturating_sub(area.right) as f32 > 0.44 * gap {
                    break;
                }
                area.top = area.top.min(next.top);
                area.bottom = area.bottom.max(next.bottom);
                area.right = area.right.max(next.right);
                let n = j + 1 - i;
                let Some(sign) = identify(im, area, gap, tradition, n, model) else {
                    continue;
                };
                let gain = (sign.similarity - 0.62) * n as f32;
                if scores[i] + gain > scores[j + 1] {
                    scores[j + 1] = scores[i] + gain;
                    back[j + 1] = Some((i, sign));
                }
            }
        }
        let start = signs.len();
        let mut end = regions.len();
        while end > 0 {
            if let Some((i, sign)) = back[end].take() {
                signs.push(sign);
                end = i;
            } else {
                end -= 1;
            }
        }
        signs[start..].reverse();
    }
    signs
}

struct Letter {
    ch: char,
    shape: Shape,
    descent: f32,
    /// Altura em relação ao corpo da fonte: distingue "s" de "S" e "l" de "Í".
    height: f32,
}

fn letters() -> &'static [Letter] {
    static CHARS: OnceLock<Vec<Letter>> = OnceLock::new();
    CHARS.get_or_init(|| {
        let mut chars = Vec::new();
        for data in [
            include_bytes!("../../ui/fonts/texgyretermes-regular.otf").as_slice(),
            include_bytes!("../../ui/fonts/lmroman10-regular.otf").as_slice(),
        ] {
            let face = Face::parse(data, 0).unwrap();
            for ch in
                "abcdefghijklmnopqrstuvwxyzáéíóúýæœǽABCDEFGHIJKLMNOPQRSTUVWXYZÁÉÍÓÚÆŒ.,-".chars()
            {
                let Some(id) = face.glyph_index(ch) else {
                    continue;
                };
                if let Some(mut shape) = Shape::from_font(&face, id) {
                    let b = face.glyph_bounding_box(id).unwrap();
                    let height = f32::from(b.height());
                    for _ in 0..3 {
                        chars.push(Letter {
                            ch,
                            descent: -f32::from(b.y_min) / height,
                            height: height / f32::from(face.units_per_em()),
                            shape: Shape { ..shape },
                        });
                        shape.bits = shape.spread;
                        shape.spread = expand(&shape.bits);
                        shape.size = area(&shape.bits);
                    }
                }
            }
        }
        chars
    })
}

struct Line<'a> {
    im: &'a Image,
    base: f32,
    gap: f32,
    /// Corpo da letra em pixels, conhecido depois da primeira passagem.
    em: Option<f32>,
}

/// Ajusta a região à tinta entre duas colunas.
fn trim(im: &Image, r: Region, left: usize, right: usize) -> Option<Region> {
    let ink = |x: usize, y: usize| im.ink(x, y as i32) >= 128;
    let left = (left..right).find(|&x| (r.top..r.bottom).any(|y| ink(x, y)))?;
    let right = (left..right).rfind(|&x| (r.top..r.bottom).any(|y| ink(x, y)))? + 1;
    let top = (r.top..r.bottom).find(|&y| (left..right).any(|x| ink(x, y)))?;
    let bottom = (top..r.bottom).rfind(|&y| (left..right).any(|x| ink(x, y)))? + 1;
    Some(Region {
        left,
        right,
        top,
        bottom,
    })
}

impl Line<'_> {
    /// Onde começa um hífen encostado no fim da letra: um traço baixo, fino e acima da linha.
    fn hyphen(&self, r: Region) -> Option<usize> {
        let is_dash = |x: usize| {
            let mut rows = (r.top..r.bottom).filter(|&y| self.im.ink(x, y as i32) >= 128);
            let Some(top) = rows.next() else { return false };
            let bottom = rows.next_back().unwrap_or(top) as f32;
            bottom - (top as f32) < 0.24 * self.gap
                && (0.18..0.62).contains(&((self.base - bottom) / self.gap))
        };
        let start = (r.left..r.right).rfind(|&x| !is_dash(x))? + 1;
        // As serifas também são finas, mas curtas.
        ((r.right - start) as f32 >= 0.26 * self.gap).then_some(start)
    }

    fn read(&self, r: Region) -> Option<(&'static Letter, f32)> {
        let source = Shape::from_image(self.im, r);
        let h = r.height() as f32;
        let descent = (r.bottom as f32 - self.base) / h;
        let small = h < self.gap * 0.5;
        let raised = self.base - r.bottom as f32 > 0.12 * self.gap;
        let mut best = None;
        let mut limit = 0.62;
        for p in letters() {
            if small != p.ch.is_ascii_punctuation() || (small && raised != (p.ch == '-')) {
                continue;
            }
            let mut score = source.similarity(&p.shape);
            if !small {
                score -= (p.descent - descent).abs() * 0.6;
                if let Some(em) = self.em {
                    let size = |scale: f32| (h / (p.height * em * scale)).ln().abs();
                    // A primeira palavra costuma vir em versaletes.
                    let small_caps = if p.ch.is_uppercase() {
                        size(0.78) + 0.06
                    } else {
                        f32::INFINITY
                    };
                    score -= 0.35 * size(1.).min(small_caps);
                }
            }
            if score > limit {
                limit = score;
                best = Some((p, score));
            }
        }
        best
    }

    /// Duas letras que se tocam formam uma única mancha. Divide só se as metades forem melhores.
    fn split(&self, r: Region, single: f32) -> Option<[(Region, char, f32); 2]> {
        let margin = (0.2 * self.gap) as usize;
        if single >= 0.86 || (r.width() as f32) < 0.75 * self.gap {
            return None;
        }
        let mut best = None;
        let mut limit = single + 0.04;
        for cut in r.left + margin..r.right - margin {
            let (Some(a), Some(b)) = (
                trim(self.im, r, r.left, cut),
                trim(self.im, r, cut, r.right),
            ) else {
                continue;
            };
            if let (Some((p, x)), Some((q, y))) = (self.read(a), self.read(b)) {
                let score = x.min(y);
                if score > limit {
                    limit = score;
                    best = Some([(a, p.ch, x), (b, q.ch, y)]);
                }
            }
        }
        best
    }
}

pub(crate) fn read_text(im: &Image, staff: &crate::Staff, t: &mut Triplex) -> Vec<Character> {
    let (chars, em) = text(im, t, staff.gap);
    let Some((mut thin, base)) = crate::text::thin_line(im, staff, t.baseline) else {
        if staff.gap < 23.
            && let Some((large, size)) = crate::layers::enlarged_text(im, staff, t.baseline)
            && large.len() * 2 >= chars.len()
            && !large.is_empty()
        {
            t.em = size;
            return large;
        }
        t.em = em;
        return chars;
    };
    t.baseline = base;
    // Ao reduzir a página, o OCR pode perder uma serifa, a barra do e ou
    // um hífen inteiro. Confira essas formas na resolução original.
    for other in chars {
        let i = thin.partition_point(|c| c.right <= other.left);
        if let Some(c) = thin.get_mut(i).filter(|c| c.left < other.right) {
            if matches!((c.ch, other.ch), ('I', 'l') | ('c', 'e')) {
                *c = other;
            }
        } else if other.ch == '-' && other.similarity >= 0.78 {
            thin.insert(i, other);
        }
    }
    thin
}

pub(crate) fn text(im: &Image, t: &Triplex, gap: f32) -> (Vec<Character>, Option<f32>) {
    let mut line = Line {
        im,
        base: t.baseline as f32,
        gap,
        em: None,
    };
    let mut parts = vec![];
    for &r in &t.text {
        match line.hyphen(r).filter(|&x| x > r.left) {
            Some(cut) => {
                parts.extend(trim(im, r, r.left, cut).map(|r| (r, false)));
                parts.extend(trim(im, r, cut, r.right).map(|r| (r, true)));
            }
            None => parts.push((r, false)),
        }
    }
    let mut sizes: Vec<f32> = parts
        .iter()
        .filter_map(|&(r, _)| {
            let (p, _) = line.read(r)?;
            (!p.ch.is_ascii_punctuation()).then(|| r.height() as f32 / p.height)
        })
        .collect();
    sizes.sort_by(f32::total_cmp);
    line.em = sizes.get(sizes.len() / 2).copied();
    let mut chars: Vec<Character> = vec![];
    for (r, dash) in parts {
        let single = line.read(r);
        let score = single.map_or(0.62, |(_, s)| s);
        let hits = match line.split(r, score) {
            // Já localizado pela posição, mesmo que a junção o tenha encurtado.
            _ if dash => vec![(r, '-', score.max(0.75))],
            Some(pair) => pair.to_vec(),
            None => single.map(|(p, s)| (r, p.ch, s)).into_iter().collect(),
        };
        for (r, ch, similarity) in hits {
            chars.push(Character {
                left: r.left,
                right: r.right,
                ch,
                similarity,
                baseline: r.bottom as f32,
                cap_height: Some(r.height() as f32),
            });
        }
    }
    (chars, line.em)
}

/// A fonte do livro raramente é a mesma dos modelos. Uma letra duvidosa passa a ser a que mais se
/// parece com ela na página inteira, se a vantagem sobre a primeira leitura for clara.
pub(crate) fn follow_page(im: &Image, systems: &mut [System]) {
    let letter = |c: &Character| {
        let h = c.cap_height?;
        let bottom = c.baseline as usize;
        let region = Region {
            left: c.left,
            right: c.right,
            top: bottom - h as usize,
            bottom,
        };
        (!c.ch.is_ascii_punctuation()).then(|| (c.ch, h, Shape::from_image(im, region)))
    };
    // A capitular não passa por aqui: está fora da linha e é única.
    let models: Vec<Vec<_>> = systems
        .iter()
        .map(|s| match &s.triplex {
            Some(_) => s.characters.iter().map(letter).collect(),
            None => vec![],
        })
        .collect();
    for (row, system) in systems.iter_mut().enumerate() {
        let Some(em) = system.triplex.as_ref().and_then(|t| t.em) else {
            continue;
        };
        for (i, c) in system.characters.iter_mut().enumerate() {
            let Some((_, h, shape)) = &models[row][i] else {
                continue;
            };
            if c.similarity >= 0.87 {
                continue;
            }
            let (mut same, mut other) = (0f32, (0., c.ch));
            for (j, (ch, k, model)) in models
                .iter()
                .enumerate()
                .flat_map(|(r, line)| line.iter().enumerate().map(move |(j, m)| ((r, j), m)))
                .filter_map(|(at, m)| m.as_ref().map(|m| (at, m)))
            {
                if j == (row, i) || (h / k).ln().abs() > 0.12 {
                    continue;
                }
                let score = shape.overlap(model);
                if *ch == c.ch {
                    same = same.max(score);
                } else if score > other.0 {
                    other = (score, *ch);
                }
            }
            if other.0 > (same + 0.03).max(0.82) {
                (c.similarity, c.ch) = other;
            }
        }
        settle_case(&mut system.characters, em);
    }
}

/// Letras com o mesmo desenho nas duas caixas: só o tamanho as distingue.
fn settle_case(chars: &mut [Character], em: f32) {
    let mut small_caps = None;
    for c in chars {
        let size = c.cap_height.unwrap_or(0.) / em;
        // Um versalete tem a altura de uma minúscula, então conta a letra anterior.
        let continues =
            small_caps.is_some_and(|right| (c.left.saturating_sub(right) as f32) < 0.2 * em);
        if "cosvwxz".contains(c.ch.to_ascii_lowercase()) {
            c.ch = if size > 0.57 || continues {
                c.ch.to_ascii_uppercase()
            } else {
                c.ch.to_ascii_lowercase()
            };
        }
        small_caps = (c.ch.is_uppercase() && size < 0.6).then_some(c.right);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Desenha a letra com as peças coladas que uma digitalização costuma ter.
    #[test]
    fn separates_touching_hyphens_and_tells_case_by_size() {
        let data = include_bytes!("../../ui/fonts/texgyretermes-regular.otf");
        let face = Face::parse(data, 0).unwrap();
        let (width, base, em) = (1000, 80, 46.);
        let mut im = Image::new(width, 120, vec![255; width * 120]).unwrap();
        let mut regions: Vec<Region> = vec![];
        let mut x = 20;
        for word in ["Chri-", "stum", "du-", "Stis,", "al-", "le-", "lú-", "ia."] {
            for ch in word.chars() {
                let id = face.glyph_index(ch).unwrap();
                let cols = raster(&face, id, em / f32::from(face.units_per_em()), 64.);
                let joined = ch == '-';
                x = if joined { x - 3 } else { x + 3 };
                let all = cols.iter().fold(0, |a, c| a | c);
                let top = base + all.trailing_zeros() as usize - 64;
                let bottom = base + 64 - all.leading_zeros() as usize;
                for (i, col) in cols.iter().enumerate() {
                    for y in (0..128).filter(|y| col & (1 << y) != 0) {
                        im.gray[(base + y - 64) * width + x + i] = 0;
                    }
                }
                let right = x + cols.len();
                match regions.last_mut().filter(|_| joined) {
                    Some(r) => r.right = right,
                    None => regions.push(Region {
                        left: x,
                        right,
                        top,
                        bottom,
                    }),
                }
                x = right;
            }
            x += 30;
        }
        let page = Triplex {
            laon: vec![],
            gall: vec![],
            text: regions,
            baseline: base,
            em: None,
        };
        let (chars, _) = text(&im, &page, 30.);
        let read: String = chars.iter().map(|c| c.ch).collect();
        assert_eq!(read, "Chri-stumdu-Stis,al-le-lú-ia.");
    }
    /// Duas pautas, com o hífen na primeira e a continuação na segunda.
    /// A imagem é construída sem usar os retângulos da segmentação.
    #[test]
    fn triplex_across_staves() {
        use crate::{Options, recognize, recognize_with};
        let (width, height) = (720, 630);
        let mut im = Image::new(width, height, vec![255; width * height]).unwrap();
        let gap = 26;
        let text = Face::parse(include_bytes!("../../ui/fonts/lmroman10-regular.otf"), 0).unwrap();
        for (top, word) in [(100, "Car-"), (395, "men")] {
            for row in 0..4 {
                for y in top + row * gap..top + row * gap + 2 {
                    im.gray[y * width + 30..y * width + 690].fill(0);
                }
            }
            for x in [180, 202] {
                for y in top + 45..top + 61 {
                    im.gray[y * width + x..y * width + x + 15].fill(0);
                }
            }
            let mut draw = |face: &Face<'_>, id, x, y: usize, em: f32| {
                let cols = raster(face, id, em / f32::from(face.units_per_em()), 64.);
                for (i, col) in cols.iter().enumerate() {
                    for dy in (0..128).filter(|dy| col & (1 << dy) != 0) {
                        im.gray[(y + dy - 64) * width + x + i] = 0;
                    }
                }
                cols.len()
            };
            for (tradition, code, y) in [
                (Tradition::Gall, "vi", top + 125),
                (Tradition::Laon, "un", top - 18),
            ] {
                let id = catalog(tradition)
                    .iter()
                    .find(|p| p.code == code)
                    .unwrap()
                    .id;
                for x in [175, 206] {
                    draw(&tradition.face(), id, x, y, gap as f32);
                }
            }
            let mut x = 161;
            for ch in word.chars() {
                x += draw(&text, text.glyph_index(ch).unwrap(), x, top + 185, 32.5) + 3;
            }
        }
        let plain = recognize(&im).unwrap();
        assert!(!plain.gabc.contains('|'));
        assert_eq!(plain.systems.len(), 2);
        assert!(plain.systems.iter().all(|s| s.triplex.is_some()));
        assert!(plain.gabc.contains("Car(f/f)men("), "{}", plain.gabc);
        let result = recognize_with(
            &im,
            Options {
                export_nabc: true,
                ..Options::default()
            },
        )
        .unwrap();
        assert!(result.gabc.starts_with("nabc-lines: 2;\n%%\n"));
        assert_eq!(
            result.gabc.matches("|vi/vi|un/un)").count(),
            2,
            "{}",
            result.gabc
        );
        let overlay = result.overlay_svg(&im).unwrap();
        assert_eq!(overlay.matches("class=\"exported\"").count(), 8);
        assert!(overlay.contains("grupo 1 no GABC"));

        // Retire Laon na primeira pauta e São Galo na segunda, subindo
        // a letra para ocupar a faixa que ficou livre.
        im.gray[..95 * width].fill(255);
        im.gray[485 * width..545 * width].fill(255);
        im.gray.copy_within(545 * width..600 * width, 493 * width);
        im.gray[548 * width..].fill(255);
        let page = recognize_with(
            &im,
            Options {
                export_nabc: true,
                ..Options::default()
            },
        )
        .unwrap();
        assert_eq!(page.systems.len(), 2);
        for (s, tradition) in page.systems.iter().zip([Tradition::Gall, Tradition::Laon]) {
            assert_eq!(s.ancient.len(), 2);
            assert!(
                s.ancient
                    .iter()
                    .all(|sign| sign.tradition == tradition && sign.group.is_some())
            );
        }
        assert!(page.gabc.contains("|vi/vi|)"), "{}", page.gabc);
        assert!(page.gabc.contains("||un/un)"), "{}", page.gabc);
    }
}
