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
    pub(crate) dot: Option<(f32, f32)>,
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

// As formas ocupam posições discretas a cada meia entrelinha. Estimamos
// a translação pelo centro de massa e comparamos a tinta coluna a coluna.
fn identify(cols: &[u128], width: f32) -> Option<(String, f32, Match)> {
    let (cy, total) = center(cols);
    let mut best = 0.;
    let mut found = None;
    for (index, t) in templates().iter().enumerate() {
        let tw = t.cols.len() as f32;
        let ratio = width / tw;
        if !(0.65..=1.38).contains(&ratio) {
            continue;
        }
        let degree = 9 - ((cy - t.center + 32) as f32 / 8.).round() as i32;
        let delta = 40 - degree * 8;
        let expected = t.ink as f32 * cols.len() as f32 / tw;
        let penalty = 0.24 * (ratio - 1.).abs()
            + match t.suffix {
                "x" | "y" | "#" => 0.09,
                "v" | "V" => 0.055,
                "diamond" | "w" | "quilisma" => 0.012,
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
    if width <= 4.5 {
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
                    dot: None,
                });
            }
        } else if (2..=6).contains(&h)
            && let Some(m) = marks.last_mut()
            && m.is_note()
            && ((left - m.right) as f32) < s.gap * 0.48
            && !m.code.ends_with('.')
            // O ponto de mora fica em um espaço. Sobre a linha, é uma irregularidade dela.
            && !((29..=83).contains(&((a + b - 1) / 2)) && ((a + b - 1) / 2 + 3) % 16 <= 5)
        {
            m.code.push('.');
            m.dot = Some((
                (left + right) as f32 / 2.,
                s.top + 0.5 + ((a + b - 1) as f32 / 2. - 32.) * s.gap / UNIT,
            ));
        }
        return;
    }
    if h < 4 {
        return;
    }
    if let Some((code, similarity, matched)) = identify(cols, width)
        && similarity >= 0.88
    {
        marks.push(Mark {
            left,
            right,
            code,
            similarity,
            matched: Some(matched),
            dot: None,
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
            if let Some((code, score, matched)) = identify(&sampled[start..end], w) {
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
                dot: None,
            });
        }
        at = start;
    }
    marks.extend(parts.into_iter().rev());
}

pub(crate) fn read(im: &Image, s: &Staff) -> (Option<String>, Vec<Mark>) {
    // Reserva espaço para notas suplementares se a letra estiver mais abaixo.
    let bottom = crate::text::baseline(im, s)
        .map(|y| {
            (((y as f32 - s.top) / s.gap - 1.25) * UNIT + 32.)
                .round()
                .clamp(92., 110.) as usize
        })
        .unwrap_or(110);
    let cols: Vec<_> = (s.left..s.right)
        .map(|x| column(im, s, x, bottom))
        .collect();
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
