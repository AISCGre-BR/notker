use crate::{
    Image, Staff,
    font::{UNIT, shift},
    templates::{center, templates},
};

#[derive(Debug, Clone)]
pub struct Mark {
    pub left: usize,
    pub right: usize,
    pub code: String,
    /// Semelhança geométrica, não uma probabilidade.
    pub similarity: f32,
    // A figura vencedora inclui a variante de haste e o ajuste vertical.
    pub(crate) matched: Option<Match>,
    pub(crate) signs: Vec<crate::rhythm::Sign>,
}

#[derive(Debug, Clone)]
pub(crate) struct Match {
    pub index: usize,
    pub center_y: i32,
}
impl Mark {
    pub fn is_bar(&self) -> bool {
        matches!(self.code.as_str(), "," | ";" | ":" | "::")
    }
    pub fn is_note(&self) -> bool {
        !self.is_bar() && !self.code.ends_with(['x', 'y', '#'])
    }
    pub(crate) fn middle(&self) -> f32 {
        (self.left + self.right) as f32 / 2.
    }
}

fn column(im: &Image, s: &Staff, x: usize, bottom: usize) -> u128 {
    let mut bits = 0;
    for i in 4..bottom {
        let y = (s.top + (i as f32 - 32.) * s.gap / UNIT).round() as i32;
        if s.clean(im, x, y) >= 98 {
            bits |= 1u128 << i
        }
    }
    bits
}

// Uma linha suplementar é mais larga do que a cabeça e fica exatamente
// uma entrelinha fora da pauta. Procure também abaixo do limite estimado
// pela letra: uma nota grave isolada pode parecer uma linha de base.
fn remove_ledgers(cols: &mut [u128], gap: f32, bottom: usize) {
    let mut end_of_music = vec![bottom; cols.len()];
    for row in [16, 96] {
        let line = 0b111u128 << (row-1);
        let margin = 0b11111u128 << (row-2);
        let mut i = 0;
        while i < cols.len() {
            let start = i;
            while i < cols.len() && cols[i] & line != 0 { i += 1; }
            let run = &mut cols[start..i];
            if (0.8..=1.25).contains(&(run.len() as f32 / gap)) {
                let wing = (gap * 0.12).ceil() as usize;
                let near = 0x7ffu128 << (row-5);
                let outside = if row == 16 { row-8 } else { row+8 };
                let crosses = |c: &u128| (c & (1 << (row-3)) != 0 && c & (1 << (row+3)) != 0)
                    || c & (1 << outside) != 0;
                if run[..wing].iter().chain(&run[run.len()-wing..]).all(|c| c & near & !margin == 0)
                    && run.iter().filter(|c| crosses(c)).count() as f32 >= gap * 0.3 {
                    for c in run {
                        if *c & (1 << (row-3)) == 0 || *c & (1 << (row+3)) == 0 {
                            *c &= !margin;
                        }
                    }
                    if row == 96 {
                        end_of_music[start..i].fill(110);
                    }
                }
            }
            i += 1;
        }
    }
    for (col, end) in cols.iter_mut().zip(end_of_music) {
        *col &= (1 << end) - 1;
    }
}

// As formas ocupam posições discretas a cada meia entrelinha. Estimamos
// a translação pelo centro de massa e comparamos a tinta coluna a coluna.
pub(crate) fn identify(cols: &[u128], width: f32, whole: bool) -> Option<(String, f32, Match)> {
    let (cy, total) = center(cols);
    let mut best = 0.;
    let mut found = None;
    for (index, t) in templates().iter().enumerate() {
        if !whole && t.whole_only {
            break;
        }
        let tw = t.cols.len() as f32;
        let ratio = width / tw;
        if !(0.65..=1.38).contains(&ratio) {
            continue;
        }
        let degree = 9 - ((cy - t.center + 32) as f32 / 8.).round() as i32;
        let delta = 40 - degree * 8;
        let expected = t.ink as f32 * cols.len() as f32 / tw;
        // Mesmo com sobreposição perfeita, a diferença de área limita a semelhança.
        let threshold = if t.whole_only {
            match t.pitches.len() {
                1 if t.suffix == "~" && width <= 5.5 => 0.76,
                1 => 0.915,
                2 | 3 => 0.86,
                _ => 0.825,
            }
        } else {
            0.
        };
        if 2. * expected.min(total as f32) <= f32::max(best, threshold) * (total as f32 + expected) {
            continue;
        }
        let penalty = 0.24 * (ratio - 1.).abs()
            + if t.whole_only && !t.suffix.is_empty() && t.pitches.len() == 1 && width > 5.5 { 0.035 } else { 0. }
            + match t.first {
                "x" | "y" | "#" => 0.09,
                "v" | "V" => 0.055,
                "w" if whole && t.pitches.len() > 1 => 0.,
                "diamond" | "w" => 0.012,
                _ => 0.,
            };
        for offset in -1..=1 {
            let mut overlap = 0;
            for (k, &col) in cols.iter().enumerate() {
                let j = (2 * k + 1) * t.cols.len() / (2 * cols.len());
                overlap += (col & shift(t.cols[j], delta + offset)).count_ones();
            }
            let score = 2. * overlap as f32 / (total as f32 + expected) - penalty;
            if score > best
                && score >= threshold
                && let Some(code) = t.gabc(degree)
            {
                best = score;
                found = Some((
                    code,
                    score,
                    Match {
                        index,
                        center_y: 64 + delta + offset,
                    },
                ));
            }
        }
    }
    found
}

