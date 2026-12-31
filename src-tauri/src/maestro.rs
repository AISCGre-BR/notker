use crate::editor::{Editor, SharedEditor, View};
use notker::maestro::{self, Draft, Mark};
use serde::Deserialize;
use tauri::State;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Operation {
    Add { marks: Vec<Draft> },
    Update { index: usize, mark: Draft },
    Remove { index: usize },
    Clear,
}

fn apply(editor: &mut Editor, piece: usize, operation: Operation) -> Result<View, String> {
    let revision = editor.revision();
    let score = revision
        .document
        .scores()
        .nth(piece)
        .ok_or("Peça inexistente.")?;
    let mut marks = maestro::marks(score)?;
    match operation {
        Operation::Add { marks: incoming } => {
            if incoming.is_empty() || incoming.len() + marks.len() > 2000 {
                return Err("Quantidade de marcações inválida.".into());
            }
            marks.extend(
                incoming
                    .into_iter()
                    .map(|draft| Mark::new(draft, score))
                    .collect::<Result<Vec<_>, _>>()?,
            );
        }
        Operation::Update { index, mark } => {
            *marks.get_mut(index).ok_or("Marcação inexistente.")? = Mark::new(mark, score)?
        }
        Operation::Remove { index } => {
            if index >= marks.len() {
                return Err("Marcação inexistente.".into());
            }
            marks.remove(index);
        }
        Operation::Clear => marks.clear(),
    }
    let source = maestro::with_marks(&revision.gabc_source(piece)?, &marks)?;
    Ok(editor.replace(revision.with_gabc(piece, &source)?))
}

#[tauri::command]
pub fn maestro_change(
    editor: State<'_, SharedEditor>,
    piece: usize,
    operation: Operation,
) -> Result<View, String> {
    apply(&mut editor.lock().unwrap(), piece, operation)
}

#[cfg(test)]
mod tests {
    use super::*;
    use notker::{
        document::{Format, Revision},
        maestro::Shape,
    };
    fn draft(note: usize, shape: Shape) -> Draft {
        Draft {
            note,
            color: "#bd2525".into(),
            shape,
        }
    }
    #[test]
    fn marks_are_revisions_and_preserve_the_musical_gabc() {
        let text = "name: Teste;\n%%\n(c4) A(gh) B(i) (::)\n";
        let mut editor = Editor::default();
        editor.load(Revision::parse(Format::Gabc, text).unwrap());
        apply(
            &mut editor,
            0,
            Operation::Add {
                marks: vec![
                    draft(0, Shape::Circle),
                    draft(
                        1,
                        Shape::Text {
                            text: "Respire".into(),
                            at: [0, -200],
                        },
                    ),
                    draft(
                        2,
                        Shape::Draw {
                            points: vec![[0, 0], [150, -100]],
                        },
                    ),
                ],
            },
        )
        .unwrap();
        let revision = editor.revision();
        let marked = revision.gabc_source(0).unwrap();
        assert_eq!(maestro::with_marks(&marked, &[]).unwrap(), text);
        let reopened = Revision::parse(Format::Gabc, &marked).unwrap();
        let project = revision.write(Format::Project).unwrap().files.remove(0);
        let project_revision = Revision::parse(Format::Project, &project).unwrap();
        assert_eq!(project_revision.project_file().unwrap().version, 2);
        assert_eq!(project_revision.gabc_source(0).unwrap(), marked);
        assert_eq!(project_revision.maestro_views()[0].len(), 3);
        assert_eq!(reopened.maestro_views()[0].len(), 3);
        assert!(reopened.maestro_views()[0].iter().all(|m| m.active));
        let transposed = reopened
            .with_gabc(0, &marked.replace("A(gh) B(i)", "A(hi) B(j)"))
            .unwrap();
        assert!(transposed.maestro_views()[0].iter().all(|m| m.active));
        let altered = reopened
            .with_gabc(0, &marked.replace("A(gh)", "A(g)"))
            .unwrap();
        assert!(altered.maestro_views()[0].iter().all(|m| !m.active));
        editor.history(false);
        assert!(editor.revision().maestro_views()[0].is_empty());
        editor.history(true);
        assert_eq!(editor.revision().maestro_views()[0].len(), 3);
        apply(&mut editor, 0, Operation::Remove { index: 1 }).unwrap();
        assert_eq!(editor.revision().maestro_views()[0].len(), 2);
        let stable = editor.revision();
        assert!(
            apply(
                &mut editor,
                0,
                Operation::Add {
                    marks: vec![draft(99, Shape::Circle)]
                }
            )
            .is_err()
        );
        assert!(*stable == *editor.revision());
        editor.load(project_revision);
        apply(&mut editor, 0, Operation::Remove { index: 1 }).unwrap();
        assert_eq!(editor.revision().maestro_views()[0].len(), 2);
        assert_eq!(editor.revision().format(), Format::Project);
        assert_eq!(
            maestro::with_marks(&editor.revision().gabc_source(0).unwrap(), &[]).unwrap(),
            text
        );
    }
}
