use crate::editor::{SharedEditor, View};
use notker::music::{Boundary, Group, Score, Segment};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct LyricChange {
    pub(crate) group: usize,
    pub(crate) lyric: String,
    pub(crate) joined: bool,
    #[serde(default)]
    pub(crate) append: bool,
}

pub(crate) fn change_lyrics(score: &mut Score, changes: Vec<LyricChange>) -> Result<(), String> {
    for LyricChange {
        group,
        lyric,
        joined,
        append,
    } in changes
    {
        if append {
            // O índice segue a última sílaba, antes da barra final.
            let previous = score
                .groups
                .get(..group)
                .and_then(|groups| groups.last())
                .ok_or("Posição de sílaba inválida.")?;
            score.groups.insert(
                group,
                Group {
                    line: previous.line,
                    comments: vec![],
                    before: Boundary::Word,
                    lyric: None,
                    segments: vec![Segment::default()],
                },
            );
        }
        let target = score.groups.get_mut(group).ok_or("Grupo inexistente.")?;
        if lyric != target.lyric.as_deref().unwrap_or_default() {
            if lyric != lyric.trim() || lyric.contains(['\n', '\r', '%']) {
                return Err(format!(
                    "Grupo {}: remova espaços nas extremidades, quebras de linha e %.",
                    group + 1
                ));
            }
            let sample = format!("%%\n{lyric}()");
            let parsed = notker::gabc::parse(&sample).map_err(|err| err.to_string())?;
            if parsed.groups.len() != 1 || parsed.groups[0].lyric != lyric {
                return Err(format!("Grupo {}: texto GABC inválido.", group + 1));
            }
            target.lyric = (!lyric.is_empty()).then_some(lyric);
        }
        // Manter quebras de linha do original ao corrigir apenas a grafia.
        if joined != (target.before == Boundary::Continue) {
            target.before = if joined {
                Boundary::Continue
            } else {
                Boundary::Word
            };
        }
    }
    Ok(())
}

#[tauri::command]
pub fn set_lyrics(
    editor: tauri::State<'_, SharedEditor>,
    piece: usize,
    changes: Vec<LyricChange>,
) -> Result<View, String> {
    editor
        .lock()
        .unwrap()
        .edit(piece, |score| change_lyrics(score, changes))
}

#[tauri::command]
pub fn set_chord(
    editor: tauri::State<'_, SharedEditor>,
    piece: usize,
    group: usize,
    value: String,
) -> Result<View, String> {
    editor
        .lock()
        .unwrap()
        .edit(piece, |score| change_chord(score, group, &value))
}

