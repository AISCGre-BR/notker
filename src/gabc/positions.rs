use super::{Group, ParseError, parse};
use crate::music;
use std::ops::Range;

/// Intervalos UTF-8 no GABC de origem, com fim exclusivo. As notas seguem
/// a mesma ordem de Score::notes, inclusive dentro de fusões e glifos compostos.
#[derive(Debug, PartialEq, Eq)]
pub struct GroupPosition {
    pub lyric: Range<usize>,
    pub notes: Vec<Range<usize>>,
    pub end: usize,
}

pub fn positions(source: &str) -> Result<Vec<GroupPosition>, ParseError> {
    let score = parse(source)?;
    let lines = score
        .headers
        .iter()
        .rev()
        .find(|h| h.name == "nabc-lines")
        .and_then(|h| h.value.parse().ok())
        .unwrap_or(0);
    Ok(score
        .groups
        .iter()
        .map(|group| {
            let clean = group.uncommented_music();
            let ranges = match clean {
                Some(ref text) => notes(group, music::split_fields(text), lines),
                None => notes(group, group.fields.iter().copied(), lines),
            };
            GroupPosition {
                lyric: group.start..group.music_start - 1,
                notes: ranges,
                end: group.end,
            }
        })
        .collect())
}

fn notes<'a>(
    group: &Group<'a>,
    fields: impl Iterator<Item = &'a str>,
    lines: usize,
) -> Vec<Range<usize>> {
    let mut notes = Vec::new();
    let mut comments = group.music_comments.iter().peekable();
    let mut removed = 0;
    // O leitor musical ignora comentários. Reponha seus bytes só ao
    // ultrapassá-los, sem anexar à nota um comentário imediatamente posterior.
    let mut original = |offset: usize, start: bool| {
        while let Some(comment) = comments.peek() {
            let pos = offset + removed;
            if comment.byte_offset > pos || (!start && comment.byte_offset == pos) {
                break;
            }
            removed += comment.text.len();
            comments.next();
        }
        group.music_start + offset + removed
    };
    let mut offset = 0;
    let mut skip = 0;
    for mut field in fields {
        if skip > 0 {
            skip -= 1;
            offset += field.len() + 1;
            continue;
        }
        while !field.is_empty() {
            let (event, rest) = music::next_event(field);
            let end = offset + field.len() - rest.len();
            if event.note().is_some() {
                notes.push(original(offset, true)..original(end, false));
            }
            offset = end;
            field = rest;
        }
        offset += 1;
        skip = if lines == 0 { usize::MAX } else { lines };
    }
    notes
}
