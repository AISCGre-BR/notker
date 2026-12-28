//! Os diálogos nativos escolhem o destino. O formato só importa na entrada e na saída.
use crate::editor::{SharedEditor, View};
use notker::document::{Format, Revision};
use notker_render::Page;
use crate::recent;
use serde::Serialize;
use std::{
    ffi::OsString,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
    time::SystemTime,
};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogResult};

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

/// O GLY fica fora da versão inicial. A biblioteca ainda o lê e grava, com testes.
/// Para reativá-lo no app, mude também `glySupport` em `ui/model.ts` e devolva a
/// associação de arquivos em `tauri.conf.json`, `linux/notker.xml` e `instalar-linux.sh`.
const GLY_SUPPORT: bool = false;
const EXTENSIONS: &[&str] = if GLY_SUPPORT {
    &["gabc", "nabc", "gly"]
} else {
    &["gabc", "nabc"]
};

fn supported(format: Format) -> Result<Format, String> {
    if format == Format::Gly && !GLY_SUPPORT {
        return Err("Esta versão do Notker trabalha só com arquivos GABC.".into());
    }
    Ok(format)
}

/// O arquivo aberto e o estado em que o deixamos, para notar mudanças externas.
#[derive(Clone)]
pub struct OnDisk {
    path: PathBuf,
    stamp: Option<(SystemTime, u64)>,
}

impl OnDisk {
    fn new(path: PathBuf) -> Self {
        let stamp = Self::stamp(&path);
        Self { path, stamp }
    }

    fn stamp(path: &Path) -> Option<(SystemTime, u64)> {
        let data = fs::metadata(path).ok()?;
        Some((data.modified().ok()?, data.len()))
    }

    fn changed(&self) -> bool {
        Self::stamp(&self.path) != self.stamp
    }
}

/// Arquivo recebido do sistema: na inicialização ou de uma segunda abertura do app.
#[derive(Default)]
pub struct Incoming(Mutex<Option<PathBuf>>);

impl Incoming {
    pub fn from_args(args: impl IntoIterator<Item = OsString>, folder: &Path) -> Self {
        let path = args.into_iter().nth(1).map(|path| folder.join(path));
        Self(Mutex::new(path))
    }

    pub fn replace(&self, other: Self) {
        if let Some(path) = other.0.into_inner().unwrap() {
            *self.0.lock().unwrap() = Some(path);
        }
    }
}

fn open_path(app: &AppHandle, editor: &SharedEditor, path: PathBuf) -> Result<Opened, String> {
    // Leia o estado antes do conteúdo: uma mudança entre os dois será notada ao salvar.
    let file = OnDisk::new(path.clone());
    let (format, document, converted) =
        read_score(&path).map_err(|e| format!("{} — {e}", filename(&path)))?;
    let mut editor = editor.lock().unwrap();
    let view = editor.load(document);
    editor.file = Some(file);
    editor.converted = converted;
    drop(editor);
    recent::remember(app, &path);
    Ok(Opened {
        name: filename(&path),
        format: format.extension(),
        view,
    })
}

#[tauri::command]
pub async fn open_file(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
) -> Result<Option<Opened>, String> {
    let Some(file) = app
        .dialog()
        .file()
        .add_filter("Partituras", EXTENSIONS)
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let path = file.into_path().map_err(|e| e.to_string())?;
    open_path(&app, &editor, path).map(Some)
}

/// O arquivo recebido do sistema, por exemplo com dois cliques.
#[tauri::command]
pub fn incoming_file(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
    incoming: State<'_, Incoming>,
) -> Result<Option<Opened>, String> {
    let path = incoming.0.lock().unwrap().take();
    path.map(|path| open_path(&app, &editor, path)).transpose()
}

#[tauri::command]
pub fn open_recent(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
    path: PathBuf,
) -> Result<Opened, String> {
    // A interface só pode reabrir o que a pessoa já escolheu em um diálogo.
    if !recent::list(&app).contains(&path) {
        return Err("Arquivo fora da lista de recentes.".into());
    }
    if !path.exists() {
        recent::forget(&app, &path);
        return Err(format!("{} não está mais neste lugar.", filename(&path)));
    }
    open_path(&app, &editor, path)
}

#[derive(Serialize)]
pub struct Recent {
    path: PathBuf,
    name: String,
    folder: String,
}

#[tauri::command]
pub fn recent_files(app: AppHandle) -> Vec<Recent> {
    recent::list(&app)
        .into_iter()
        // Um caminho fora de UTF-8 não atravessa a ponte JSON.
        .filter(|path| path.to_str().is_some())
        .map(|path| Recent {
            name: filename(&path),
            folder: path.parent().map(filename).unwrap_or_default(),
            path,
        })
        .collect()
}

