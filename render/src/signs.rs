//! Pontos, episemas, arcos e linhas suplementares.
use crate::greciliae::{LINE_GAP, NOTE_WIDTH};
use crate::layout::Glyph;
use crate::nabc::{self, Tradition};
use crate::{NoteView, Symbol};

pub struct Stroke {
    pub start: f64,
    pub end: f64,
    pub y: f64,
    bridge: bool,
}

/// As posições são relativas ao centro da nota. Uma mora em linha procura um
/// espaço livre, e duas moras podem acompanhar as duas alturas.
pub fn place_signs(glyphs: &mut [Glyph]) {
    let half = LINE_GAP / 2.0;
    // Índices das notas desde o último símbolo que não é nota.
    let mut notes: Vec<usize> = Vec::new();
    for index in 0..glyphs.len() {
        let Symbol::Note(n) = glyphs[index].symbol else {
            notes.clear();
            continue;
        };
        let (x, y) = (glyphs[index].x, glyphs[index].y);
        let prev = notes.last().map(|&i| (glyphs[i].x, glyphs[i].y));
        let side = match prev {
            Some((px, py)) if px == x && py > y => -1.0,
            _ => 1.0,
        };
        if n.vertical {
            let side = if n.ictus == 0 {
                side
            } else {
                f64::from(n.ictus)
            };
            glyphs[index].vertical = Some(side * half);
        }
        // Em i.h. e h.i., a nota vizinha no mesmo glifo já ocupa o espaço de
        // cima. O ponto da nota em linha desce, como no Gregorio.
        let above = |i: usize| glyphs[i].y == y - half;
        let follows = n.glyph.is_none()
            && notes.last().is_some_and(|&i| {
                above(i) && matches!(glyphs[i].symbol, Symbol::Note(p) if p.mora > 0)
            });
        let under = glyphs
            .get(index + 1)
            .is_some_and(|next| next.x == x && above(index + 1));
        let down = follows || under;
        let mut dots: Vec<f64> = Vec::new();
        for i in 0..n.mora {
            let paired = prev
                .map(|(_, py)| py - y)
                .filter(|dy| n.mora == 2 && i == 1 && *dy != 0.0);
            let offset = paired.unwrap_or(0.0);
            let forced = n.dots.get(i).copied().filter(|d| *d != 0).map(f64::from);
            let direction = forced.unwrap_or(if offset > 0.0 || i == 0 && down {
                1.0
            } else {
                -1.0
            });
            let mut dot = offset;
            if (y + offset) % LINE_GAP == 0.0 {
                dot += direction * half;
            }
            if dots.contains(&dot) {
                dot += forced.unwrap_or(if dot < 0.0 { 1.0 } else { -1.0 }) * LINE_GAP;
            }
            dots.push(dot);
        }
        glyphs[index].dots = dots;
        notes.push(index);
        // ghg___ estende o episema para as duas notas anteriores.
        for (i, options) in n.episemas.iter().enumerate() {
            let Some(&target) = notes.len().checked_sub(1 + i).map(|at| &notes[at]) else {
                break;
            };
            let has = |c: char| options.contains(c);
            let (tx, ty) = (glyphs[target].x, glyphs[target].y);
            let covered = glyphs
                .get(index + 1 - i)
                .is_some_and(|next| next.x == tx && next.y < ty);
            let sign = if has('0') || !has('1') && covered {
                1.0
            } else {
                -1.0
            };
            let short = has('3') || has('4') || has('5');
            let width = NOTE_WIDTH * if short { 2.0 / 3.0 } else { 1.0 };
            let shift = (NOTE_WIDTH - width) / 2.0
                * if has('3') {
                    -1.0
                } else if has('5') {
                    1.0
                } else {
                    0.0
                };
            let distance = if ty % LINE_GAP == 0.0 { half } else { LINE_GAP };
            let crowded =
                distance == half && glyphs[target].vertical.is_some_and(|v| v.signum() == sign);
            let extra = if crowded { LINE_GAP } else { 0.0 };
            glyphs[target].strokes.push(Stroke {
                bridge: !has('2') && !short,
                start: shift - width / 2.0,
                end: shift + width / 2.0,
                y: sign * (distance + extra),
            });
        }
    }

    // Una os traços de notas vizinhas na altura do mais distante.
    let mut span: Vec<usize> = Vec::new();
    for i in 0..glyphs.len() {
        let bridge = glyphs[i].strokes.first().is_some_and(|s| s.bridge);
        let apart = span.last().is_some_and(|&p| {
            let (glyph, prev) = (&glyphs[i], &glyphs[p]);
            bridge
                && (glyph.x <= prev.x
                    || glyph.x - prev.x > NOTE_WIDTH * 1.65
                    || glyph.strokes[0].y.signum() != prev.strokes[0].y.signum()
                    || (glyph.y - prev.y).abs() > LINE_GAP)
        });
        if !bridge || apart {
            join_strokes(glyphs, &span);
            span.clear();
        }
        if bridge {
            span.push(i);
        }
    }
    join_strokes(glyphs, &span);
}

