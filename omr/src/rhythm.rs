//! Sinais soltos, em coordenadas normalizadas a 16 unidades por entrelinha.
use crate::{Mark, Staff, font::UNIT, templates::templates};

#[derive(Clone, Debug)]
pub(crate) enum Sign {
    Dot(f32, f32),
    Stroke { x: f32, y: f32, width: f32, height: f32 },
}

fn bands(cols: &[u128]) -> impl Iterator<Item=(i32,i32)> {
    let mut rows = cols.iter().fold(0, |a,c| a | c);
    std::iter::from_fn(move || {
        if rows == 0 { return None; }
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
    for (a,b) in bands(cols) {
        let mid = (a+b-1)/2;
        if !(2..=6).contains(&(b-a)) || centers.len() == 2 ||
           ((29..=83).contains(&mid) && (mid+3)%16 <= 5) {
            return false;
        }
        centers.push((a+b-1) as f32 / 2.);
    }
    if let [a,b] = centers[..] && ((b-a) % UNIT - 8.).abs() < 5. {
        return false;
    }
    for row in centers {
        mark.code.push('.');
        mark.signs.push(Sign::Dot(left as f32 + cols.len() as f32 / 2., y(s,row)));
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
pub(crate) fn with_strokes(cols: &[u128], left: usize, s: &Staff) -> Option<Mark> {
    let scale = UNIT / s.gap;
    let width = cols.len() as f32 * scale;
    if !(5.5..=12.).contains(&width) { return None; }
    let mut strokes = vec![];
    let mut remove = 0;
    for (a,b) in bands(cols) {
        let height = b-a;
        if height > 7 { continue; }
        let mask = ((1u128 << height)-1) << a;
        let x = cols.iter().position(|c| c & mask != 0)?;
        let end = cols.iter().rposition(|c| c & mask != 0)? + 1;
        let w = (end-x) as f32 * scale;
        if (x+end).abs_diff(cols.len()) as f32 * scale > 3. { continue; }
        let vertical = height >= 3 && w <= 3.;
        if !vertical && !(height <= 2 && w >= 5.5) { continue; }
        strokes.push(Stroke{x, width:end-x, row:(a+b-1) as f32 / 2., height, vertical});
        remove |= mask;
    }
    if strokes.is_empty() || strokes.len()>2 {return None;}
    let body: Vec<_> = cols.iter().map(|c| c & !remove).collect();
    let (mut code,similarity,hit) = crate::music::identify(&body,width,true)?;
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
            if vertical || t.pitches.len() != 1 || (line.row-start-10.5).abs()>2.5 {
                return None;
            }
            vertical = true;
        } else {
            let edge = if line.row < end { end } else { start };
            let distance = if (edge.round() as i32 + 3).rem_euclid(16) <= 6 { 8. } else { 16. };
            if ((line.row-edge).abs()-distance).abs()>2.5 || (line.row > start && t.pitches.len()==1) {
                return None;
            }
            horizontal += 1;
        }
        signs.push(Sign::Stroke{
            x:(left+line.x) as f32, y:y(s,line.row)-line.height as f32/scale/2.,
            width:line.width as f32, height:line.height as f32/scale,
        });
    }
    if horizontal>t.pitches.len() { return None; }
    if vertical { code.push('\''); }
    code.extend(std::iter::repeat_n('_', horizontal));
    Some(Mark {left,right:left+cols.len(),code,similarity,matched:Some(hit),signs})
}