/// Devolve também se o texto foi convertido de Windows-1252, comum em GABC antigos.
fn decode(bytes: Vec<u8>) -> Result<(String, bool), String> {
    const HIGH: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž',
        '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}',
        'ž', 'Ÿ',
    ];
    if bytes.contains(&0) {
        return Err("O arquivo não é um texto UTF-8.".into());
    }
    match String::from_utf8(bytes) {
        Ok(text) => Ok((text, false)),
        Err(error) => {
            let text = error.as_bytes().iter().map(|&byte| match byte {
                0x80..=0x9f => HIGH[usize::from(byte - 0x80)],
                _ => char::from(byte),
            });
            Ok((text.collect(), true))
        }
    }
}

fn read_score(path: &Path) -> Result<(Format, Revision, bool), String> {
    let format = supported(Format::from_path(path).ok_or("Escolha um arquivo .gabc ou .nabc.")?)?;
    let bytes = fs::read(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => "O arquivo não foi encontrado.".to_owned(),
        std::io::ErrorKind::PermissionDenied => "Sem permissão para ler o arquivo.".to_owned(),
        _ => e.to_string(),
    })?;
    let (source, converted) = decode(bytes)?;
    let document = Revision::parse(format, &source)?;
    Ok((format, document, converted))
}

