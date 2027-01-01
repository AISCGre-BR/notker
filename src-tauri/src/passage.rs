//! A área de transferência interna conserva eventos e sílabas sem passar
//! pelo texto GABC. Uma mudança de passagem produz uma única revisão.
use crate::edit::{Edit, edit_group};
use crate::editor::{SharedEditor, View};
use crate::tools::{erase_mark, mark};
use notker::music::*;
use serde::Deserialize;
use std::sync::Mutex;

#[derive(Clone)]
pub struct Clip {
    groups: Vec<Group>,
    inline: bool,
    nabc_lines: usize,
    count: usize,
}

pub type Clipboard = Mutex<Option<Clip>>;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Passage {
    Copy,
    Cut,
    Paste,
    Duplicate,
    Delete,
    Transpose {
        delta: i8,
    },
    /// Forma ou sinal rítmico em todas as notas do trecho.
    Edit {
        edit: Edit,
    },
    /// Marca ou orientação em todas as notas do trecho.
    Mark {
        sign: String,
    },
}

/// Se alguma nota tem o sinal, o comando o tira de todas. Senão, põe em todas.
/// Devolve as notas que mudam.
fn toggled(score: &Score, chosen: &[usize], has: impl Fn(&Note) -> bool) -> Vec<usize> {
    let notes = score.notes().enumerate();
    let marked = notes.filter(|(i, n)| chosen.contains(i) && has(n));
    let marked: Vec<_> = marked.map(|(i, _)| i).collect();
    if marked.is_empty() {
        chosen.to_vec()
    } else {
        marked
    }
}

fn edit_all(score: &mut Score, chosen: &[usize], edit: Edit) -> Result<(), String> {
    let (kind, has): (_, fn(&Mark) -> bool) = match edit {
        Edit::Shape { .. } => {
            return chosen
                .iter()
                .try_for_each(|&i| edit_group(score, i, edit.clone()));
        }
        Edit::Mora => ("mora", |m| matches!(m, Mark::Mora(_))),
        Edit::Horizontal => ("horizontal", |m| matches!(m, Mark::HorizontalEpisema(_))),
        Edit::Vertical => ("vertical", |m| matches!(m, Mark::VerticalEpisema(_))),
        _ => return Err("Este comando vale para uma nota de cada vez.".into()),
    };
    let has = |note: &Note| note.marks.iter().any(has);
    let remove = score
        .notes()
        .enumerate()
        .any(|(i, note)| chosen.contains(&i) && has(note));
    for index in toggled(score, chosen, has) {
        if remove {
            erase_mark(score, index, kind)?;
        } else {
            edit_group(score, index, edit.clone())?;
        }
    }
    Ok(())
}

fn mark_all(score: &mut Score, chosen: &[usize], sign: &str) -> Result<(), String> {
    let special = |digit| move |note: &Note| note.marks.contains(&Mark::Special(digit));
    let oriented = |note: &Note| match note.shape {
        Shape::Inclinatum => true,
        Shape::Oriscus | Shape::OriscusScapus => sign != "2",
        _ => false,
    };
    let changing = match sign {
        ".." => toggled(score, chosen, |note| {
            note.marks
                .iter()
                .filter(|m| matches!(m, Mark::Mora(_)))
                .count()
                == 2
        }),
        "r" => toggled(score, chosen, |note| note.marks.contains(&Mark::Cavum)),
        "r0" => toggled(score, chosen, special(0)),
        "r1" | "r2" | "r3" | "r4" | "r5" => {
            toggled(score, chosen, special(sign.as_bytes()[1] - b'0'))
        }
        // As notas de outra forma não têm orientação e ficam como estão.
        "0" | "1" | "2" | "auto" => {
            let notes = score.notes().enumerate();
            let kept = notes.filter(|(i, n)| chosen.contains(i) && oriented(n));
            kept.map(|(i, _)| i).collect()
        }
        _ => return Err("Este sinal vale para uma nota de cada vez.".into()),
    };
    for (_, note) in score
        .notes_mut()
        .enumerate()
        .filter(|(i, _)| changing.contains(i))
    {
        mark(note, sign)?;
    }
    Ok(())
}

fn count(group: &Group) -> usize {
    group
        .segments
        .iter()
        .flat_map(|s| &s.events)
        .filter_map(Event::note)
        .count()
}

