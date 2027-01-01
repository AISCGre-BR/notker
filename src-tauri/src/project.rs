use crate::editor::{SharedEditor, View};
use notker::document::{booklet_basis, BookletBlock, BookletEntry, Folio, Format, ProjectFile, ProjectGroup, Revision};
use serde::Deserialize;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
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
    // Os IDs acompanham os cantos. Vazio significa "dar um novo ao gravar".
    for g in groups.iter_mut() {
        g.booklet.resize_with(g.chants.len(), BookletEntry::default);
        g.ids.resize(g.chants.len(), String::new());
    }
    let invalid = || "Grupo ou canto inexistente.".to_string();
    match op {
        Operation::Convert => {}
        Operation::AddGroup { name } => groups.push(ProjectGroup::new(named(name)?, vec![])),
        Operation::RenameGroup { group, name } => {
            groups.get_mut(group).ok_or_else(invalid)?.name = named(name)?
        }
        Operation::DuplicateGroup { group } => {
            let mut copy = groups.get(group).ok_or_else(invalid)?.clone();
            copy.ids.fill(String::new());
            groups.insert(group + 1, copy);
        }
        Operation::RemoveGroup { group } => {
            if !groups.get(group).ok_or_else(invalid)?.chants.is_empty() {
                return Err("Remova ou mova os cantos primeiro.".into());
            }
            groups.remove(group);
        }
        Operation::AddChant { group } => {
            let group = groups.get_mut(group).ok_or_else(invalid)?;
            group.chants.push("name: Sem título;\n%%\n(c4) A(g) (::)\n".into());
            group.booklet.push(BookletEntry::default());
            group.ids.push(String::new());
        },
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
            group.booklet.insert(index + 1, group.booklet[index].clone());
            group.ids.insert(index + 1, String::new());
        }
        Operation::Remove { group, index } => {
            let group = groups.get_mut(group).ok_or_else(invalid)?;
            if index >= group.chants.len() {
                return Err(invalid());
            }
            group.chants.remove(index);
            group.booklet.remove(index);
            group.ids.remove(index);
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
            let booklet = groups[group].booklet.remove(index);
            let id = groups[group].ids.remove(index);
            let position = if group == target && position > index {
                position - 1
            } else {
                position
            };
            groups[target].chants.insert(position, chant);
            groups[target].booklet.insert(position, booklet);
            groups[target].ids.insert(position, id);
        }
        Operation::MoveGroup { group, target } => {
            if group >= groups.len() || target >= groups.len() {
                return Err(invalid());
            }
            let value = groups.remove(group);
            groups.insert(target, value);
        }
    }
    for g in groups.iter_mut() { if g.booklet.iter().all(|b| b.blocks.is_empty()) { g.booklet.clear(); } }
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
/// Guarda o código do folheto como uma revisão desfazível.
#[tauri::command]
pub fn project_folio(editor: State<'_, SharedEditor>, folio: Folio) -> Result<View, String> {
    folio.validate()?;
    let mut editor = editor.lock().unwrap();
    let revision = editor.revision();
    if revision.format() != Format::Project {
        return Err("Transforme a partitura em projeto primeiro.".into());
    }
    let mut project = revision.project_file()?;
    project.folio = Some(folio);
    Ok(editor.replace(Revision::parse(Format::Project, &project.write()?)?))
}
/// Guarda toda a composição de uma só vez, como revisão desfazível. None
/// preserva os cantos que não participaram desta impressão.
#[tauri::command]
pub fn project_booklet(
    editor: State<'_, SharedEditor>,
    entries: Vec<Option<Vec<BookletBlock>>>,
) -> Result<View, String> {
    let mut editor = editor.lock().unwrap();
    save_booklet(&mut editor, entries)
}
fn save_booklet(editor: &mut crate::editor::Editor, entries: Vec<Option<Vec<BookletBlock>>>) -> Result<View, String> {
    let revision = editor.revision();
    let scores: Vec<_> = revision.document.scores().collect();
    if entries.len() != scores.len() { return Err("A coleção mudou durante a impressão.".into()); }
    let mut project = revision.project_file()?;
    let mut i = 0;
    for group in &mut project.groups {
        group.booklet.resize_with(group.chants.len(), BookletEntry::default);
        for entry in &mut group.booklet {
            if let Some(blocks) = &entries[i] {
                if blocks.iter().any(|b| b.before >= scores[i].groups.len()) {
                    return Err("Intervalo de pauta inválido.".into());
                }
                *entry = BookletEntry { basis: booklet_basis(scores[i]), blocks: blocks.clone() };
            }
            i += 1;
        }
        if group.booklet.iter().all(|entry| entry.blocks.is_empty()) { group.booklet.clear(); }
    }
    Ok(editor.replace(Revision::parse(Format::Project, &project.write()?)?))
}

