//! Os diálogos nativos escolhem o destino. O formato só importa na entrada e na saída.
use crate::editor::{SharedEditor, View};
use crate::score::Page;
use notker::document::{Format, Revision};
use serde::Serialize;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};

#[derive(Serialize)]
pub struct Opened {
    name: String,
    format: &'static str,
    view: View,
}

impl Opened {
    pub fn new(name: String, format: &'static str, view: View) -> Self {
        Self { name, format, view }
    }
}

fn filename(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

#[tauri::command]
pub async fn open_file(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
) -> Result<Option<Opened>, String> {
    let Some(file) = app
        .dialog()
        .file()
        .add_filter("Partituras", &["gabc", "nabc", "gly"])
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let path = file.into_path().map_err(|e| e.to_string())?;
    let (format, document) = read_score(&path)?;
    let view = editor.lock().unwrap().load(document);
    Ok(Some(Opened {
        name: filename(&path),
        format: format.extension(),
        view,
    }))
}

/// O arquivo recebido na inicialização, por exemplo com dois cliques.
#[tauri::command]
pub fn startup_file(editor: State<'_, SharedEditor>) -> Result<Option<Opened>, String> {
    let Some(path) = std::env::args_os().nth(1).map(PathBuf::from) else {
        return Ok(None);
    };
    let (format, document) =
        read_score(&path).map_err(|e| format!("{} — {e}", filename(&path)))?;
    let view = editor.lock().unwrap().load(document);
    Ok(Some(Opened {
        name: filename(&path),
        format: format.extension(),
        view,
    }))
}

fn read_score(path: &Path) -> Result<(Format, Revision), String> {
    let format = Format::from_path(path).ok_or("Escolha um arquivo .gabc, .nabc ou .gly.")?;
    let source = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let document = Revision::parse(format, &source)?;
    Ok((format, document))
}

// Anexos pertencem apenas à prévia, sem substituir o editor nem seu histórico.
#[tauri::command]
pub async fn print_files(app: AppHandle) -> Result<Vec<Page>, String> {
    let Some(files) = app
        .dialog()
        .file()
        .add_filter("Partituras", &["gabc", "nabc", "gly"])
        .blocking_pick_files()
    else {
        return Ok(Vec::new());
    };
    let mut pages = Vec::new();
    for file in files {
        let path = file.into_path().map_err(|e| e.to_string())?;
        let (_, revision) = read_score(&path).map_err(|e| format!("{} — {e}", filename(&path)))?;
        pages.extend(Page::for_document(&revision.document));
    }
    Ok(pages)
}

#[tauri::command]
pub async fn confirm_discard(app: AppHandle) -> bool {
    app.dialog()
        .message("As alterações não salvas serão perdidas.")
        .title("Descartar alterações?")
        .buttons(MessageDialogButtons::OkCancelCustom(
            "Descartar".into(),
            "Cancelar".into(),
        ))
        .blocking_show()
}

fn choose_destination(
    app: &AppHandle,
    name: &str,
    extension: &str,
    count: usize,
) -> Result<Option<PathBuf>, String> {
    let stem = Path::new(name)
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy();
    let dialog = app.dialog().file();
    let dialog = if count > 1 {
        dialog
            .set_title(format!("Nome da nova pasta para {count} peças GABC"))
            .set_file_name(stem)
    } else {
        dialog
            .set_title("Salvar como")
            .add_filter(extension.to_uppercase(), &[extension])
            .set_file_name(format!("{stem}.{extension}"))
    };
    let Some(file) = dialog.blocking_save_file() else {
        return Ok(None);
    };
    let mut path = file.into_path().map_err(|e| e.to_string())?;
    if count == 1 {
        if path.extension().is_none() {
            path.set_extension(extension);
            if path.exists() {
                return Err(format!(
                    "{} já existe. Selecione o arquivo com a extensão para confirmar a substituição.",
                    filename(&path)
                ));
            }
        }
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case(extension))
        {
            return Err(format!("O nome deve terminar em .{extension}."));
        }
    }
    Ok(Some(path))
}

#[tauri::command]
pub async fn export_score(
    app: AppHandle,
    name: String,
    extension: String,
    data: String,
) -> Result<Option<String>, String> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    if !matches!(extension.as_str(), "svg" | "png" | "pdf") {
        return Err("Formato de exportação inválido.".into());
    }
    let bytes = STANDARD.decode(data).map_err(|e| e.to_string())?;
    let Some(path) = choose_destination(&app, &name, &extension, 1)? else {
        return Ok(None);
    };
    notker::save_bytes(&path, &bytes).map_err(|e| e.to_string())?;
    Ok(Some(filename(&path)))
}