fn join_strokes(glyphs: &mut [Glyph], span: &[usize]) {
    if span.len() < 2 {
        return;
    }
    let side = glyphs[span[0]].strokes[0].y.signum();
    let y = side
        * span
            .iter()
            .map(|&i| side * (glyphs[i].y + glyphs[i].strokes[0].y))
            .fold(f64::NEG_INFINITY, f64::max);
    for (at, &i) in span.iter().enumerate() {
        let end = span
            .get(at + 1)
            .map(|&next| glyphs[next].x - glyphs[i].x + glyphs[next].strokes[0].start);
        let glyph = &mut glyphs[i];
        glyph.strokes[0].y = y - glyph.y;
        if let Some(end) = end {
            glyph.strokes[0].end = end;
        }
    }
}

/// Arco ou chave, nas coordenadas da pauta já justificada.
pub struct Bracket {
    pub kind: String,
    pub x: f64,
    pub end: f64,
    pub y: f64,
}

enum Reach {
    Length(f64),
    Open,
    Close,
}

fn parse_bracket(code: &str) -> Option<(&str, f64, Reach)> {
    let (kind, rest) = code.strip_prefix('[')?.strip_suffix(']')?.split_once(':')?;
    let (edge, reach) = rest.split_at_checked(1)?;
    let edge = match edge {
        "0" => 1.0,
        "1" => -1.0,
        _ => return None,
    };
    let reach = match reach {
        "{" => Reach::Open,
        "}" => Reach::Close,
        length => {
            let mm = decimal(length.strip_prefix(';')?.strip_suffix("mm")?)?;
            (mm > 0.0).then_some(Reach::Length(mm))?
        }
    };
    matches!(kind, "ob" | "ocb" | "ocba").then_some((kind, edge, reach))
}

pub fn decimal(text: &str) -> Option<f64> {
    text.bytes()
        .all(|b| b.is_ascii_digit() || b == b'.')
        .then(|| text.parse().ok())
        .flatten()
}

/// Um arco variável pode atravessar uma quebra e é retomado a partir da
/// margem seguinte.
pub struct Brackets {
    pub mm: f64,
    pub pending: Option<String>,
}

impl Brackets {
    pub fn place(&mut self, points: &[(&str, f64)], left: f64, right: f64, y: f64) -> Vec<Bracket> {
        let mut arcs = Vec::new();
        let mut from = left;
        for (code, x) in points {
            let Some((kind, edge, reach)) = parse_bracket(code) else {
                continue;
            };
            let at = x + edge * NOTE_WIDTH / 2.0;
            let mut push = |x, end| {
                arcs.push(Bracket {
                    kind: kind.into(),
                    x,
                    end,
                    y,
                })
            };
            match reach {
                Reach::Length(mm) => push(at, (at + mm * self.mm).min(right)),
                Reach::Open => {
                    self.pending = Some(kind.into());
                    from = at;
                }
                Reach::Close if self.pending.as_deref() == Some(kind) => {
                    push(from, at);
                    self.pending = None;
                }
                Reach::Close => (),
            }
        }
        if let Some(kind) = &self.pending {
            arcs.push(Bracket {
                kind: kind.clone(),
                x: from,
                end: right,
                y,
            });
        }
        arcs
    }
}

fn extra<'a>(note: &'a NoteView, prefix: &str) -> &'a str {
    note.extras
        .iter()
        .find_map(|t| t.strip_prefix(prefix))
        .map_or("", |t| t.strip_suffix(']').unwrap_or(t))
}

pub fn choral_sign(note: &NoteView) -> &str {
    extra(note, "[cs:")
}

pub fn nabc_choral(note: &NoteView) -> Option<nabc::Run> {
    let code = extra(note, "[cn:");
    (!code.is_empty()).then(|| nabc::shape(code, Tradition::Gall, LINE_GAP * 0.65))
}

pub struct Ledger {
    pub x1: f64,
    pub x2: f64,
    pub y: f64,
}

/// Linhas suplementares de comprimento fixo (`[oll:…]` e `[ull:…]`).
pub fn fixed_ledgers(note: &NoteView, mm: f64, bottom: f64, y: f64) -> Vec<Ledger> {
    note.extras
        .iter()
        .filter_map(|t| {
            let (kind, rest) = t.strip_prefix('[')?.strip_suffix("mm]")?.split_once(':')?;
            let line = match kind {
                "oll" => -LINE_GAP,
                "ull" => bottom + LINE_GAP,
                _ => return None,
            };
            let (from, length) = rest.split_once(';')?;
            let x1 = match from {
                "0" => 0.0,
                "1" => -NOTE_WIDTH / 2.0,
                from => -decimal(from.strip_suffix("mm")?)? * mm,
            };
            Some(Ledger {
                x1,
                x2: decimal(length)? * mm,
                y: line - y,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variable_arcs_continue_on_the_next_staff() {
        let mut brackets = Brackets {
            mm: 10.0,
            pending: None,
        };
        let half = NOTE_WIDTH / 2.0;
        let arcs = brackets.place(&[("[ocba:1{]", 200.0)], 0.0, 900.0, -50.0);
        assert_eq!((arcs[0].x, arcs[0].end), (200.0 - half, 900.0));
        let arcs = brackets.place(&[("[ocba:0}]", 300.0)], 80.0, 900.0, -50.0);
        assert_eq!((arcs[0].x, arcs[0].end), (80.0, 300.0 + half));
        let points = [
            ("[ob:0;33mm]", 0.0),
            ("[ob:0;1.2.3mm]", 0.0),
            ("[ob:2{]", 0.0),
        ];
        let arcs = brackets.place(&points, 80.0, 900.0, -50.0);
        assert_eq!(arcs.len(), 1);
        assert_eq!(arcs[0].end, half + 330.0);
    }
}