fn copy(score: &Score, first: usize, last: usize) -> Result<Clip, String> {
    if first > last || last >= score.notes().count() {
        return Err("Seleção inválida.".into());
    }
    let mut start = 0;
    let mut groups = vec![];
    let mut partial = false;
    for source in &score.groups {
        let end = start + count(source);
        if start > last {
            break;
        }
        if end > first {
            let mut group = source.clone();
            if first > start || last + 1 < end {
                // Uma parte da sílaba não recebe cópias da letra nem das
                // anotações que pertencem à sílaba inteira.
                partial = true;
                group.comments.clear();
                group.lyric = None;
                let mut index = start;
                let mut notes = vec![];
                for event in source.segments.iter().flat_map(|s| &s.events) {
                    if let Event::Note(note) = event {
                        if (first..=last).contains(&index) {
                            notes.push(Event::Note(note.clone()));
                        }
                        index += 1;
                    } else if index > first
                        && index <= last
                        && matches!(
                            event,
                            Event::Space(_) | Event::Accidental { .. } | Event::Division(_)
                        )
                    {
                        notes.push(event.clone());
                    }
                }
                group.segments = vec![Segment {
                    events: notes,
                    nabc: vec![],
                }];
            }
            groups.push(group);
        }
        start = end;
    }
    Ok(Clip {
        inline: partial && groups.len() == 1,
        groups,
        count: last - first + 1,
        nabc_lines: score.nabc_lines(),
    })
}

fn paste(score: &mut Score, last: usize, clip: &Clip) -> Result<(usize, usize), String> {
    if clip.groups.iter().any(Group::has_nabc) && clip.nabc_lines != score.nabc_lines() {
        return Err("A quantidade de linhas NABC difere entre as peças.".into());
    }
    if clip
        .groups
        .iter()
        .flat_map(|g| &g.segments)
        .flat_map(|s| &s.events)
        .any(|event| match event {
            Event::Note(note) => note.position.step(0, score.staff_lines()).is_none(),
            Event::Clef(clef) => !clef.valid_on_staff(score.staff_lines()),
            _ => false,
        })
    {
        return Err("A passagem não cabe nesta pauta.".into());
    }
    let mut index = 0;
    let mut at = None;
    for (i, group) in score.groups.iter_mut().enumerate() {
        let end = index + count(group);
        if last < end {
            if clip.inline {
                for segment in &mut group.segments {
                    for offset in 0..segment.events.len() {
                        if segment.events[offset].note().is_none() {
                            continue;
                        }
                        if index == last {
                            segment.events.splice(
                                offset + 1..offset + 1,
                                clip.groups[0].segments[0].events.clone(),
                            );
                            return Ok((last + 1, last + clip.count));
                        }
                        index += 1;
                    }
                }
            }
            at = Some(i + 1);
            index = end;
            break;
        }
        index = end;
    }
    let at = match at {
        Some(i) => i,
        None if index == 0 => score
            .groups
            .iter()
            .position(|g| {
                g.segments
                    .iter()
                    .flat_map(|s| &s.events)
                    .any(|e| matches!(e, Event::Division(_)))
            })
            .unwrap_or(score.groups.len()),
        _ => return Err("Destino de colagem inválido.".into()),
    };
    score.groups.splice(at..at, clip.groups.clone());
    Ok((index, index + clip.count - 1))
}

/// Muda um conjunto de notas, que não precisam ser vizinhas.
fn change_notes(score: &mut Score, chosen: &[usize], action: Passage) -> Result<(), String> {
    let total = score.notes().count();
    if chosen.is_empty() || chosen.iter().any(|&i| i >= total) {
        return Err("Seleção inválida.".into());
    }
    match action {
        Passage::Transpose { delta } => {
            let lines = score.staff_lines();
            let notes = score.notes_mut().enumerate();
            for (_, note) in notes.filter(|(i, _)| chosen.contains(i)) {
                note.position = note
                    .position
                    .step(delta, lines)
                    .ok_or("A transposição ultrapassa os limites da pauta.")?;
            }
            Ok(())
        }
        Passage::Edit { edit } => edit_all(score, chosen, edit),
        Passage::Mark { sign } => mark_all(score, chosen, &sign),
        _ => Err("Este comando precisa de notas seguidas.".into()),
    }
}

