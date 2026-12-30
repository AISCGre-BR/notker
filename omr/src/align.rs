//! O texto impresso é centrado na primeira nota, frequentemente pela vogal.
//! Uma lacuna no OCR nunca desloca todas as sílabas seguintes.
use crate::{Character, Mark, Region, System, Tradition};

#[derive(Default, Debug)]
pub(crate) struct Group {
    pub code: String,
    pub lyric: String,
    pub joined: bool,
    pub bar: bool,
    x: f32,
    left: usize,
    right: usize,
    pub nabc: [String; 2],
}

// Os inclinata continuam o neuma anterior mesmo com um espaço visível.
// Na impressão Triplex o vão entre duas figuras distintas é menor que
// no Notker. Notas repetidas podem ter o mesmo vão sem indicar divisão.
fn separator(a: &Mark, b: &Mark, space: f32, triplex: bool) -> &'static str {
    if !a.is_note() || b.code.starts_with(|c: char| c.is_ascii_uppercase()) {
        return "";
    }
    let last = a
        .code
        .bytes()
        .rev()
        .find(|c| matches!(c, b'a'..=b'm' | b'A'..=b'M'));
    let first = b.code.bytes().next();
    if triplex && space > 0.14 && last.is_some_and(|x| x.is_ascii_uppercase()) {
        return "/";
    }
    let rising = last
        .zip(first)
        .is_some_and(|(x, y)| x.to_ascii_lowercase() < y);
    if triplex
        && space < 0.13
        && rising
        && (b.code.contains('w') || (a.code.contains('w') && b.code.ends_with('v')))
    {
        return "!";
    }
    let compound = |m: &Mark| {
        m.matched
            .as_ref()
            .is_some_and(|hit| crate::templates::templates()[hit.index].pitches.len() > 1)
    };
    if space > 0.2 || (triplex && space > 0.14 && (compound(a) || compound(b))) {
        "/"
    } else {
        ""
    }
}

pub(crate) fn groups(system: &System) -> Vec<Group> {
    let gap = system.staff.gap;
    let mut groups: Vec<Group> = vec![];
    let mut prev: Option<&Mark> = None;
    for mark in &system.marks {
        if let Some(last) = groups.last_mut()
            && !last.bar
            && !mark.is_bar()
            && !mark.is_clef()
            && let Some(p) = prev
            && (!p.is_note() || (mark.left - p.right) as f32 <= gap * 0.53)
        {
            if !p.is_note() {
                last.x = mark.middle()
            }
            let space = (mark.left - p.right) as f32 / gap;
            // A bivirga/trivirga (ou distropha/tristropha) imprime
            // cabeças iguais lado a lado. Não confundir com puncta.
            let compact = match mark.code.as_bytes() {
                &[pitch @ b'a'..=b'm', shape @ (b'v' | b's')]
                    if p.code == mark.code && (0.10..=0.34).contains(&space) =>
                {
                    let same = [pitch, shape, shape];
                    last.code.ends_with(&mark.code) || last.code.as_bytes().ends_with(&same)
                }
                _ => false,
            };
            if compact {
                last.code.push(mark.code.as_bytes()[1] as char);
            } else {
                last.code
                    .push_str(separator(p, mark, space, system.triplex.is_some()));
                last.code.push_str(&mark.code);
            }
            last.right = mark.right;
        } else {
            groups.push(Group {
                code: mark.code.clone(),
                bar: mark.is_bar() || mark.is_clef(),
                x: mark.middle(),
                left: mark.left,
                right: mark.right,
                ..Group::default()
            });
        }
        prev = Some(mark);
    }
    let mut chars = &system.characters[..];
    if let Some((initial, rest)) = chars.split_first()
        && initial.right <= system.staff.left
        && let Some(first) = groups.iter_mut().find(|g| !g.bar)
    {
        first.lyric.push(initial.ch);
        chars = rest;
    }
    align(&mut groups, chars, gap);
    // Um intervalo maior pode separar neumas da mesma sílaba. Só reúna
    // o grupo sem texto se o hífen impresso ligar as duas sílabas vizinhas.
    if system.triplex.is_some() {
        for i in (1..groups.len().saturating_sub(1)).rev() {
            let (a, b, c) = (&groups[i - 1], &groups[i], &groups[i + 1]);
            if !a.bar
                && !b.bar
                && !c.bar
                && !a.lyric.is_empty()
                && b.lyric.is_empty()
                && !c.lyric.is_empty()
                && (b.left.saturating_sub(a.right) as f32) < 1.5 * gap
                && chars
                    .iter()
                    .any(|ch| ch.ch == '-' && ch.left as f32 > a.x && (ch.right as f32) < c.x)
            {
                let middle = groups.remove(i);
                let prev = &mut groups[i - 1];
                prev.code.push('/');
                prev.code.push_str(&middle.code);
                prev.right = middle.right;
                groups[i].joined = true;
            }
        }
    }
    groups
}

