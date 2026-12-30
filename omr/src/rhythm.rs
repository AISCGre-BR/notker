//! Sinais soltos, em coordenadas normalizadas a 16 unidades por entrelinha.
use crate::{Mark, Staff, font::UNIT, templates::templates};

#[derive(Clone, Debug)]
pub(crate) enum Sign {
    Dot(f32, f32),
    Stroke {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
}

fn bands(cols: &[u128]) -> impl Iterator<Item = (i32, i32)> {
    let mut rows = cols.iter().fold(0, |a, c| a | c);
    std::iter::from_fn(move || {
        if rows == 0 {
            return None;
        }
        let a = rows.trailing_zeros();
        let b = a + (rows >> a).trailing_ones();
        rows &= u128::MAX.checked_shl(b).unwrap_or(0);
        Some((a as i32, b as i32))
    })
}

fn y(s: &Staff, row: f32) -> f32 {
    s.top + 0.5 + (row - 32.) * s.gap / UNIT
}

// Duas moras costumam ocupar as mesmas colunas. Uma barra, ao contrário,
// tem tinta contínua na vertical. Descarte também resíduos sobre as linhas.
pub(crate) fn dots(cols: &[u128], left: usize, s: &Staff, mark: &mut Mark) -> bool {
    if !mark.is_note() || mark.code.ends_with('.') || (left - mark.right) as f32 >= s.gap * 0.48 {
        return false;
    }
    let mut centers = vec![];
    for (a, b) in bands(cols) {
        let mid = (a + b - 1) / 2;
        if !(2..=6).contains(&(b - a))
            || centers.len() == 2
            || ((29..=83).contains(&mid) && (mid + 3) % 16 <= 5)
        {
            return false;
        }
        centers.push((a + b - 1) as f32 / 2.);
    }
    if let [a, b] = centers[..]
        && ((b - a) % UNIT - 8.).abs() < 5.
    {
        return false;
    }
    for row in centers {
        mark.code.push('.');
        mark.signs
            .push(Sign::Dot(left as f32 + cols.len() as f32 / 2., y(s, row)));
    }
    true
}

struct Stroke {
    x: usize,
    width: usize,
    row: f32,
    height: i32,
    vertical: bool,
}

// Um episema separado da cabeça por um espaço em branco não deve
// deslocar o centro de massa do modelo. Só aceite se a nota restante
// tiver um contorno nítido e a distância prevista para o sinal.
fn by_bands(cols: &[u128], left: usize, s: &Staff) -> Option<Mark> {
    let scale = UNIT / s.gap;
    let width = cols.len() as f32 * scale;
    if !(5.5..=12.).contains(&width) {
        return None;
    }
    let mut strokes = vec![];
    let mut remove = 0;
    for (a, b) in bands(cols) {
        let height = b - a;
        if height > 7 {
            continue;
        }
        let mask = ((1u128 << height) - 1) << a;
        let x = cols.iter().position(|c| c & mask != 0)?;
        let end = cols.iter().rposition(|c| c & mask != 0)? + 1;
        let w = (end - x) as f32 * scale;
        if (x + end).abs_diff(cols.len()) as f32 * scale > 3. {
            continue;
        }
        let vertical = height >= 3 && w <= 3.;
        if !vertical && !(height <= 2 && w >= 5.5) {
            continue;
        }
        strokes.push(Stroke {
            x,
            width: end - x,
            row: (a + b - 1) as f32 / 2.,
            height,
            vertical,
        });
        remove |= mask;
    }
    if strokes.is_empty() || strokes.len() > 2 {
        return None;
    }
    let body: Vec<_> = cols.iter().map(|c| c & !remove).collect();
    let (mut code, similarity, hit) = crate::music::identify(&body, width, true)?;
    let t = &templates()[hit.index];
    if similarity < 0.78 || !matches!(t.name.as_str(), "Punctum") && !t.name.starts_with("Pes") {
        return None;
    }
    let mut signs = vec![];
    let (mut horizontal, mut vertical) = (0, false);
    let start = hit.center_y as f32;
    let end = start - 8. * *t.pitches.last()? as f32;
    for line in strokes {
        if line.vertical {
            if vertical || t.pitches.len() != 1 || (line.row - start - 10.5).abs() > 2.5 {
                return None;
            }
            vertical = true;
        } else {
            let edge = if line.row < end { end } else { start };
            let distance = if (edge.round() as i32 + 3).rem_euclid(16) <= 6 {
                8.
            } else {
                16.
            };
            if ((line.row - edge).abs() - distance).abs() > 2.5
                || (line.row > start && t.pitches.len() == 1)
            {
                return None;
            }
            horizontal += 1;
        }
        signs.push(Sign::Stroke {
            x: (left + line.x) as f32,
            y: y(s, line.row) - line.height as f32 / scale / 2.,
            width: line.width as f32,
            height: line.height as f32 / scale,
        });
    }
    if horizontal > t.pitches.len() {
        return None;
    }
    if vertical {
        code.push('\'');
    }
    code.extend(std::iter::repeat_n('_', horizontal));
    Some(Mark {
        left,
        right: left + cols.len(),
        code,
        similarity,
        matched: Some(hit),
        signs,
    })
}

// O ictus não precisa estar numa faixa horizontal separada: a haste de
// uma clivis pode chegar à mesma altura. Rotule componentes conexos em
// vez de cortar todas as colunas de um mesmo intervalo vertical.
struct Component {
    pixels: Vec<(usize, i32)>,
    left: usize,
    right: usize,
    top: i32,
    bottom: i32,
}

fn components(cols: &[u128]) -> Vec<Component> {
    let mut remaining = cols.to_vec();
    let mut output = Vec::new();
    for x in 0..cols.len() {
        while remaining[x] != 0 {
            let y = remaining[x].trailing_zeros() as i32;
            remaining[x] &= !(1 << y);
            let mut pixels = vec![(x, y)];
            let mut at = 0;
            let (mut left, mut right, mut top, mut bottom) = (x, x + 1, y, y + 1);
            while at < pixels.len() {
                let (x, y) = pixels[at];
                at += 1;
                left = left.min(x);
                right = right.max(x + 1);
                top = top.min(y);
                bottom = bottom.max(y + 1);
                for nx in x.saturating_sub(1)..=(x + 1).min(remaining.len() - 1) {
                    for ny in (y - 1).max(0)..=(y + 1).min(127) {
                        if remaining[nx] & (1u128 << ny) != 0 {
                            remaining[nx] &= !(1u128 << ny);
                            pixels.push((nx, ny));
                        }
                    }
                }
            }
            output.push(Component {
                pixels,
                left,
                right,
                top,
                bottom,
            });
        }
    }
    output
}

fn by_components(cols: &[u128], left: usize, s: &Staff) -> Option<Mark> {
    let scale = UNIT / s.gap;
    let width = cols.len() as f32 * scale;
    if !(5.5..=38.).contains(&width) {
        return None;
    }
    let mut body = cols.to_vec();
    let mut strokes = vec![];
    for c in components(cols) {
        let w = (c.right - c.left) as f32 * scale;
        let h = c.bottom - c.top;
        // Traços finos viram duas ou três fileiras normalizadas em uma
        // digitalização de baixa resolução. Componentes quase cheios
        // são separados do corpo do glifo; restos diagonais não são.
        let density = c.pixels.len() as f32 / ((c.right - c.left) * h as usize) as f32;
        let vertical = (3..=8).contains(&h) && w <= 3. && h as f32 >= w * 1.45;
        let horizontal = h <= if s.gap < 16. { 3 } else { 2 } && w >= 5.0 && w >= h as f32 * 2.;
        if density < 0.68 || !vertical && !horizontal {
            continue;
        }
        for (x, y) in c.pixels {
            body[x] &= !(1 << y);
        }
        strokes.push(Stroke {
            x: c.left,
            width: c.right - c.left,
            row: (c.top + c.bottom - 1) as f32 / 2.,
            height: h,
            vertical,
        });
    }
    if strokes.is_empty() || strokes.len() > 4 {
        return None;
    }
    let (code, similarity, hit) = crate::music::identify(&body, width, true)?;
    let t = &templates()[hit.index];
    if similarity < 0.83
        || !t.first.is_empty()
        || !t.prefix.is_empty()
        || !t.suffix.is_empty()
        || !t.second.is_empty()
        || !matches!(t.pitches.len(), 1..=3)
        || !(t.name == "Punctum"
            || t.name.starts_with("Pes")
            || t.name.starts_with("Flexus")
            || t.name.starts_with("Torculus"))
    {
        return None;
    }
    let n = t.pitches.len();
    // Os centros das cabeças de um pes estão empilhados. Nas clivis e
    // torculus simples, os centros se distribuem ao longo da ligadura.
    let centers: Vec<_> = (0..n)
        .map(|i| {
            let x = if n == 1 || t.name.starts_with("Pes") && width <= 12. {
                width / 2.
            } else {
                let edge = 4.2_f32.min(width / 2.);
                edge + (width - 2. * edge) * i as f32 / (n - 1) as f32
            };
            (x, hit.center_y as f32 - 8. * t.pitches[i] as f32)
        })
        .collect();
    let mut vertical = vec![false; n];
    let mut horizontal = vec![false; n];
    let mut signs = vec![];
    for line in strokes {
        let l = line.x as f32 * scale;
        let r = (line.x + line.width) as f32 * scale;
        let cx = (l + r) / 2.;
        if line.vertical {
            let closest = centers
                .iter()
                .enumerate()
                .filter_map(|(i, &(x, y))| {
                    let side = if i > 0 && (centers[i - 1].0 - x).abs() < 1. && centers[i - 1].1 > y
                    {
                        -1.
                    } else {
                        1.
                    };
                    let dy = (line.row - y - 10.5 * side).abs();
                    let dx = (cx - x).abs();
                    (dx <= 2.0 && dy <= 2.5).then_some((i, dx + dy))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))?
                .0;
            if vertical[closest] {
                return None;
            }
            vertical[closest] = true;
        } else {
            let mut covered = vec![];
            let mut exact = false;
            for (i, &(x, y)) in centers.iter().enumerate() {
                let side = if i + 1 < n && (centers[i + 1].0 - x).abs() < 1. && centers[i + 1].1 < y
                {
                    1.
                } else {
                    -1.
                };
                let distance = if (y.round() as i32 + 3).rem_euclid(16) <= 6 {
                    8.
                } else {
                    16.
                };
                let dy = (line.row - y) * side;
                if l - 1.5 <= x && x <= r + 1.5 && dy >= distance - 2.5 && dy <= distance + 18. {
                    exact |= (dy - distance).abs() <= 2.5;
                    covered.push(i);
                }
            }
            if !exact || covered.is_empty() || covered.iter().any(|&i| horizontal[i]) {
                return None;
            }
            for i in covered {
                horizontal[i] = true;
            }
        }
        signs.push(Sign::Stroke {
            x: (left + line.x) as f32,
            y: y(s, line.row) - line.height as f32 / scale / 2.,
            width: line.width as f32,
            height: line.height as f32 / scale,
        });
    }
    // Anexe o ictus à cabeça que o recebeu. Uma série de episemas
    // consecutivos pode ser escrita com underscores ao fim da série.
    let mut result = String::new();
    let mut span = 0;
    for (i, c) in code.chars().enumerate() {
        result.push(c);
        if vertical[i] {
            result.push('\'');
        }
        if horizontal[i] {
            span += 1;
            if i + 1 == n || !horizontal[i + 1] {
                result.extend(std::iter::repeat_n('_', span));
                span = 0;
            }
        }
    }
    Some(Mark {
        left,
        right: left + cols.len(),
        code: result,
        similarity,
        matched: Some(hit),
        signs,
    })
}

pub(crate) fn with_strokes(cols: &[u128], left: usize, s: &Staff) -> Option<Mark> {
    let bands = by_bands(cols, left, s);
    // Se a primeira leitura viu apenas um sinal, pode haver outro
    // na mesma faixa, mas em um componente independente.
    let connected = by_components(cols, left, s);
    match (bands, connected) {
        (Some(a), Some(b)) if b.signs.len() > a.signs.len() => Some(b),
        (Some(a), _) => Some(a),
        (_, b) => b,
    }
}