/// Tira as notas. A sílaba fica, com a letra e os outros sinais.
pub(crate) fn remove_notes(score: &mut Score, chosen: &[usize]) {
    let mut index = 0;
    for group in &mut score.groups {
        for segment in &mut group.segments {
            segment.events.retain(|event| {
                if event.note().is_none() {
                    return true;
                }
                index += 1;
                !chosen.contains(&(index - 1))
            });
        }
    }
}

fn change(
    score: &mut Score,
    first: usize,
    last: usize,
    action: Passage,
    clipboard: &mut Option<Clip>,
) -> Result<(usize, usize), String> {
    if matches!(action, Passage::Paste) {
        return paste(
            score,
            last,
            clipboard.as_ref().ok_or("Copie uma passagem primeiro.")?,
        );
    }
    if first > last || last >= score.notes().count() {
        return Err("Seleção inválida.".into());
    }
    match action {
        Passage::Copy => *clipboard = Some(copy(score, first, last)?),
        Passage::Duplicate => return paste(score, last, &copy(score, first, last)?),
        Passage::Cut | Passage::Delete => {
            if matches!(action, Passage::Cut) {
                *clipboard = Some(copy(score, first, last)?);
            }
            remove_notes(score, &(first..=last).collect::<Vec<_>>());
            return Ok((first, first));
        }
        Passage::Paste => unreachable!(),
        action => change_notes(score, &(first..=last).collect::<Vec<_>>(), action)?,
    }
    Ok((first, last))
}

