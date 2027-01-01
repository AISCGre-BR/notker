//! Operações musicais independentes da sintaxe de entrada e saída.
use crate::editor::{SharedEditor, View};
use notker::document::Revision;
use notker::music::*;
use notker_render::{Column, Page};
use serde::Deserialize;
use tauri::Manager;

#[derive(Deserialize)]
#[serde(remote = "Shape", rename_all = "lowercase")]
enum SimpleShape {
    Punctum,
    Virga,
    Inclinatum,
    Quilisma,
    Oriscus,
    Stropha,
    ReversedVirga,
    OriscusScapus,
    Quadratum,
    QuilismaQuadratum,
    LineaPunctum,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase", tag = "type", content = "value")]
pub enum Edit {
    Step(i8),
    Insert,
    Remove,
    Shape {
        #[serde(with = "SimpleShape")]
        shape: Shape,
    },
    Pes,
    Clivis,
    Torculus,
    Porrectus,
    Scandicus,
    Climacus,
    Mora,
    Horizontal,
    Vertical,
    Minima,
    Minor,
    Maior,
    Finalis,
}

fn toggle(marks: &mut Vec<Mark>, mark: Mark) {
    let kind = std::mem::discriminant(&mark);
    if marks.iter().any(|m| std::mem::discriminant(m) == kind) {
        marks.retain(|m| std::mem::discriminant(m) != kind);
    } else {
        marks.push(mark);
    }
}

pub(crate) fn apply(
    events: &mut Vec<Event>,
    index: usize,
    edit: Edit,
    lines: u8,
) -> Result<(), String> {
    let Event::Note(note) = &mut events[index] else {
        return Err("Selecione uma nota na partitura.".into());
    };
    let position = note.position;
    let step = |delta| {
        position
            .step(delta, lines)
            .ok_or("A nota ultrapassa os limites da pauta.")
    };
    let mut following = Vec::new();
    let mut add_note = |offset, shape| -> Result<(), String> {
        following.push(Event::Note(Note {
            position: step(offset)?,
            shape,
            capital: false,
            onset: Onset::Normal,
            marks: vec![],
        }));
        Ok(())
    };
    match edit {
        Edit::Step(delta) => note.position = step(delta)?,
        Edit::Remove => {
            events.remove(index);
            return Ok(());
        }
        Edit::Shape { shape } => {
            note.shape = shape;
            note.capital = false;
        }
        Edit::Mora => toggle(&mut note.marks, Mark::Mora(Placement::Auto)),
        Edit::Horizontal => toggle(&mut note.marks, Mark::HorizontalEpisema(String::new())),
        Edit::Vertical => toggle(&mut note.marks, Mark::VerticalEpisema(Placement::Auto)),
        Edit::Minima => following.push(Event::Division(Division::Minima)),
        Edit::Minor => following.push(Event::Division(Division::Minor)),
        Edit::Maior => following.push(Event::Division(Division::Maior)),
        Edit::Finalis => following.push(Event::Division(Division::Finalis)),
        Edit::Insert => add_note(0, Shape::Punctum)?,
        Edit::Climacus => {
            note.shape = Shape::Virga;
            note.capital = false;
            add_note(-1, Shape::Inclinatum)?;
            add_note(-2, Shape::Inclinatum)?;
        }
        // As alturas restantes são relativas à nota selecionada.
        neume => {
            let offsets: &[i8] = match neume {
                Edit::Pes => &[2],
                Edit::Clivis => &[-2],
                Edit::Torculus => &[2, 0],
                Edit::Porrectus => &[-2, 0],
                Edit::Scandicus => &[1, 3],
                _ => return Err("Neuma não reconhecido.".into()),
            };
            note.shape = Shape::Punctum;
            note.capital = false;
            for &offset in offsets {
                add_note(offset, Shape::Punctum)?;
            }
        }
    }
    // As orientações só têm grafia válida após um oriscus ou inclinatum.
    if !matches!(
        note.shape,
        Shape::Inclinatum | Shape::Oriscus | Shape::OriscusScapus
    ) {
        note.marks.retain(|m| !matches!(m, Mark::Orientation(_)));
    } else if note.shape != Shape::Inclinatum {
        note.marks.retain(|m| !matches!(m, Mark::Orientation(2)));
    }
    events.splice(index + 1..index + 1, following);
    Ok(())
}

pub(crate) fn edit_group(score: &mut Score, mut index: usize, edit: Edit) -> Result<(), String> {
    let lines = score.staff_lines();
    for group in &mut score.groups {
        for segment in &mut group.segments {
            for i in 0..segment.events.len() {
                if segment.events[i].note().is_none() {
                    continue;
                }
                if index == 0 {
                    return apply(&mut segment.events, i, edit, lines);
                }
                index -= 1;
            }
        }
    }
    Err("Selecione uma nota na partitura.".into())
}

// A orientação de um glifo pode depender de outra sílaba. Calcule com a
// peça inteira, mas envie apenas a coluna que o usuário está arrastando.
fn projected_step(
    revision: &Revision,
    piece: usize,
    group: usize,
    index: usize,
    delta: i8,
) -> Result<Column, String> {
    let mut score = revision
        .document
        .scores()
        .nth(piece)
        .ok_or("Peça inexistente.")?
        .clone();
    edit_group(&mut score, index, Edit::Step(delta))?;
    Page::from(&score)
        .groups
        .into_iter()
        .nth(group)
        .ok_or_else(|| "Grupo inexistente.".into())
}

#[tauri::command]
pub async fn preview_step(
    editor: tauri::State<'_, SharedEditor>,
    piece: usize,
    group: usize,
    index: usize,
    delta: i8,
) -> Result<Column, String> {
    let revision = editor.lock().unwrap().revision();
    tauri::async_runtime::spawn_blocking(move || projected_step(&revision, piece, group, index, delta))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn edit_note(
    app: tauri::AppHandle,
    piece: usize,
    index: usize,
    edit: Edit,
    base_revision: Option<u64>,
) -> Result<View, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let editor = app.state::<SharedEditor>();
        let pending = editor.lock().unwrap()
            .prepare_note_edit(piece, base_revision, |score| edit_group(score, index, edit))?;
        // O guard já foi liberado; a projeção usa apenas revisões imutáveis.
        Ok(pending.finish())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(Deserialize)]
pub struct Insertion {
    group: usize,
    /// Índice da nota na peça. Uma sílaba vazia não tem âncora.
    anchor: Option<usize>,
    after: bool,
    position: char,
    #[serde(with = "SimpleShape")]
    shape: Shape,
    /// Ordem da barra entre os sinais do grupo. Substitui a nota como referência.
    #[serde(default)]
    bar: Option<usize>,
}

fn insert(score: &mut Score, slot: Insertion) -> Result<usize, String> {
    let position = StaffPosition::from_letter(slot.position)
        .and_then(|p| p.step(0, score.staff_lines()))
        .ok_or("A nota ultrapassa os limites da pauta.")?;
    let event = Event::Note(Note {
        position,
        shape: slot.shape,
        capital: false,
        onset: Onset::Normal,
        marks: vec![],
    });
    if slot.group == score.groups.len() && slot.anchor.is_none() {
        score.groups.push(Group {
            comments: vec![],
            line: score.groups.last().map_or(1, |g| g.line),
            before: Boundary::Word,
            lyric: None,
            segments: vec![],
        });
    }
    if let Some(bar) = slot.bar {
        return insert_beside(score, slot.group, bar, slot.after, event);
    }
    let mut index = 0;
    for (i, group) in score.groups.iter_mut().enumerate() {
        let first = index;
        for segment in &mut group.segments {
            for offset in 0..segment.events.len() {
                if segment.events[offset].note().is_none() {
                    continue;
                }
                // Usar o lado da nota preserva espaços, diretivas e segmentos NABC.
                if i == slot.group && slot.anchor == Some(index) {
                    let side = usize::from(slot.after);
                    let mut insertion = offset + side;
                    if slot.after {
                        while matches!(segment.events.get(insertion), Some(Event::Directive(t))
                            if t.starts_with("[cs:") || t.starts_with("[cn:") || t.starts_with("[oll:") ||
                               t.starts_with("[ull:") || t.starts_with("[ob:") || t.starts_with("[ocb:") || t.starts_with("[ocba:"))
                        {
                            insertion += 1;
                        }
                    }
                    segment.events.insert(insertion, event);
                    return Ok(index + side);
                }
                index += 1;
            }
        }
        if i == slot.group {
            if slot.anchor.is_some() || first != index {
                break;
            }
            if group.segments.is_empty() {
                group.segments.push(Segment::default());
            }
            let events = &mut group.segments[0].events;
            let offset = events
                .iter()
                .position(|e| matches!(e, Event::Division(_) | Event::Break { .. }))
                .unwrap_or(events.len());
            events.insert(offset, event);
            return Ok(index);
        }
    }
    Err("Posição de inserção inválida.".into())
}

fn insert_beside(
    score: &mut Score,
    group: usize,
    mut bar: usize,
    after: bool,
    event: Event,
) -> Result<usize, String> {
    let mut index = 0;
    for (i, g) in score.groups.iter_mut().enumerate() {
        for segment in &mut g.segments {
            for offset in 0..segment.events.len() {
                let current = &segment.events[offset];
                if current.note().is_some() {
                    index += 1;
                } else if i == group && crate::tools::control(current) {
                    if bar == 0 {
                        segment.events.insert(offset + usize::from(after), event);
                        return Ok(index);
                    }
                    bar -= 1;
                }
            }
        }
    }
    Err("A barra não está mais nesta posição.".into())
}

#[tauri::command]
pub fn insert_note(
    editor: tauri::State<'_, SharedEditor>,
    piece: usize,
    slot: Insertion,
) -> Result<(View, usize), String> {
    let mut index = 0;
    let view = editor.lock().unwrap().edit(piece, |score| {
        index = insert(score, slot)?;
        Ok(())
    })?;
    Ok((view, index))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::Editor;
    use notker::document::Format;

    #[test]
    fn drag_previews_regroup_without_editing_the_revision() {
        let mut editor = Editor::default();
        let original =
            Revision::parse(Format::Gabc, "nabc-lines: 1;\n%%\n(c4) stel(g_h_g|vi)la(j)").unwrap();
        editor.load(original.clone());
        let revision = editor.revision();
        let preview = |delta| {
            serde_json::to_value(projected_step(&revision, 0, 1, 1, delta).unwrap()).unwrap()
        };
        assert_eq!(preview(-2)["symbols"][0]["glyph"]["kind"], "Porrectus");
        let up = preview(1);
        assert_eq!(up["symbols"][0]["glyph"]["kind"], "Torculus");
        assert_eq!(up["symbols"][1]["position"], "i");
        assert_eq!(up["symbols"][1]["pitch"], "Si");
        assert!(projected_step(&revision, 0, 1, 1, 6).is_err());
        assert!(*editor.revision() == original);
        let view = editor.edit(0, |s| edit_group(s, 1, Edit::Step(1))).unwrap();
        assert_eq!(
            serde_json::to_value(view).unwrap()["pages"][0]["groups"][1],
            up
        );
        let edited = editor.revision();
        let score = edited.document.scores().next().unwrap();
        assert_eq!(score.groups[1].notation(), "g_i_g|vi");
        assert_eq!(score.groups[2].notation(), "j");
    }

    #[test]
    fn insert_inside_a_neume_keeps_lyrics_marks_and_nabc() {
        let mut doc = Format::Gabc
            .parse("nabc-lines: 1;\n%%\n(c4) Ky(g_h|vi|i.|ta)ri(j)")
            .unwrap();
        let score = doc.scores_mut().next().unwrap();
        let slot = |anchor, after| Insertion {
            group: 1,
            anchor: Some(anchor),
            after,
            position: 'f',
            shape: Shape::Virga,
            bar: None,
        };
        assert_eq!(insert(score, slot(0, true)).unwrap(), 1);
        assert_eq!(score.groups[1].notation(), "g_fvh|vi|i.|ta");
        assert_eq!(insert(score, slot(3, false)).unwrap(), 3);
        assert_eq!(score.groups[1].notation(), "g_fvh|vi|fvi.|ta");
        assert_eq!(score.groups[2].lyric.as_deref(), Some("ri"));
        assert_eq!(score.groups[2].notation(), "j");
        let before = score.clone();
        assert!(insert(score, slot(5, true)).is_err());
        assert_eq!(*score, before);
    }

    #[test]
    fn insert_on_either_side_of_an_internal_bar() {
        let score = |bar, after| {
            let mut doc = Format::Gabc.parse("%%\n(c4) A(g) Ky(g,h;i)").unwrap();
            let score = doc.scores_mut().next().unwrap();
            let slot: Insertion = serde_json::from_value(serde_json::json!({
                "group": 2, "anchor": null, "after": after, "position": "f",
                "shape": "punctum", "bar": bar
            }))
            .unwrap();
            insert(score, slot).map(|index| (index, score.groups[2].notation()))
        };
        assert_eq!(score(0, false).unwrap(), (2, "gf,h;i".into()));
        assert_eq!(score(0, true).unwrap(), (2, "g,fh;i".into()));
        assert_eq!(score(1, true).unwrap(), (3, "g,h;fi".into()));
        assert!(score(2, true).is_err());
    }

    #[test]
    fn insert_first_and_last_notes_and_validate_staff_range() {
        let mut score = Score::default();
        let slot: Insertion = serde_json::from_str(
            r#"{"group":0,"anchor":null,"after":false,"position":"p","shape":"oriscus"}"#,
        )
        .unwrap();
        assert!(insert(&mut score, slot).is_err());
        assert!(score.groups.is_empty());
        let slot = Insertion {
            group: 0,
            anchor: None,
            after: false,
            position: 'm',
            shape: Shape::Oriscus,
            bar: None,
        };
        assert_eq!(insert(&mut score, slot).unwrap(), 0);
        for (anchor, after, index) in [(0, false, 0), (1, true, 2)] {
            let slot = Insertion {
                group: 0,
                anchor: Some(anchor),
                after,
                position: 'a',
                shape: Shape::Punctum,
                bar: None,
            };
            assert_eq!(insert(&mut score, slot).unwrap(), index);
        }
        assert_eq!(score.groups[0].notation(), "amoa");
    }

    #[test]
    fn insert_into_empty_syllable_before_bar_then_change_shape() {
        let mut doc = Format::Gabc.parse("%%\n(c4) A(g) B(::)").unwrap();
        let score = doc.scores_mut().next().unwrap();
        let slot: Insertion = serde_json::from_str(
            r#"{"group":2,"anchor":null,"after":false,"position":"i","shape":"quilisma"}"#,
        )
        .unwrap();
        assert_eq!(insert(score, slot).unwrap(), 1);
        assert_eq!(score.groups[2].notation(), "iw::");
        let change =
            serde_json::from_str(r#"{"type":"shape","value":{"shape":"inclinatum"}}"#).unwrap();
        edit_group(score, 1, change).unwrap();
        assert_eq!(score.groups[2].notation(), "I::");
    }

    #[test]
    fn new_score_lyrics_insert_shape_save_and_reopen() {
        let mut editor = Editor::default();
        let blank = "name: Sem título;\n%%\n(c4) A(g) (::)\n";
        let lyrics = "name: Sem título;\n%%\n(c4) Ky(g)ri(g)e(g) (::)\n";
        let expected = "name: Sem título;\n%%\n(c4) Ky(gvh)ri(g)e(g) (::)\n";
        editor.load(Revision::parse(Format::Gabc, blank).unwrap());
        let next = editor.revision().with_gabc(0, lyrics).unwrap();
        editor.replace(next);
        let slot: Insertion = serde_json::from_str(
            r#"{"group":1,"anchor":0,"after":true,"position":"h","shape":"punctum"}"#,
        )
        .unwrap();
        editor.edit(0, |score| {
            assert_eq!(insert(score, slot)?, 1);
            Ok(())
        }).unwrap();
        editor.edit(0, |score| edit_group(score, 0, Edit::Shape { shape: Shape::Virga })).unwrap();
        let written = editor.revision();
        let text = written.write(Format::Gabc).unwrap().files.remove(0);
        let reopened = Revision::parse(Format::Gabc, &text).unwrap();
        assert_eq!(
            crate::editor::normalize(reopened.document),
            crate::editor::normalize(Revision::parse(Format::Gabc, expected).unwrap().document)
        );
        let path = std::env::temp_dir().join(format!("notker-criacao-{}.gabc", std::process::id()));
        notker::save(&path, &text).unwrap();
        let reopened = Revision::parse(Format::Gabc, &std::fs::read_to_string(&path).unwrap()).unwrap();
        std::fs::remove_file(path).unwrap();
        editor.mark_saved(written.clone());
        assert_eq!(serde_json::to_value(editor.history(false)).unwrap()["dirty"], true);
        assert_eq!(serde_json::to_value(editor.history(true)).unwrap()["dirty"], false);
        assert_eq!(crate::editor::normalize(reopened.document), crate::editor::normalize(written.document.clone()));
    }

    #[test]
    fn pitch_change_preserves_nabc_segments() {
        let mut doc = Format::Gabc
            .parse("nabc-lines: 1;\n%%\n(c4) Ky(gh|vi|i|ta)ri(j)")
            .unwrap();
        let score = doc.scores_mut().next().unwrap();
        edit_group(score, 2, Edit::Step(1)).unwrap();
        assert_eq!(score.groups[1].notation(), "gh|vi|j|ta");
    }

    #[test]
    fn edit_only_the_selected_piece() {
        let mut editor = Editor::default();
        editor.load(
            Revision::parse(Format::Gly, "\\score\n\\m c4 gh ::\n\\score\n\\m c4 gh ::").unwrap(),
        );
        editor.edit(1, |s| edit_group(s, 0, Edit::Mora)).unwrap();
        let groups: Vec<_> = editor
            .revision()
            .document
            .scores()
            .map(|s| s.groups[1].notation())
            .collect();
        assert_eq!(groups, ["gh", "g.h"]);
    }

    #[test]
    fn deleting_a_note_does_not_move_its_lyric() {
        let mut doc = Format::Gly
            .parse("\\score\n\\m c4 g; h\n\\l A B\n")
            .unwrap();
        let score = doc.scores_mut().next().unwrap();
        edit_group(score, 0, Edit::Remove).unwrap();
        assert_eq!(score.groups[1].lyric.as_deref(), Some("A"));
        assert_eq!(score.groups[2].lyric.as_deref(), Some("B"));
        let text = notker::conversion::to_gly(score).text;
        let saved = Format::Gly.parse(&text).unwrap();
        assert_eq!(
            saved.scores().next().unwrap().groups[1].lyric.as_deref(),
            Some("A")
        );
    }

    #[test]
    fn neume_respects_staff_limits() {
        let mut doc = Format::Gabc.parse("%%\n(c4) A(h) B(a)").unwrap();
        let score = doc.scores_mut().next().unwrap();
        edit_group(score, 0, Edit::Torculus).unwrap();
        assert_eq!(score.groups[1].notation(), "hjh");
        assert!(edit_group(score, 3, Edit::Clivis).is_err());
    }
}
