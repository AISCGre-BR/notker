//! A seleção de uma textarea usa unidades UTF-16 e quebras de linha LF.
use serde::Serialize;

#[derive(Serialize)]
pub struct SourceGroup {
    lyric: [usize; 2],
    notes: Vec<[usize; 2]>,
    end: usize,
}

pub fn positions(text: &str) -> Result<Vec<SourceGroup>, String> {
    let groups = notker::gabc::positions(text).map_err(|err| err.to_string())?;
    // Os limites chegam em ordem. Percorra a partitura uma única vez.
    let (mut bytes, mut units) = (0, 0);
    let mut position = |next| {
        let part: &str = &text[bytes..next];
        units += part.encode_utf16().count() - part.matches("\r\n").count();
        bytes = next;
        units
    };
    Ok(groups
        .into_iter()
        .map(|group| SourceGroup {
            lyric: [position(group.lyric.start), position(group.lyric.end)],
            notes: group
                .notes
                .into_iter()
                .map(|note| [position(note.start), position(note.end)])
                .collect(),
            end: position(group.end),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_uses_textarea_offsets_and_all_the_notes_of_a_neume() {
        let text = "%%\r\n(c4) 🎵Ký(gh_1)ri(i.)e(g)";
        let groups = positions(text).unwrap();
        assert_eq!(groups[1].lyric, [8, 12]);
        assert_eq!(groups[1].notes, [[13, 14], [14, 17]]);
        assert_eq!(groups[2].notes, [[21, 23]]);
        assert_eq!(
            groups[3].end,
            text.replace("\r\n", "\n").encode_utf16().count()
        );
    }
}