#[tauri::command]
pub fn edit_passage(
    editor: tauri::State<'_, SharedEditor>,
    clipboard: tauri::State<'_, Clipboard>,
    piece: usize,
    first: usize,
    last: usize,
    // Notas avulsas, quando a seleção não é um trecho seguido.
    notes: Option<Vec<usize>>,
    action: Passage,
) -> Result<(View, usize, usize), String> {
    let mut selection = (first, last);
    let view = editor.lock().unwrap().edit(piece, |score| {
        if let Some(chosen) = notes {
            return change_notes(score, &chosen, action);
        }
        selection = change(score, first, last, action, &mut clipboard.lock().unwrap())?;
        Ok(())
    })?;
    Ok((view, selection.0, selection.1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::Editor;
    use notker::document::{Format, Revision};

    #[test]
    fn whole_syllables_copy_their_alignment_and_annotations() {
        let mut doc = Format::Gabc
            .parse("nabc-lines: 1;\n%%\n(c4) Ky(gh|vi) % respirar\nri(i.|ta)e(j) (::)")
            .unwrap();
        let score = doc.scores_mut().next().unwrap();
        let original = score.clone();
        let mut clipboard = None;
        change(score, 0, 2, Passage::Copy, &mut clipboard).unwrap();
        assert_eq!(*score, original);
        assert_eq!(
            change(score, 3, 3, Passage::Paste, &mut clipboard).unwrap(),
            (4, 6)
        );
        assert_eq!(score.groups[4..6], original.groups[1..3]);
        assert_eq!(score.groups[6].notation(), "::");
        let text = Format::Gabc.write(&doc).unwrap().files.remove(0);
        let saved = Format::Gabc.parse(&text).unwrap();
        let selected = saved.scores().next().unwrap();
        assert_eq!(selected.groups[4].notation(), "gh|vi");
        assert_eq!(selected.groups[4].comments[0].text.trim(), "respirar");
        assert_eq!(selected.groups[5].notation(), "i.|ta");
    }
    #[test]
    fn partial_copy_is_inserted_at_note_and_delete_preserves_text() {
        let mut doc = Format::Gabc.parse("%%\n(c4) Ky(gh_i)ri(jk)").unwrap();
        let s = doc.scores_mut().next().unwrap();
        let mut clipboard = None;
        change(s, 1, 2, Passage::Cut, &mut clipboard).unwrap();
        assert_eq!(s.groups[1].notation(), "g");
        assert_eq!(
            change(s, 1, 1, Passage::Paste, &mut clipboard).unwrap(),
            (2, 3)
        );
        assert_eq!(s.groups[2].notation(), "jh_ik");
        assert_eq!(
            change(s, 1, 4, Passage::Duplicate, &mut clipboard).unwrap(),
            (5, 8)
        );
        change(s, 1, 4, Passage::Delete, &mut clipboard).unwrap();
        assert_eq!(s.groups[2].lyric.as_deref(), Some("ri"));
        assert_eq!(s.groups[2].notation(), "");
        assert_eq!(s.groups[3].notation(), "jh_ik");
    }
    #[test]
    fn signs_leave_every_note_before_they_reach_every_note() {
        let mut doc = Format::Gabc
            .parse("%%\n(c4) Ky(g_[oh:h]h)ri(ij_)e(k) (::)")
            .unwrap();
        let s = doc.scores_mut().next().unwrap();
        let mut run = |action: serde_json::Value| {
            let action = serde_json::from_value(action).unwrap();
            assert_eq!(change(s, 0, 3, action, &mut None).unwrap(), (0, 3));
            s.groups[1..4]
                .iter()
                .map(|g| g.notation())
                .collect::<Vec<_>>()
        };
        let edit = |kind: &str| serde_json::json!({"type": "edit", "edit": {"type": kind}});
        let mark = |sign: &str| serde_json::json!({"type": "mark", "sign": sign});
        assert_eq!(run(edit("horizontal")), ["gh", "ij", "k"]);
        assert_eq!(run(edit("horizontal")), ["g_h_", "i_j_", "k"]);
        assert_eq!(run(edit("horizontal")), ["gh", "ij", "k"]);
        assert_eq!(run(mark("r1")), ["gr1hr1", "ir1jr1", "k"]);
        assert_eq!(run(mark("r1")), ["gh", "ij", "k"]);
        let shape = serde_json::json!({
            "type": "edit", "edit": {"type": "shape", "value": {"shape": "inclinatum"}}
        });
        assert_eq!(run(shape), ["GH", "IJ", "k"]);
        assert_eq!(run(mark("2")), ["G2H2", "I2J2", "k"]);
        assert!(
            change(
                s,
                0,
                1,
                serde_json::from_value(edit("insert")).unwrap(),
                &mut None
            )
            .is_err()
        );
    }
    #[test]
    fn scattered_notes_change_without_their_neighbours() {
        let mut doc = Format::Gabc.parse("%%\n(c4) Ky(g_h)ri(ij)").unwrap();
        let s = doc.scores_mut().next().unwrap();
        let action = |value| serde_json::from_value(value).unwrap();
        let episema = serde_json::json!({"type": "edit", "edit": {"type": "horizontal"}});
        let notation = |s: &Score| [s.groups[1].notation(), s.groups[2].notation()];
        change_notes(s, &[0, 3], action(episema.clone())).unwrap();
        assert_eq!(notation(s), ["gh", "ij"]);
        change_notes(s, &[0, 3], action(episema)).unwrap();
        assert_eq!(notation(s), ["g_h", "ij_"]);
        change_notes(s, &[1, 3], Passage::Transpose { delta: 1 }).unwrap();
        assert_eq!(notation(s), ["g_i", "ik_"]);
        assert!(change_notes(s, &[0, 9], Passage::Transpose { delta: 1 }).is_err());
        assert!(change_notes(s, &[0, 2], Passage::Copy).is_err());
    }
    #[test]
    fn range_checks_are_atomic_and_piece_scoped() {
        let mut editor = Editor::default();
        let rev = Revision::parse(
            Format::Gly,
            "\\score\n\\m c4 gh ::\n\\score\n\\m c4 gh_ m ::",
        )
        .unwrap();
        editor.load(rev.clone());
        let mut shift = |first, last| {
            editor.edit(1, |s| {
                change(s, first, last, Passage::Transpose { delta: 1 }, &mut None).map(|_| ())
            })
        };
        assert!(shift(0, 2).is_err());
        assert!(shift(1, 8).is_err());
        shift(0, 1).unwrap();
        let result = editor.revision();
        let pieces: Vec<_> = result.document.scores().collect();
        assert_eq!(pieces[0].groups[1].notation(), "gh");
        assert_eq!(pieces[1].groups[1].notation(), "hi_");
        assert_eq!(pieces[1].groups[2].notation(), "m");
        editor.history(false);
        assert!(*editor.revision() == rev);
        editor.history(true);
        assert!(editor.revision() == result);
    }
    #[test]
    fn cannot_paste_nabc_into_incompatible_piece() {
        let source = Format::Gabc
            .parse("nabc-lines: 1;\n%%\n(c4) A(gh|vi)")
            .unwrap();
        let clip = copy(source.scores().next().unwrap(), 0, 1).unwrap();
        assert!(paste(&mut Score::default(), 0, &clip).is_err());
    }
}
