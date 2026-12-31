use crate::editor::{SharedEditor, View};
use notker::document::{Format, ProjectFile, ProjectGroup, Revision};
use serde::Deserialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Operation {
    Convert,
    AddGroup {
        name: String,
    },
    RenameGroup {
        group: usize,
        name: String,
    },
    DuplicateGroup {
        group: usize,
    },
    RemoveGroup {
        group: usize,
    },
    AddChant {
        group: usize,
    },
    RenameChant {
        group: usize,
        index: usize,
        name: String,
    },
    Duplicate {
        group: usize,
        index: usize,
    },
    Remove {
        group: usize,
        index: usize,
    },
    Move {
        group: usize,
        index: usize,
        target: usize,
        position: usize,
    },
    MoveGroup {
        group: usize,
        target: usize,
    },
}
fn named(name: String) -> Result<String, String> {
    if name.trim().is_empty() || name.contains(['\n', '\r', ';']) {
        return Err("Nome vazio ou inválido.".into());
    }
    Ok(name.trim().to_owned())
}
fn apply(project: &mut ProjectFile, op: Operation) -> Result<(), String> {
    let groups = &mut project.groups;
    let invalid = || "Grupo ou canto inexistente.".to_string();
    match op {
        Operation::Convert => {}
        Operation::AddGroup { name } => groups.push(ProjectGroup::new(named(name)?, vec![])),
        Operation::RenameGroup { group, name } => {
            groups.get_mut(group).ok_or_else(invalid)?.name = named(name)?
        }
        Operation::DuplicateGroup { group } => {
            let copy = groups.get(group).ok_or_else(invalid)?.clone();
            groups.insert(group + 1, copy);
        }
        Operation::RemoveGroup { group } => {
            if !groups.get(group).ok_or_else(invalid)?.chants.is_empty() {
                return Err("Remova ou mova os cantos primeiro.".into());
            }
            groups.remove(group);
        }
        Operation::AddChant { group } => groups
            .get_mut(group)
            .ok_or_else(invalid)?
            .chants
            .push("name: Sem título;\n%%\n(c4) A(g) (::)\n".into()),
        Operation::RenameChant { group, index, name } => {
            if name.contains('%') {
                return Err("Use um nome sem comentários GABC.".into());
            }
            let chant = groups
                .get_mut(group)
                .and_then(|g| g.chants.get_mut(index))
                .ok_or_else(invalid)?;
            *chant = notker::gabc::update_headers(chant, &[("name".into(), named(name)?)])
                .map_err(|e| e.to_string())?;
        }
        Operation::Duplicate { group, index } => {
            let group = groups.get_mut(group).ok_or_else(invalid)?;
            let chant = group.chants.get(index).ok_or_else(invalid)?.clone();
            group.chants.insert(index + 1, chant);
        }
        Operation::Remove { group, index } => {
            let group = groups.get_mut(group).ok_or_else(invalid)?;
            if index >= group.chants.len() {
                return Err(invalid());
            }
            group.chants.remove(index);
        }
        Operation::Move {
            group,
            index,
            target,
            position,
        } => {
            if index >= groups.get(group).ok_or_else(invalid)?.chants.len()
                || position > groups.get(target).ok_or_else(invalid)?.chants.len()
            {
                return Err(invalid());
            }
            let chant = groups[group].chants.remove(index);
            let position = if group == target && position > index {
                position - 1
            } else {
                position
            };
            groups[target].chants.insert(position, chant);
        }
        Operation::MoveGroup { group, target } => {
            if group >= groups.len() || target >= groups.len() {
                return Err(invalid());
            }
            let value = groups.remove(group);
            groups.insert(target, value);
        }
    }
    if groups.iter().all(|g| g.chants.is_empty()) {
        return Err("O projeto precisa ter pelo menos um canto.".into());
    }
    Ok(())
}

#[tauri::command]
pub fn project_change(
    editor: State<'_, SharedEditor>,
    operation: Operation,
) -> Result<View, String> {
    let mut editor = editor.lock().unwrap();
    let mut project = editor.revision().project_file()?;
    apply(&mut project, operation)?;
    Ok(editor.replace(Revision::parse(Format::Project, &project.write()?)?))
}
#[tauri::command]
pub async fn project_import(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
    group: usize,
) -> Result<Option<View>, String> {
    let before = editor.lock().unwrap().revision();
    let Some(paths) = app
        .dialog()
        .file()
        .add_filter("GABC", &["gabc", "nabc"])
        .blocking_pick_files()
    else {
        return Ok(None);
    };
    let mut chants = vec![];
    for file in paths {
        let path = file.into_path().map_err(|e| e.to_string())?;
        let (source, _) = crate::files::decode(std::fs::read(path).map_err(|e| e.to_string())?)?;
        Revision::parse(Format::Gabc, &source)?;
        chants.push(source);
    }
    crate::files::import_chants(&app, &mut chants)?;
    let mut editor = editor.lock().unwrap();
    if !std::sync::Arc::ptr_eq(&before, &editor.revision()) {
        return Err("O projeto mudou durante a importação.".into());
    }
    let mut project = before.project_file()?;
    project
        .groups
        .get_mut(group)
        .ok_or("Grupo inexistente.")?
        .chants
        .extend(chants);
    Ok(Some(editor.replace(Revision::parse(
        Format::Project,
        &project.write()?,
    )?)))
}