// Anexos pertencem apenas à prévia, sem substituir o editor nem seu histórico.
#[tauri::command]
pub async fn print_files(app: AppHandle) -> Result<Vec<Page>, String> {
    let Some(files) = app
        .dialog()
        .file()
        .add_filter("Partituras", EXTENSIONS)
        .blocking_pick_files()
    else {
        return Ok(Vec::new());
    };
    let mut pages = Vec::new();
    for file in files {
        let path = file.into_path().map_err(|e| e.to_string())?;
        let (_, revision, _) = read_score(&path).map_err(|e| format!("{} — {e}", filename(&path)))?;
        pages.extend(Page::for_document(&revision.document));
    }
    Ok(pages)
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Leaving {
    Save,
    Discard,
    Cancel,
}

const SAVE: &str = "Salvar";
const DISCARD: &str = "Descartar";

/// Fechar o diálogo sem escolher nunca descarta nada.
fn leaving(answer: MessageDialogResult) -> Leaving {
    match answer {
        MessageDialogResult::Custom(label) if label == SAVE => Leaving::Save,
        MessageDialogResult::Custom(label) if label == DISCARD => Leaving::Discard,
        _ => Leaving::Cancel,
    }
}

/// `save` é falso quando o texto ainda está em uma janela aberta, que salvar não alcança.
#[tauri::command]
pub async fn confirm_discard(app: AppHandle, save: bool) -> Leaving {
    let cancel = "Cancelar".to_owned();
    let (title, message, buttons) = if save {
        (
            "Salvar as alterações?",
            "Sem salvar, as alterações serão perdidas.",
            MessageDialogButtons::YesNoCancelCustom(SAVE.into(), DISCARD.into(), cancel),
        )
    } else {
        (
            "Descartar alterações?",
            "Há uma janela ou um menu de edição aberto. O que não foi aplicado nem salvo será perdido.",
            MessageDialogButtons::OkCancelCustom(DISCARD.into(), cancel),
        )
    };
    leaving(
        app.dialog()
            .message(message)
            .title(title)
            .buttons(buttons)
            .blocking_show_with_result(),
    )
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
    let path = file.into_path().map_err(|e| e.to_string())?;
    if count > 1 {
        return Ok(Some(path));
    }
    with_extension(path, extension).map(Some)
}

/// Acrescenta a extensão que falta. O que vem depois de um ponto pode ser parte do nome, como em
/// "Kyrie VIII. De Angelis". O diálogo não perguntou sobre o nome completo, então ele não pode existir.
fn with_extension(path: PathBuf, extension: &str) -> Result<PathBuf, String> {
    let complete = path.extension().is_some_and(|ext| {
        ext.eq_ignore_ascii_case(extension)
            || (extension == "gabc" && ext.eq_ignore_ascii_case("nabc"))
    });
    if complete {
        return Ok(path);
    }
    let path = path.with_added_extension(extension);
    if path.exists() {
        return Err(format!(
            "{} já existe. Selecione o arquivo com a extensão para confirmar a substituição.",
            filename(&path)
        ));
    }
    Ok(path)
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

fn confirm(app: &AppHandle, title: &str, message: String, accept: &str) -> bool {
    app.dialog()
        .message(message)
        .title(title)
        .buttons(MessageDialogButtons::OkCancelCustom(
            accept.into(),
            "Cancelar".into(),
        ))
        .blocking_show()
}

/// Sem `choose`, substitui o arquivo aberto se ele existir no mesmo formato.
/// Nos demais casos, pergunta o destino.
#[tauri::command]
pub async fn save_score(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
    name: String,
    format: String,
    choose: bool,
) -> Result<Option<Saved>, String> {
    let format = supported(Format::from_extension(&format).ok_or("Formato de saída inválido.")?)?;
    let (document, file, converted, accepted) = {
        let editor = editor.lock().unwrap();
        (
            editor.revision(),
            editor.file.clone(),
            editor.converted,
            editor.accepted.clone(),
        )
    };
    let result = document.write(format)?;
    let count = result.files.len();
    let current = file.filter(|f| !choose && count == 1 && Format::from_path(&f.path) == Some(format));

    let mut messages: Vec<_> = result
        .warnings
        .iter()
        .map(|w| format!("Linha {} — {}", w.line, w.message))
        .collect();
    if converted && current.is_some() {
        messages.push("O arquivo original não está em UTF-8 e será convertido.".into());
    }
    if messages.iter().any(|m| !accepted.contains(m))
        && !confirm(&app, "Avisos ao salvar", messages.join("\n"), "Salvar mesmo assim")
    {
        return Ok(None);
    }

    let direct = current.is_some();
    let path = if let Some(file) = current {
        if file.changed()
            && !confirm(
                &app,
                "Arquivo alterado fora do Notker",
                format!(
                    "{} foi alterado, movido ou apagado depois de aberto. Gravar a versão do Notker nesse lugar?",
                    filename(&file.path)
                ),
                "Gravar",
            )
        {
            return Ok(None);
        }
        file.path
    } else {
        let Some(path) = choose_destination(&app, &name, format.extension(), count)? else {
            return Ok(None);
        };
        path
    };
    if count == 1 {
        // Um link simbólico continua apontando para o arquivo, que recebe o conteúdo novo.
        let target = if direct { resolve(&path) } else { path.clone() };
        notker::save(&target, &result.files[0]).map_err(|e| e.to_string())?;
        recent::remember(&app, &path);
    } else {
        write_collection(&path, &result.files)?;
    }
    let mut editor = editor.lock().unwrap();
    editor.mark_saved(document);
    editor.accepted = messages;
    editor.file = (count == 1).then(|| OnDisk::new(path.clone()));
    if count == 1 {
        editor.converted = false;
    }
    Ok(Some(Saved {
        name: filename(&path),
        count,
    }))
}

fn resolve(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_explicit_choice_discards_work() {
        let custom = |label: &str| leaving(MessageDialogResult::Custom(label.into()));
        assert_eq!(custom("Salvar"), Leaving::Save);
        assert_eq!(custom("Descartar"), Leaving::Discard);
        assert_eq!(custom("Cancelar"), Leaving::Cancel);
        assert_eq!(leaving(MessageDialogResult::Cancel), Leaving::Cancel);
        assert_eq!(serde_json::to_string(&Leaving::Save).unwrap(), "\"save\"");
    }

    #[test]
    fn a_dot_in_the_name_is_not_an_extension() {
        let dir = std::env::temp_dir().join(format!("notker-extensao-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let named = |name: &str| with_extension(dir.join(name), "gabc").map(|p| filename(&p));
        assert_eq!(named("Kyrie VIII. De Angelis").unwrap(), "Kyrie VIII. De Angelis.gabc");
        assert_eq!(named("Kyrie").unwrap(), "Kyrie.gabc");
        assert_eq!(named("Kyrie.GABC").unwrap(), "Kyrie.GABC");
        assert_eq!(named("Kyrie.nabc").unwrap(), "Kyrie.nabc");
        // Escolher o nome completo já passou pela pergunta do diálogo. O nome incompleto, não.
        fs::write(dir.join("Gloria.gabc"), "").unwrap();
        assert!(named("Gloria").is_err());
        assert_eq!(named("Gloria.gabc").unwrap(), "Gloria.gabc");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn old_encodings_are_converted_and_reported() {
        assert_eq!(decode("Ký".into()).unwrap(), ("Ký".into(), false));
        let (text, converted) = decode(b"c\x9cli Gl\xf3ria".to_vec()).unwrap();
        assert_eq!((text.as_str(), converted), ("cœli Glória", true));
        assert!(decode(vec![0xff, 0xfe, b'K', 0]).is_err());
    }

    #[test]
    fn gly_is_refused_while_unsupported() {
        assert!(supported(Format::Gabc).is_ok());
        assert_eq!(supported(Format::Gly).is_ok(), GLY_SUPPORT);
        assert_eq!(EXTENSIONS.contains(&"gly"), GLY_SUPPORT);
    }

    #[test]
    fn external_changes_are_noticed() {
        let path = std::env::temp_dir().join(format!("notker-disk-{}.gabc", std::process::id()));
        fs::write(&path, "%%\n(c4) A(g)").unwrap();
        let file = OnDisk::new(path.clone());
        assert!(!file.changed());
        fs::write(&path, "%%\n(c4) A(g) B(h)").unwrap();
        assert!(file.changed());
        fs::remove_file(&path).unwrap();
        assert!(file.changed());
    }

    #[test]
    fn a_second_launch_resolves_the_file_from_its_own_folder() {
        let args = |list: &[&str]| list.iter().map(OsString::from).collect::<Vec<_>>();
        let incoming = Incoming::from_args(args(&["notker"]), Path::new("/a"));
        assert!(incoming.0.lock().unwrap().is_none());
        incoming.replace(Incoming::from_args(args(&["notker", "x.gabc"]), Path::new("/a")));
        incoming.replace(Incoming::from_args(args(&["notker"]), Path::new("/b")));
        assert_eq!(*incoming.0.lock().unwrap(), Some(PathBuf::from("/a/x.gabc")));
    }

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