fn bounds(cols: &[u128]) -> (i32, i32) {
    let all = cols.iter().fold(0, |a, c| a | *c);
    (
        all.trailing_zeros() as i32,
        128 - all.leading_zeros() as i32,
    )
}

fn classify(cols: &[u128], left: usize, s: &Staff, marks: &mut Vec<Mark>) {
    let width = cols.len() as f32 * UNIT / s.gap;
    let (a, b) = bounds(cols);
    let h = b - a;
    let right = left + cols.len();
    if width <= 4.5 && let Some(m) = marks.last_mut() && crate::rhythm::dots(cols, left, s, m) {
        return;
    }
    if width <= 4.5 && !(width >= 3.4 && (5..=8).contains(&h)) {
        let bar = if a <= 36 && b >= 76 {
            Some(":")
        } else if (35..=46).contains(&a) && (65..=76).contains(&b) {
            Some(";")
        } else if (19..=28).contains(&a) && (36..=45).contains(&b) {
            Some(",")
        } else {
            None
        };
        if let Some(code) = bar {
            if code == ":"
                && let Some(last) = marks.last_mut()
                && last.code == ":"
                && ((left - last.right) as f32) < s.gap * 0.7
            {
                last.code.push(':');
                last.right = right;
            } else {
                marks.push(Mark {
                    left,
                    right,
                    code: code.into(),
                    similarity: 0.9,
                    matched: None,
                    signs: vec![],
                });
            }
        }
        return;
    }
    if h < 4 {
        return;
    }
    if let Some(mark) = crate::rhythm::with_strokes(cols, left, s) {
        marks.push(mark);
        return;
    }
    if let Some((code, similarity, matched)) = identify(cols, width, true)
        && (similarity >= 0.88 || templates()[matched.index].whole_only)
    {
        marks.push(Mark {
            left,
            right,
            code,
            similarity,
            matched: Some(matched),
            signs: vec![],
        });
        return;
    }
    // Uma faixa pode conter vários neumas encostados. Procuramos a
    // partição de menor erro, com uma penalidade por corte.
    // Limita o custo da busca em digitalizações de alta resolução.
    let n = cols.len().min(width.round() as usize);
    let pixel = |i: usize| (i * cols.len() + n / 2) / n;
    let sampled: Vec<_> = (0..n)
        .map(|i| cols[(pixel(i) + pixel(i + 1)) / 2])
        .collect();
    let pitch = n as f32 * UNIT / width;
    let mut cost = vec![f32::INFINITY; n + 1];
    let mut back = vec![None; n + 1];
    cost[0] = 0.;
    let min = (0.36 * pitch).round().max(2.) as usize;
    let max = (2.55 * pitch).ceil() as usize;
    for start in 0..n {
        if !cost[start].is_finite() {
            continue;
        }
        for end in start + min..=(start + max).min(n) {
            if end != n && n - end < min {
                continue;
            }
            let w = (end - start) as f32 * UNIT / pitch;
            if let Some((code, score, matched)) = identify(&sampled[start..end], w, false) {
                // Uma cabeça vizinha no corte de um glifo não é uma liquescência.
                let cut = if code.ends_with('~') && end < n {
                    1.2
                } else {
                    0.
                };
                let price = cost[start] + (1. - score) * w + 0.92 + cut;
                if price < cost[end] {
                    cost[end] = price;
                    back[end] = Some((start, code, score, matched));
                }
            }
        }
    }
    let mut at = n;
    let mut parts = vec![];
    while let Some((start, code, similarity, matched)) = back[at].take() {
        if similarity >= 0.48 {
            parts.push(Mark {
                left: left + pixel(start),
                right: left + pixel(at),
                code,
                similarity,
                matched: Some(matched),
                signs: vec![],
            });
        }
        at = start;
    }
    marks.extend(parts.into_iter().rev());
}