/// Os GABCs que um arquivo pode acrescentar ao projeto.
fn chant_sources(path: &Path) -> Result<Vec<String>, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    // Um PDF, PNG ou SVG exportado pelo Notker traz o GABC de origem.
    if let Some(sources) = crate::provenance::extract(path, &bytes) {
        return sources;
    }
    let (text, _) = crate::files::decode(bytes)?;
    match Format::from_path(path) {
        Some(Format::Project) => Ok(ProjectFile::read(&text)?.sources().cloned().collect()),
        Some(Format::Gly) => Ok(Revision::parse(Format::Gly, &text)?.write(Format::Gabc)?.files),
        _ => Ok(vec![text]),
    }
}
/// Reconhece o mesmo arquivo também por link ou caminho relativo.
fn same_file(a: &Path, b: &Path) -> bool {
    let real = |path: &Path| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    real(a) == real(b)
}
/// Acrescenta ao grupo, desde que o projeto não tenha mudado enquanto se escolhia.
pub(crate) fn append(
    editor: &SharedEditor,
    before: &Arc<Revision>,
    group: usize,
    chants: Vec<String>,
) -> Result<View, String> {
    for source in &chants {
        Revision::parse(Format::Gabc, source)?;
    }
    let mut editor = editor.lock().unwrap();
    if !Arc::ptr_eq(before, &editor.revision()) {
        return Err("O projeto mudou durante a importação.".into());
    }
    let mut project = before.project_file()?;
    project
        .groups
        .get_mut(group)
        .ok_or("Grupo inexistente.")?
        .chants
        .extend(chants);
    Ok(editor.replace(Revision::parse(Format::Project, &project.write()?)?))
}
fn add_files(
    app: &AppHandle,
    editor: &SharedEditor,
    before: &Arc<Revision>,
    group: usize,
    paths: &[PathBuf],
) -> Result<View, String> {
    let open = editor.lock().unwrap().file.as_ref().map(|f| f.path().to_owned());
    if open.is_some_and(|open| paths.iter().any(|path| same_file(path, &open))) {
        return Err("Um projeto não pode ser adicionado a ele mesmo.".into());
    }
    let mut chants = vec![];
    for path in paths {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        chants.extend(chant_sources(path).map_err(|e| format!("{name} — {e}"))?);
    }
    crate::files::import_chants(app, &mut chants)?;
    append(editor, before, group, chants)
}
/// Somente caminhos da lista de recentes, como em `open_recent`.
#[tauri::command]
pub async fn project_add_recent(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
    group: usize,
    paths: Vec<PathBuf>,
) -> Result<View, String> {
    let recent = crate::recent::list(&app);
    if paths.iter().any(|path| !recent.contains(path)) {
        return Err("Arquivo fora da lista de recentes.".into());
    }
    let before = editor.lock().unwrap().revision();
    add_files(&app, &editor, &before, group, &paths)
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
        .add_filter(
            "Partituras",
            &["gabc", "nabc", "notker", "gly", "pdf", "png", "svg"],
        )
        .blocking_pick_files()
    else {
        return Ok(None);
    };
    let paths = paths
        .into_iter()
        .map(|file| file.into_path().map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    add_files(&app, &editor, &before, group, &paths).map(Some)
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
    fn booklet_is_project_only_and_follows_the_chant() {
        use notker::document::BookletContent;
        let original = "name: Teste;\n%%\n(c4) A(g) (::) B(h) (::)\n";
        let mut editor = crate::editor::Editor::default();
        editor.load(Revision::parse(Format::Gabc, original).unwrap());
        let block = BookletBlock { id: 1, before: 2, content: BookletContent::Text { text: "Rubrica".into() } };
        assert!(save_booklet(&mut editor, vec![Some(vec![BookletBlock { before: 400, ..block.clone() }])]).is_err());
        assert_eq!(editor.revision().format(), Format::Gabc);
        save_booklet(&mut editor, vec![Some(vec![block.clone()])]).unwrap();
        let revision = editor.revision();
        assert_eq!(revision.format(), Format::Project);
        assert_eq!(revision.gabc_source(0).unwrap(), original);
        let project = revision.project_file().unwrap();
        let saved = project.write().unwrap();
        assert!(saved.contains("\"version\": 3"));
        let reopened = Revision::parse(Format::Project, &saved).unwrap();
        assert!(reopened.booklet_views()[0].active);
        assert_eq!(reopened.booklet_views()[0].blocks, vec![block]);
        let stale = reopened.with_gabc(0, "%%\n(c4) A(g) B(h) C(i) (::)\n").unwrap();
        assert!(!stale.booklet_views()[0].active);
        let mut project = reopened.project_file().unwrap();
        apply(&mut project, Operation::Duplicate { group: 0, index: 0 }).unwrap();
        assert_eq!(project.groups[0].booklet.len(), 2);
        apply(&mut project, Operation::AddGroup { name: "Outro".into() }).unwrap();
        apply(&mut project, Operation::Move { group: 0, index: 1, target: 1, position: 0 }).unwrap();
        assert_eq!(project.groups[1].booklet[0].blocks.len(), 1);
        editor.history(false);
        assert_eq!(editor.revision().format(), Format::Gabc);
    }
    #[test]
    fn records_the_app_version_and_names_it_when_the_format_is_newer() {
        let old = r#"{"version":1,"groups":[{"name":"G","chants":["name:A;\n%%\n(c4) A(g)\n"]}]}"#;
        let saved = ProjectFile::read(old).unwrap().write().unwrap();
        assert!(saved.contains(&format!("\"notker\": \"{}\"", env!("CARGO_PKG_VERSION"))));
        assert!(ProjectFile::read(&saved).is_ok());
        let future = r#"{"version":9,"notker":"2.0.0","pieces":{}}"#;
        let error = ProjectFile::read(future).unwrap_err();
        assert!(error.contains("mais nova") && error.contains("2.0.0"), "{error}");
    }

    #[test]
    fn folio_promotes_to_v4_and_survives_project_operations() {
        let mut project = Revision::parse(Format::Gabc, "name: A;\n%%\n(c4) A(g) (::)\n")
            .unwrap()
            .project_file()
            .unwrap();
        let folio = Folio { html: "<h1>Missa</h1>".into(), css: String::new(), paper: "A5".into(), margin: 14, assets: Default::default() };
        project.folio = Some(folio.clone());
        apply(&mut project, Operation::Duplicate { group: 0, index: 0 }).unwrap();
        let saved = project.write().unwrap();
        assert!(saved.contains("\"version\": 4"));
        let revision = Revision::parse(Format::Project, &saved).unwrap();
        assert_eq!(revision.folio(), Some(folio.clone()));
        let edited = revision.with_gabc(0, "name: A;\n%%\n(c4) A(h) (::)\n").unwrap();
        assert_eq!(edited.folio(), Some(folio.clone()));
        assert!(Folio { paper: "Carta".into(), ..folio }.validate().is_err());
    }
    #[test]
    fn chant_ids_follow_the_chant_and_are_never_reused() {
        let mut project = Revision::parse(Format::Gabc, "name: A;\n%%\n(c4) A(g) (::)\n")
            .unwrap()
            .project_file()
            .unwrap();
        project.folio = Some(Folio { html: String::new(), css: String::new(), paper: "A5".into(), margin: 14, assets: Default::default() });
        let reopen = |p: &ProjectFile| ProjectFile::read(&p.write().unwrap()).unwrap();
        let mut project = reopen(&project);
        assert_eq!(project.groups[0].ids, ["c1"]);
        apply(&mut project, Operation::AddChant { group: 0 }).unwrap();
        apply(&mut project, Operation::RenameChant { group: 0, index: 0, name: "Outro nome".into() }).unwrap();
        let mut project = reopen(&project);
        apply(&mut project, Operation::Move { group: 0, index: 0, target: 0, position: 2 }).unwrap();
        assert_eq!(project.groups[0].ids, ["c2", "c1"]);
        apply(&mut project, Operation::Remove { group: 0, index: 0 }).unwrap();
        apply(&mut project, Operation::AddChant { group: 0 }).unwrap();
        assert_eq!(reopen(&project).groups[0].ids, ["c1", "c3"]);
    }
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