fn write_collection(folder: &Path, pieces: &[String]) -> Result<(), String> {
    let width = pieces.len().to_string().len().max(2);
    write_folder(
        folder,
        pieces
            .iter()
            .enumerate()
            .map(|(i, text)| (format!("{:0width$}.gabc", i + 1), text.as_str())),
    )
}

fn write_folder<'a>(
    folder: &Path,
    files: impl IntoIterator<Item = (String, &'a str)>,
) -> Result<(), String> {
    // A pasta precisa ser nova. A numeração segue a ordem da coleção e
    // evita colisões e caminhos vindos dos metadados das peças.
    fs::create_dir(folder).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            "Esse nome já existe. Escolha uma pasta nova para a exportação.".to_owned()
        } else {
            e.to_string()
        }
    })?;
    let mut created = Vec::new();
    for (name, text) in files {
        let path = folder.join(name);
        let result = fs::File::create_new(&path).and_then(|mut file| {
            created.push(path);
            file.write_all(text.as_bytes())
        });
        if let Err(error) = result {
            for path in created {
                let _ = fs::remove_file(path);
            }
            let _ = fs::remove_dir(folder);
            return Err(error.to_string());
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn export_latex(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
    piece: usize,
    latex: String,
    name: String,
) -> Result<Option<String>, String> {
    let revision = editor.lock().unwrap().revision();
    let output = revision.write(Format::Gabc)?;
    let gabc = output.files.get(piece).ok_or("Peça inexistente.")?;
    let stem = Path::new(&name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("notker");
    let Some(destination) = app
        .dialog()
        .file()
        .set_title("LaTeX + GABC — escolha uma pasta nova")
        .set_file_name(format!("{stem}-gregorio"))
        .blocking_save_file()
    else {
        return Ok(None);
    };
    let path = destination.into_path().map_err(|e| e.to_string())?;
    write_folder(
        &path,
        [
            ("main.tex".into(), latex.as_str()),
            ("partitura.gabc".into(), gabc.as_str()),
        ],
    )?;
    Ok(Some(filename(&path)))
}

#[derive(Serialize)]
pub struct Saved {
    name: String,
    count: usize,
}

#[tauri::command]
pub async fn save_as(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
    name: String,
    format: String,
) -> Result<Option<Saved>, String> {
    let format = Format::from_extension(&format).ok_or("Formato de saída inválido.")?;
    let document = editor.lock().unwrap().revision();
    let result = document.write(format)?;
    if !result.warnings.is_empty() {
        let messages: Vec<_> = result
            .warnings
            .iter()
            .map(|w| format!("Linha {} — {}", w.line, w.message))
            .collect();
        if !app
            .dialog()
            .message(messages.join("\n"))
            .title("Avisos ao salvar")
            .buttons(MessageDialogButtons::OkCancelCustom(
                "Salvar mesmo assim".into(),
                "Cancelar".into(),
            ))
            .blocking_show()
        {
            return Ok(None);
        }
    }

    let count = result.files.len();
    let Some(path) = choose_destination(&app, &name, format.extension(), count)? else {
        return Ok(None);
    };
    if count == 1 {
        notker::save(&path, &result.files[0]).map_err(|e| e.to_string())?;
    } else {
        write_collection(&path, &result.files)?;
    }
    editor.lock().unwrap().mark_saved(document);
    Ok(Some(Saved {
        name: filename(&path),
        count,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nabc_is_preserved_and_reported() {
        let doc = Format::Gabc
            .parse("nabc-lines: 1;\n%%\n(c4) A(g|vi)\n")
            .unwrap();
        let out = Format::Gly.write(&doc).unwrap();
        assert!(out.warnings.iter().any(|w| w.message.contains("NABC")));
        assert!(out.files[0].contains("g|vi"));
    }

    #[test]
    fn gly_is_one_document_and_gabc_is_a_new_folder_in_score_order() {
        let doc = Format::Gly
            .parse("\\score\n\\m c4 g\n\\l A\n\\score\n\\m c3 h\n\\l B\n")
            .unwrap();
        let gly = Format::Gly.write(&doc).unwrap();
        assert_eq!(gly.files.len(), 1);
        assert_eq!(gly.files[0].matches("\\score").count(), 2);

        let folder = std::env::temp_dir().join(format!("notker-pieces-{}", std::process::id()));
        let out = Format::Gabc.write(&doc).unwrap();
        write_collection(&folder, &out.files).unwrap();
        assert!(write_collection(&folder, &out.files).is_err());
        assert!(
            fs::read_to_string(folder.join("01.gabc"))
                .unwrap()
                .contains("A(g)")
        );
        assert!(
            fs::read_to_string(folder.join("02.gabc"))
                .unwrap()
                .contains("B(h)")
        );
        fs::remove_dir_all(folder).unwrap();
    }
}