// Linhas inclinadas podem ligar a clave às notas ou apagar uma das
// metades. Procure os dois lobos e o vão da clave de dó na tinta original.
fn c_clef(im: &Image, s: &Staff) -> Option<String> {
    let g = s.gap;
    let mut best = 0;
    let mut line = None;
    for row in 0..4 {
        let y = s.top + row as f32 * g;
        for dx in -(g * 0.35) as i32..=(g * 0.22) as i32 {
            let left = s.left.saturating_add_signed(dx as isize);
            let dark = |u: f32, v: f32| {
                im.ink(left + (u * g).round() as usize, (y + v * g).round() as i32) > 120
            };
            let mut score = 0;
            for dy in [-0.6, -0.4, 0.4, 0.6] {
                for x in [0.1, 0.25, 0.4] {
                    score += u8::from(dark(x, dy));
                }
            }
            let opening = (-3..=3).filter(|&v| !dark(0.36, v as f32 * 0.1)).count();
            if score >= 10
                && score > best
                && opening >= 2
                && !dark(0.8, -0.45)
                && !dark(0.8, 0.45)
                && dark(0.08, 0.)
            {
                best = score;
                line = Some(format!("c{}", 4 - row));
            }
        }
    }
    line
}

pub(crate) fn read(im: &Image, s: &Staff, original: &Image) -> (Option<String>, Vec<Mark>) {
    // Reserva espaço para notas suplementares se a letra estiver mais abaixo.
    let bottom = crate::text::baseline(im, s)
        .map(|y| {
            (((y as f32 - s.top) / s.gap - 1.25) * UNIT + 32.)
                .round()
                .clamp(92., 110.) as usize
        })
        .unwrap_or(110);
    let mut cols: Vec<_> = (s.left..s.right)
        .map(|x| column(im, s, x, 110))
        .collect();
    remove_ledgers(&mut cols, s.gap, bottom);
    let mut runs = vec![];
    let mut i = 0;
    while i < cols.len() {
        if cols[i] == 0 {
            i += 1;
            continue;
        }
        let start = i;
        while i < cols.len() && cols[i] != 0 {
            i += 1
        }
        runs.push((start, i));
    }
    let mut clef = None;
    let mut first = 0;
    if let Some(&(l, r)) = runs.first() {
        let (a, b) = bounds(&cols[l..r]);
        if l as f32 <= s.gap * 0.5 && (20..=34).contains(&(b - a)) {
            let line = (4 - ((a + b - 64) as f32 / 32.).round() as i32).clamp(1, 4);
            let key = if (r - l) as f32 > s.gap * 0.79 {
                "f"
            } else {
                "c"
            };
            first = 1;
            let mut flat = "";
            if let Some(&(x, y)) = runs.get(1)
                && ((x - r) as f32) < s.gap * 0.34
                && ((y - x) as f32) < s.gap * 0.72
            {
                let (u, v) = bounds(&cols[x..y]);
                if v - u >= 13 {
                    flat = "b";
                    first += 1;
                }
            }
            clef = Some(format!("{key}{flat}{line}"));
        }
    }
    if clef.is_none()
        && let Some(key) = c_clef(original, s)
    {
        clef = Some(key);
        // A lacuna depois da clave fica antes da primeira nota.
        let edge = (s.gap * 0.98).round() as usize;
        runs.retain_mut(|(l, r)| {
            *l = (*l).max(edge);
            *r > *l
        });
    }
    let mut marks = vec![];
    for &(l, r) in &runs[first..] {
        // O custos encontra a extremidade direita. Uma divisão final também
        // pode chegar à margem, mas ocupa quase toda a altura da pauta.
        let (a, b) = bounds(&cols[l..r]);
        if r + 1 >= cols.len() && b - a < 32 && (r - l) as f32 <= s.gap * 0.6 {
            continue;
        }
        classify(&cols[l..r], s.left + l, s, &mut marks);
    }
    crate::refine::refine(im, s, &mut marks);
    (clef, marks)
}