#[tauri::command]
pub async fn neume_file(app: AppHandle, data: Option<String>) -> Result<Option<String>, String> {
    let dialog = app.dialog().file().add_filter("JSON", &["json"]);
    let file = if data.is_some() {
        dialog.set_file_name("neumas.json").blocking_save_file()
    } else {
        dialog.blocking_pick_file()
    };
    let Some(file) = file else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    if let Some(text) = data {
        let path = if path.extension().is_none() {
            path.with_extension("json")
        } else {
            path
        };
        notker::save(&path, &text).map_err(|e| e.to_string())?;
        Ok(Some(String::new()))
    } else {
        if path.metadata().map_err(|e| e.to_string())?.len() > 4 * 1024 * 1024 {
            return Err("O catálogo ultrapassa 4 MB.".into());
        }
        std::fs::read_to_string(path)
            .map(Some)
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chant_order_history_source_and_export() {
        let original = "name: Test;\n%%\n(c4) A(h) (::)\n";
        let mut project = Revision::parse(Format::Gabc, original)
            .unwrap()
            .project_file()
            .unwrap();
        apply(&mut project, Operation::Duplicate { group: 0, index: 0 }).unwrap();
        apply(
            &mut project,
            Operation::AddGroup {
                name: "Kyriale".into(),
            },
        )
        .unwrap();
        apply(
            &mut project,
            Operation::Move {
                group: 0,
                index: 1,
                target: 1,
                position: 0,
            },
        )
        .unwrap();
        apply(
            &mut project,
            Operation::RenameChant {
                group: 1,
                index: 0,
                name: "B".into(),
            },
        )
        .unwrap();
        let first = Revision::parse(Format::Project, &project.write().unwrap()).unwrap();
        let updated = first.with_gabc(1, "name: B;\n%%\n(c4) B(e.) (::)").unwrap();
        let mut editor = crate::editor::Editor::default();
        editor.load(first.clone());
        editor.replace(updated.clone());
        editor.history(false);
        assert!(*editor.revision() == first);
        editor.history(true);
        let saved = editor.revision().write(Format::Project).unwrap();
        assert_eq!(saved.files.len(), 1);
        let reopened = Revision::parse(Format::Project, &saved.files[0]).unwrap();
        let exported = reopened.write(Format::Gabc).unwrap();
        assert_eq!(exported.files.len(), 2);
        assert_eq!(exported.files[0], original);
        assert!(exported.files[1].contains("B(e.)"));
        assert_eq!(reopened.project_groups().unwrap()[1], ("Kyriale".into(), 1));
    }
    #[test]
    fn maestro_marks_follow_a_chant_when_duplicated_moved_or_deleted() {
        use notker::maestro::{Draft, Mark, Shape};
        let r = Revision::parse(Format::Gabc, "%%\n(c4) A(g)").unwrap();
        let mut p = r.project_file().unwrap();
        let mark = Mark::new(
            Draft {
                note: 0,
                color: "#bd2525".into(),
                shape: Shape::Circle,
            },
            r.document.scores().next().unwrap(),
        )
        .unwrap();
        p.groups[0].maestro.insert(0, vec![mark.clone()]);
        // Legacy v2 migration writes metadata in the piece itself.
        let mut p = ProjectFile::read(&p.write().unwrap()).unwrap();
        assert!(p.groups[0].maestro.is_empty());
        apply(&mut p, Operation::Duplicate { group: 0, index: 0 }).unwrap();
        apply(
            &mut p,
            Operation::AddGroup {
                name: "Outra".into(),
            },
        )
        .unwrap();
        apply(
            &mut p,
            Operation::Move {
                group: 0,
                index: 0,
                target: 1,
                position: 0,
            },
        )
        .unwrap();
        for group in &p.groups {
            let revision = Revision::parse(Format::Gabc, &group.chants[0]).unwrap();
            assert_eq!(notker::maestro::marks(revision.document.scores().next().unwrap()).unwrap(), vec![mark.clone()]);
        }
        apply(&mut p, Operation::Remove { group: 0, index: 0 }).unwrap();
        assert!(p.groups[0].maestro.is_empty());
        assert!(ProjectFile::read(&p.write().unwrap()).is_ok());
    }
    #[test]
    fn deleting_last_chant_does_not_commit() {
        let mut project = Revision::parse(Format::Gabc, "%%\n(c4) A(g)")
            .unwrap()
            .project_file()
            .unwrap();
        assert!(apply(&mut project, Operation::Remove { group: 0, index: 0 }).is_err());
    }
}
