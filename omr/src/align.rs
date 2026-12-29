//! O texto impresso é centrado na primeira nota, frequentemente pela vogal.
//! Uma lacuna no OCR nunca desloca todas as sílabas seguintes.
use crate::{Character, Mark, System};

#[derive(Default, Debug)]
pub(crate) struct Group {
    pub code: String,
    pub lyric: String,
    pub joined: bool,
    pub bar: bool,
    x: f32,
}

pub(crate) fn groups(system: &System) -> Vec<Group> {
    let gap = system.staff.gap;
    let mut groups: Vec<Group> = vec![];
    let mut prev: Option<&Mark> = None;
    for mark in &system.marks {
        if let Some(last) = groups.last_mut()
            && !last.bar
            && !mark.is_bar()
            && let Some(p) = prev
            && (!p.is_note() || (mark.left - p.right) as f32 <= gap * 0.53)
        {
            if !p.is_note() {
                last.x = mark.middle()
            }
            if (mark.left - p.right) as f32 > gap * 0.2 && p.is_note() {
                last.code.push('/');
            }
            last.code.push_str(&mark.code);
        } else {
            groups.push(Group {
                code: mark.code.clone(),
                bar: mark.is_bar(),
                x: mark.middle(),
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
    groups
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
