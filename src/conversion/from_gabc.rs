use crate::{gabc, music};
use music::{Boundary, Group, Header, Score};

/// Copia a partitura para o modelo independente do arquivo de origem.
pub fn from_gabc(source: &gabc::Score<'_>) -> Score {
    let mut score = Score::default();
    for header in &source.headers {
        score.headers.push(Header {
            line: header.line,
            name: header.name.into(),
            value: header.value.clone(),
        });
    }
    let nabc_lines = score.nabc_lines();
    let staff_lines = score.staff_lines();
    let mut previous_line = None;
    for group in &source.groups {
        let before = if !group.starts_word {
            Boundary::Continue
        } else if previous_line.is_some_and(|line| group.line != line) {
            Boundary::Line
        } else {
            Boundary::Word
        };
        score.groups.push(Group {
            comments: vec![],
            line: group.line,
            before,
            lyric: (!group.lyric.is_empty()).then(|| group.lyric.clone()),
            segments: match group.uncommented_music() {
                Some(text) => music::parse_staff_segments(&text, nabc_lines, staff_lines),
                None => {
                    music::parse_staff_fields(group.fields.iter().copied(), nabc_lines, staff_lines)
                }
            },
        });
        previous_line = Some(group.line);
    }
    for annotation in &source.comments {
        let comment = music::Comment {
            line: annotation.line,
            text: annotation.text.into(),
        };
        // Um comentário depois do último grupo permanece no fim da peça.
        match annotation.group {
            Some(index) if !score.groups.is_empty() => {
                let last = score.groups.len() - 1;
                score.groups[index.min(last)].comments.push(comment);
            }
            _ => score.comments.push(comment),
        }
    }
    score
}