fn change_chord(score: &mut Score, group: usize, value: &str) -> Result<(), String> {
    let target = score.groups.get(group).ok_or("Grupo inexistente.")?;
    if !target
        .segments
        .iter()
        .any(|segment| segment.events.iter().any(|e| e.note().is_some()))
    {
        return Err("Selecione uma sílaba com notas.".into());
    }
    let lyric = notker::chords::with_chord(target.lyric.as_deref().unwrap_or_default(), value)?;
    let joined = target.before == Boundary::Continue;
    change_lyrics(
        score,
        vec![LyricChange {
            group,
            lyric,
            joined,
            append: false,
        }],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::Editor;
    use notker::document::{Format, Revision};

    fn change(group: usize, lyric: &str, joined: bool) -> LyricChange {
        LyricChange {
            group,
            lyric: lyric.into(),
            joined,
            append: false,
        }
    }

    #[test]
    fn chord_edits_round_trip_and_undo_without_losing_rubric() {
        let source = "nabc-lines: 1;\n%%\n(c4) A<alt>Solo</alt>(g|vi)men(h) (::)\n";
        let mut editor = Editor::default();
        let original = Revision::parse(Format::Gabc, source).unwrap();
        editor.load(original.clone());
        editor
            .edit(0, |score| change_chord(score, 1, "G7(b9)/Bb"))
            .unwrap();
        let revised = editor.revision();
        let gabc = revised.write(Format::Gabc).unwrap();
        assert!(gabc.files[0].contains(r"A<alt>\NotkerCifra{G7(♭9)/B♭} Solo</alt>(g|vi)men(h)"));
        assert!(
            editor
                .edit(0, |score| change_chord(score, 1, "invalid"))
                .is_err()
        );
        assert_eq!(editor.revision().document, revised.document);
        editor.history(false);
        assert_eq!(editor.revision().document, original.document);
        editor.history(true);
        assert_eq!(editor.revision().document, revised.document);
        let project = revised.write(Format::Project).unwrap();
        let imported = Revision::parse(Format::Project, &project.files[0]).unwrap();
        assert_eq!(imported.write(Format::Gabc).unwrap().files, gabc.files);
        editor.edit(0, |score| change_chord(score, 1, "")).unwrap();
        assert!(
            editor.revision().write(Format::Gabc).unwrap().files[0].contains("A<alt>Solo</alt>")
        );
    }

    #[test]
    fn append_syllables_before_final_bar() {
        let mut doc = Format::Gabc.parse("%%\n(c4) A(g) (::)").unwrap();
        let score = doc.scores_mut().next().unwrap();
        change_lyrics(
            score,
            vec![
                LyricChange {
                    append: true,
                    ..change(2, "ve", true)
                },
                LyricChange {
                    append: true,
                    ..change(3, "Ma", false)
                },
            ],
        )
        .unwrap();
        assert_eq!(score.groups[3].notation(), "");
        assert_eq!(score.groups[4].notation(), "::");
        for format in [Format::Gabc, Format::Gly] {
            let output = format.write(&doc).unwrap();
            let saved = format.parse(&output.files[0]).unwrap();
            let groups = &saved.scores().next().unwrap().groups;
            assert_eq!(groups[2].lyric.as_deref(), Some("ve"));
            assert_eq!(groups[2].before, Boundary::Continue);
            assert_eq!(groups[3].lyric.as_deref(), Some("Ma"));
            assert_eq!(groups[3].before, Boundary::Word);
        }
    }

    #[test]
    fn batch_edits_round_trip_without_moving_notes() {
        for (format, source) in [
            (Format::Gabc, "%%\n(c4) Ky(gh)ri(g)e(h)"),
            (Format::Gly, "\\score\n\\m c4 gh g h\n\\l Ky -- ri -- e"),
        ] {
            let mut doc = format.parse(source).unwrap();
            let score = doc.scores_mut().next().unwrap();
            change_lyrics(
                score,
                vec![
                    change(1, "A", false),
                    change(2, "ve", true),
                    change(3, "", false),
                ],
            )
            .unwrap();
            let text = match format {
                Format::Gabc => notker::conversion::to_gabc(score).unwrap().text,
                Format::Gly => notker::conversion::to_gly(score).text,
                Format::Project => unreachable!(),
            };
            let saved = format.parse(&text).unwrap();
            let groups = &saved.scores().next().unwrap().groups;
            assert_eq!(groups[1].lyric.as_deref(), Some("A"));
            assert_eq!(groups[2].lyric.as_deref(), Some("ve"));
            assert_eq!(groups[2].before, Boundary::Continue);
            assert_eq!(groups[3].lyric.as_deref().unwrap_or_default(), "");
            assert_ne!(groups[3].before, Boundary::Continue);
            assert_eq!(groups[1].notation(), "gh");
            assert_eq!(groups[2].notation(), "g");
            assert_eq!(groups[3].notation(), "h");
        }
    }

    #[test]
    fn batch_preserves_nabc_comments_and_line_breaks() {
        let mut doc = Format::Gabc
            .parse("nabc-lines: 1;\n%%\n(c4) Ky(gh|vi|i|ta) % nota\nri(j)")
            .unwrap();
        let score = doc.scores_mut().next().unwrap();
        let original = score.clone();
        change_lyrics(score, vec![change(1, "Ký", false), change(2, "rí", false)]).unwrap();
        assert_eq!(score.groups[1].segments, original.groups[1].segments);
        assert_eq!(score.groups[1].comments, original.groups[1].comments);
        assert_eq!(score.groups[2].before, Boundary::Line);
    }

    #[test]
    fn invalid_change_rejects_the_entire_batch() {
        let mut editor = Editor::default();
        let original = Revision::parse(Format::Gabc, "%%\nKy(gh)ri(g)e(h)").unwrap();
        editor.load(original.clone());
        for invalid in [change(1, "A(h)B", true), change(99, "e", false)] {
            assert!(
                editor
                    .edit(0, |score| change_lyrics(
                        score,
                        vec![change(0, "A", false), invalid]
                    ))
                    .is_err()
            );
            assert_eq!(editor.revision().document, original.document);
        }
    }
}