/// Posição NABC de uma letra externa na grade de 3 × 3 do neuma.
/// O centro (5) exige um glifo composto e não é inferido por proximidade.
fn position(base: Region, letter: Region) -> Option<char> {
    let x = (letter.left + letter.right) / 2;
    let y = (letter.top + letter.bottom) / 2;
    let col = if x < base.left {
        0
    } else if x >= base.right {
        2
    } else {
        1
    };
    let row = if y < base.top + base.height() / 4 {
        0
    } else if y >= base.bottom - base.height() / 4 {
        2
    } else {
        1
    };
    let digit = 1 + row * 3 + col;
    (digit != 5).then(|| char::from(b'0' + digit))
}

/// Em Laon sinais sucessivos podem partilhar uma pequena parte da extensão
/// horizontal. Não trate figuras verticais empilhadas como um simples recuo.
fn nabc_spacing(a: &crate::AncientSign, b: &crate::AncientSign, gap: f32) -> char {
    let overlap = a.region.right as f32 - b.region.left as f32;
    let dx = b.region.left as f32 - a.region.left as f32;
    if a.tradition == Tradition::Laon
        && b.tradition == Tradition::Laon
        && a.similarity >= 0.76
        && b.similarity >= 0.76
        && a.code != b.code
        && overlap >= gap * 0.04
        && overlap <= gap * 0.24
        && dx >= a.region.width() as f32 * 0.6
    {
        '`'
    } else {
        '/'
    }
}

/// Alinha ao intervalo horizontal do grupo. Barras impedem atravessar uma divisão.
pub(crate) fn assign(
    system: &mut System,
    groups: &mut [Group],
    mode: crate::NabcHeights,
) -> (usize, usize) {
    let mut count = 0;
    let signs = &mut system.ancient;
    let mut additions = vec![String::new(); signs.len()];
    for sign in signs.iter_mut() {
        if sign.similarity < 0.73 {
            continue;
        }
        let x = (sign.region.left + sign.region.right) as f32 / 2.;
        let distance = |g: &Group| (x - x.clamp(g.left as f32, g.right as f32)).abs();
        let Some((i, g)) = groups
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| distance(a).total_cmp(&distance(b)))
        else {
            continue;
        };
        if !g.bar && distance(g) <= system.staff.gap * 1.25 {
            sign.group = Some(i);
        }
    }
    // Uma letra sem nenhum neuma de apoio pode ser uma forma pequena
    // ambígua (por exemplo um uncinus parecido com c). Aceite a alternativa
    // somente se a forma se repetir em outros grupos da mesma faixa.
    let mut recovered = Vec::new();
    for (i, sign) in signs.iter().enumerate() {
        let (Some(group), Some(alt)) = (sign.group, sign.alternative) else {
            continue;
        };
        if !sign.letter()
            || sign.trained
            || signs
                .iter()
                .any(|b| !b.letter() && b.tradition == sign.tradition && b.group == Some(group))
        {
            continue;
        }
        let center = (sign.region.left + sign.region.right) as f32 / 2.;
        if (center - groups[group].x).abs() > 0.45 * system.staff.gap {
            continue;
        }
        let evidence = signs
            .iter()
            .filter(|b| {
                b.group.is_some()
                    && b.group != Some(group)
                    && b.tradition == sign.tradition
                    && b.code == alt.code
                    && b.similarity >= 0.78
                    && (0.75..=1.33)
                        .contains(&(b.region.width() as f32 / sign.region.width() as f32))
                    && (0.75..=1.33)
                        .contains(&(b.region.height() as f32 / sign.region.height() as f32))
            })
            .map(|b| b.group)
            .collect::<std::collections::BTreeSet<_>>();
        if evidence.len() >= 3 {
            recovered.push((i, alt));
        }
    }
    for (i, alt) in recovered {
        signs[i].code = alt.code;
        signs[i].glyph = alt.glyph;
        signs[i].similarity = alt.similarity;
        signs[i].contextual = true;
    }
    // Uma letra isolada só é escrita se tiver base na mesma tradição e sílaba.
    for i in 0..signs.len() {
        let letter = &signs[i];
        if !letter.letter() || letter.group.is_none() {
            continue;
        }
        let r = letter.region;
        let nearest = signs
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                !b.letter() && b.group == letter.group && b.tradition == letter.tradition
            })
            .filter_map(|(index, b)| {
                let area = b.region;
                let dx = area.left.saturating_sub(r.right) + r.left.saturating_sub(area.right);
                let dy = area.top.saturating_sub(r.bottom) + r.top.saturating_sub(area.bottom);
                Some((dx + dy, index, position(area, r)?))
            })
            .min();
        if let Some((dist, index, digit)) = nearest
            && (dist as f32) < 0.6 * system.staff.gap
        {
            additions[index].push_str(letter.code);
            additions[index].push(digit);
        } else {
            signs[i].group = None;
        }
    }
    let heights = crate::symbols::heights::infer(signs, &system.staff, mode);
    let mut previous = vec![[None; 2]; groups.len()];
    for (index, (sign, extra)) in signs.iter().zip(additions).enumerate() {
        let Some(i) = sign.group else { continue };
        count += 1;
        if sign.letter() {
            continue;
        }
        let layer = usize::from(sign.tradition == Tradition::Laon);
        let field = &mut groups[i].nabc[layer];
        if let Some(old) = previous[i][layer] {
            field.push(nabc_spacing(&signs[old], sign, system.staff.gap));
        }
        previous[i][layer] = Some(index);
        field.push_str(&sign.export_code());
        field.push_str(&extra);
    }
    (count, heights)
}

fn align(groups: &mut [Group], chars: &[Character], gap: f32) {
    let notes: Vec<_> = groups
        .iter()
        .enumerate()
        .filter_map(|(i, g)| (!g.bar).then_some(i))
        .collect();
    if notes.is_empty() {
        return;
    }
    let mut at = 0;
    let mut prev = (!groups[notes[0]].lyric.is_empty()).then_some(0);
    let mut prev_right = groups[notes[0]].x as usize;
    let mut hyphen = false;
    let whole = printed_syllables(groups, &notes, chars, gap);
    for (c, owner) in chars.iter().zip(whole) {
        let x = (c.left + c.right) as f32 / 2.;
        if c.ch == '-' {
            hyphen = true;
            continue;
        }
        let punct = ".,:".contains(c.ch);
        if let Some(owner) = owner {
            at = at.max(owner);
        } else if !punct {
            while at + 1 < notes.len() {
                let (a, b) = (groups[notes[at]].x, groups[notes[at + 1]].x);
                if x < (a + b) * 0.5 && !(hyphen && a < x && prev == Some(at)) {
                    break;
                }
                at += 1;
            }
        }
        let i = notes[at];
        if (owner.is_none() && (x - groups[i].x).abs() > 1.45 * gap)
            || (punct && groups[i].lyric.is_empty())
        {
            continue;
        }
        if let Some(p) = prev
            && p != at
            && notes[p] + 1 == i
        {
            groups[i].joined = hyphen || (c.left.saturating_sub(prev_right) as f32) < 0.34 * gap;
        }
        groups[i].lyric.push(c.ch);
        prev = Some(at);
        prev_right = c.right;
        hyphen = false;
    }
}

/// Um trecho impresso entre espaços ou hífens que só alcança um grupo musical é uma sílaba inteira:
/// todas as letras dela pertencem a esse grupo, mesmo as que ficam longe da primeira nota.
fn printed_syllables(
    groups: &[Group],
    notes: &[usize],
    chars: &[Character],
    gap: f32,
) -> Vec<Option<usize>> {
    let mut owners = vec![None; chars.len()];
    let mut start = 0;
    while start < chars.len() {
        let mut end = start + 1;
        while end < chars.len()
            && chars[start].ch != '-'
            && chars[end].ch != '-'
            && (chars[end].left.saturating_sub(chars[end - 1].right) as f32) < 0.3 * gap
        {
            end += 1;
        }
        let (left, right) = (chars[start].left as f32, chars[end - 1].right as f32);
        let distance = |i: usize| (groups[notes[i]].x - (left + right) / 2.).abs();
        let reached = (0..notes.len())
            .filter(|&i| (left - 0.3 * gap..right + 0.3 * gap).contains(&groups[notes[i]].x))
            .count();
        if chars[start].ch != '-'
            && reached <= 1
            && let Some(near) =
                (0..notes.len()).min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
            && distance(near) < (right - left) / 2. + 0.5 * gap
        {
            owners[start..end].fill(Some(near));
        }
        start = end;
    }
    owners
}
