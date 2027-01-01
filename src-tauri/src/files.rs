//! Os diálogos nativos escolhem o destino. O formato só importa na entrada e na saída.
use crate::editor::{SharedEditor, View};
use crate::{
    provenance::{self, Origin},
    recent,
};
use notker::document::{Format, Revision};
use notker_render::Page;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
    time::SystemTime,
};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogResult};

#[derive(Serialize)]
pub struct Opened {
    name: String,
    format: &'static str,
    view: View,
    // Só um arquivo vinculado à revisão pode ser retomado ou sobrescrito.
    path: Option<String>,
}

impl Opened {
    pub fn new(name: String, format: &'static str, view: View) -> Self {
        Self {
            name,
            format,
            view,
            path: None,
        }
    }
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum OpenFile {
    Score(Opened),
    Media {
        name: String,
        mime: String,
        embedded: Option<Opened>,
    },
}

// O Tauri omite as associações em app.config() no executável. Leia o arquivo
// incluído na compilação para manter o diálogo e a abertura pelo sistema em acordo.
fn media_types() -> impl Iterator<Item = (&'static str, &'static str)> {
    static CONFIG: LazyLock<tauri::Config> = LazyLock::new(|| {
        serde_json::from_str(include_str!("../tauri.conf.json")).expect("configuração do Notker")
    });
    CONFIG
        .bundle
        .file_associations
        .iter()
        .flatten()
        .filter_map(|association| {
            let mime = association.mime_type.as_deref()?;
            (mime == "application/pdf" || mime.starts_with("image/")).then_some((association, mime))
        })
        .flat_map(|(association, mime)| {
            association
                .ext
                .iter()
                .map(move |ext| (ext.0.as_str(), mime))
        })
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
    &["gabc", "nabc", "gly", "notker"]
} else {
    &["gabc", "nabc", "notker"]
};

fn supported(format: Format) -> Result<Format, String> {
    if format == Format::Gly && !GLY_SUPPORT {
        return Err("Esta versão do Notker trabalha só com arquivos GABC.".into());
    }
    Ok(format)
}

/// O arquivo aberto e o estado em que o deixamos, para notar mudanças externas.
/// O conteúdo também é conferido: timestamps podem ter baixa resolução ou ser preservados.
#[derive(Clone)]
pub struct OnDisk {
    path: PathBuf,
    target: Option<PathBuf>,
    stamp: Option<(SystemTime, u64)>,
    digest: [u8; 32],
}

impl OnDisk {
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn read(path: PathBuf) -> Result<(Self, Vec<u8>), String> {
        let target = fs::canonicalize(&path).ok();
        let stamp = Self::stamp(&path);
        let bytes = read_bytes(&path)?;
        let file = Self {
            path,
            target,
            stamp,
            digest: Sha256::digest(&bytes).into(),
        };
        Ok((file, bytes))
    }

    fn written(path: PathBuf, target: &Path, bytes: &[u8]) -> Self {
        // Compare com os bytes que acabamos de gravar, não com uma leitura
        // posterior que já poderia conter uma alteração de outro processo.
        Self {
            path,
            target: fs::canonicalize(target).ok(),
            stamp: Self::stamp(target),
            digest: Sha256::digest(bytes).into(),
        }
    }

    fn stamp(path: &Path) -> Option<(SystemTime, u64)> {
        let data = fs::metadata(path).ok()?;
        if !data.is_file() {
            return None;
        }
        Some((data.modified().ok()?, data.len()))
    }

    fn changed(&self) -> bool {
        self.stamp.is_none()
            || self.target.is_none()
            || fs::canonicalize(&self.path).ok() != self.target
            || Self::stamp(&self.path) != self.stamp
            || !fs::read(&self.path).is_ok_and(|bytes| {
                let digest: [u8; 32] = Sha256::digest(bytes).into();
                digest == self.digest
            })
    }
}

const AUTO_CONFLICT: &str = "O arquivo foi alterado, movido ou apagado fora do Notker.";
const AUTO_DESTINATION: &str = "Salve a partitura manualmente para definir o arquivo de destino.";
const AUTO_WARNINGS: &str = "Há avisos que precisam ser confirmados ao salvar.";

fn auto_destination<'a>(
    current: Option<&'a OnDisk>,
    messages: &[String],
    accepted: &[String],
) -> Result<&'a OnDisk, String> {
    let file = current.ok_or(AUTO_DESTINATION)?;
    if file.changed() {
        return Err(AUTO_CONFLICT.into());
    }
    if messages.iter().any(|message| !accepted.contains(message)) {
        return Err(AUTO_WARNINGS.into());
    }
    Ok(file)
}

fn save_unchanged(file: &OnDisk, bytes: &[u8]) -> Result<PathBuf, String> {
    let target = file.target.as_ref().ok_or(AUTO_CONFLICT)?;
    // Nenhuma pergunta, recriação de arquivo desaparecido ou mudança de destino.
    if file.changed() {
        return Err(AUTO_CONFLICT.into());
    }
    notker::save_bytes_checked(target, bytes, || {
        if file.changed() {
            Err(std::io::Error::other(AUTO_CONFLICT))
        } else {
            Ok(())
        }
    })
    .map_err(|error| match error.to_string() {
        conflict if conflict == AUTO_CONFLICT => conflict,
        _ => writing(target, error),
    })?;
    Ok(target.clone())
}

/// Arquivo recebido do sistema: na inicialização ou de uma segunda abertura do app.
#[derive(Default)]
pub struct Incoming(Mutex<Option<PathBuf>>);

impl Incoming {
    pub fn from_args(args: impl IntoIterator<Item = OsString>, folder: &Path) -> Self {
        let path = args.into_iter().nth(1).map(|path| folder.join(path));
        Self(Mutex::new(path))
    }

    pub fn set_path(&self, path: PathBuf) {
        *self.0.lock().unwrap() = Some(path);
    }

    pub fn replace(&self, other: Self) {
        if let Some(path) = other.0.into_inner().unwrap() {
            *self.0.lock().unwrap() = Some(path);
        }
    }
}

/// O editor tem um documento ativo: não substituir sucessivamente vários
/// arquivos largados juntos. Caminhos vêm do evento nativo, não da WebView.
pub fn dropped_path(paths: &[PathBuf]) -> Result<Option<PathBuf>, &'static str> {
    if paths.is_empty() { return Ok(None); }
    if paths.len() != 1 { return Err("Solte um arquivo por vez."); }
    let path = &paths[0];
    if !path.is_absolute() || !path.is_file() || !drop_type(path) {
        return Err("Escolha um arquivo de partitura, PDF ou imagem compatível.");
    }
    Ok(Some(path.clone()))
}
fn drop_type(path: &Path) -> bool {
    let extension = path.extension().unwrap_or_default();
    EXTENSIONS.iter().any(|ext| extension.eq_ignore_ascii_case(ext))
        || media_types().any(|(ext, _)| extension.eq_ignore_ascii_case(ext))
}

/// Quando a WebView entrega somente o File do HTML (Windows), importar uma
/// cópia editável. O nome nunca é interpretado como caminho local.
#[tauri::command]
pub async fn open_dropped_copy(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
    name: String,
    data: String,
) -> Result<OpenFile, String> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let path = Path::new(&name);
    if name.contains(['/', '\\', ':']) || path.file_name() != Some(path.as_os_str()) || !drop_type(path) {
        return Err("Escolha um arquivo de partitura, PDF ou imagem compatível.".into());
    }
    const MAX: usize = 64 * 1024 * 1024;
    if data.len() > MAX.div_ceil(3) * 4 {
        return Err("Arquivo grande demais para importar ao soltar; use Abrir.".into());
    }
    let bytes = STANDARD.decode(data).map_err(|_| "Arquivo inválido.")?;
    if bytes.len() > MAX { return Err("Arquivo grande demais para importar ao soltar; use Abrir.".into()); }
    let extension = path.extension().unwrap_or_default();
    if let Some((_, mime)) = media_types().find(|(ext, _)| extension.eq_ignore_ascii_case(ext)) {
        let embedded = match provenance::extract(path, &bytes) {
            Some(Ok(sources)) => Some(open_exported(&app, &editor, path, sources)?),
            _ => None,
        };
        return store_media(&app, path, mime, bytes, embedded);
    }
    let (format, mut document, converted) = parse_score(path, bytes)?;
    if format == Format::Gabc {
        let mut sources = vec![document.gabc_source(0)?];
        if import_chants(&app, &mut sources)? {
            document = Revision::parse(format, &sources[0])?;
        }
    }
    let mut editor = editor.lock().unwrap();
    let view = editor.load_draft(document);
    editor.converted = converted;
    Ok(OpenFile::Score(Opened::new(name, format.extension(), view)))
}

fn open_path(app: &AppHandle, editor: &SharedEditor, path: PathBuf) -> Result<OpenFile, String> {
    let extension = path.extension().unwrap_or_default();
    let Some((_, mime)) = media_types().find(|(ext, _)| extension.eq_ignore_ascii_case(ext)) else {
        return open_score(app, editor, path, true).map(OpenFile::Score);
    };
    let name = filename(&path);
    let bytes = read_bytes(&path).map_err(|e| format!("{name} — {e}"))?;
    // Um GABC incorporado tem precedência sobre qualquer hipótese do OMR.
    let embedded = match provenance::extract(&path, &bytes) {
        Some(Ok(sources)) => Some(open_exported(app, editor, &path, sources)?),
        _ => None,
    };
    let media = store_media(app, &path, mime, bytes, embedded)?;
    recent::remember(app, &path);
    Ok(media)
}

fn store_media(
    app: &AppHandle,
    path: &Path,
    mime: &str,
    bytes: Vec<u8>,
    embedded: Option<Opened>,
) -> Result<OpenFile, String> {
    let name = filename(path);
    let (mime, bytes) = match mime {
        "image/tiff" | "image/x-portable-anymap" => (
            "image/png",
            crate::omr::scan_png(&bytes).map_err(|e| format!("{name} — {e}"))?,
        ),
        _ => (mime, bytes),
    };
    app.state::<crate::omr::Reference>().store(bytes);
    Ok(OpenFile::Media {
        name,
        mime: mime.into(),
        embedded,
    })
}

fn open_score(
    app: &AppHandle,
    editor: &SharedEditor,
    path: PathBuf,
    offer_cleanup: bool,
) -> Result<Opened, String> {
    // Leia o estado antes do conteúdo: uma mudança entre os dois será notada ao salvar.
    let named = |e| format!("{} — {e}", filename(&path));
    let (file, bytes) = OnDisk::read(path.clone()).map_err(named)?;
    let legacy =
        bytes.starts_with(b"PK\x03\x04") && Format::from_path(&path) == Some(Format::Project);
    let (format, mut document, converted) = parse_score(&path, bytes).map_err(named)?;
    let mut cleaned = false;
    if offer_cleanup && format == Format::Gabc {
        let mut sources = vec![document.gabc_source(0)?];
        cleaned = import_chants(app, &mut sources)?;
        if cleaned {
            document = Revision::parse(Format::Gabc, &sources[0])?;
        }
    }
    let mut editor = editor.lock().unwrap();
    let view = if legacy || cleaned {
        editor.load_draft(document)
    } else {
        editor.load(document)
    };
    if !legacy && !cleaned {
        editor.file = Some(file);
    }
    editor.converted = converted;
    drop(editor);
    recent::remember(app, &path);
    Ok(Opened {
        name: filename(&path),
        format: format.extension(),
        view,
        path: (!legacy && !cleaned)
            .then(|| path.to_str().map(str::to_owned))
            .flatten(),
    })
}

/// A partitura recuperada de um PDF, PNG ou SVG não tem arquivo próprio: salvar pergunta o destino.
/// Com várias peças, cada uma vira um GABC em uma pasta nova, e a primeira é aberta.
fn open_exported(
    app: &AppHandle,
    editor: &SharedEditor,
    path: &Path,
    mut sources: Vec<String>,
) -> Result<Opened, String> {
    let count = sources.len();
    if count > 1 {
        let Some(folder) = choose_destination(app, &filename(path), "gabc", count, None)? else {
            return Err(format!(
                "{} reúne {count} peças. Para abri-las, escolha uma pasta nova.",
                filename(path)
            ));
        };
        write_collection(&folder, &sources)?;
        return open_score(app, editor, folder.join(piece_name(0, count)), true);
    }
    let document = Revision::parse(Format::Gabc, &sources.remove(0))
        .map_err(|e| format!("{} — {e}", filename(path)))?;
    let view = editor.lock().unwrap().load(document);
    Ok(Opened {
        name: filename(&path.with_extension("gabc")),
        format: Format::Gabc.extension(),
        view,
        path: None,
    })
}

#[tauri::command]
pub async fn open_file(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
    media_only: Option<bool>,
    reference_only: Option<bool>,
) -> Result<Option<OpenFile>, String> {
    let media: Vec<_> = media_types().map(|(extension, _)| extension).collect();
    let all = [EXTENSIONS, &media].concat();
    let dialog = app.dialog().file();
    let dialog = if media_only.unwrap_or(false) || reference_only.unwrap_or(false) {
        dialog.add_filter("PDF e imagens", &media)
    } else {
        dialog
            .add_filter("Partituras, PDF e imagens", &all)
            .add_filter("Partituras", EXTENSIONS)
            .add_filter("PDF e imagens", &media)
    };
    let Some(file) = dialog.blocking_pick_file() else {
        return Ok(None);
    };
    let path = file.into_path().map_err(|e| e.to_string())?;
    if reference_only.unwrap_or(false) {
        let extension = path.extension().unwrap_or_default();
        let (_, mime) = media_types()
            .find(|(ext, _)| extension.eq_ignore_ascii_case(ext))
            .ok_or("Escolha um PDF ou uma imagem.")?;
        let bytes = read_bytes(&path).map_err(|e| e.to_string())?;
        return store_media(&app, &path, mime, bytes, None).map(Some);
    }
    open_path(&app, &editor, path).map(Some)
}

/// O arquivo recebido do sistema, por exemplo com dois cliques.
// Assíncrono porque um arquivo com várias peças abre um diálogo, que travaria a janela.
#[tauri::command]
pub async fn incoming_file(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
    incoming: State<'_, Incoming>,
) -> Result<Option<OpenFile>, String> {
    let path = incoming.0.lock().unwrap().take();
    path.map(|path| open_path(&app, &editor, path)).transpose()
}

#[tauri::command]
pub async fn open_recent(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
    path: PathBuf,
    restore_session: Option<bool>,
) -> Result<OpenFile, String> {
    // A interface só pode reabrir o que a pessoa já escolheu em um diálogo.
    if !recent::list(&app).contains(&path) {
        return Err("Arquivo fora da lista de recentes.".into());
    }
    if !path.exists() {
        recent::forget(&app, &path);
        return Err(format!("{} não está mais neste lugar.", filename(&path)));
    }
    if restore_session.unwrap_or(false) {
        // Retome somente partituras já salvas; não importe mídias nem proponha
        // uma limpeza rítmica numa abertura automática.
        supported(Format::from_path(&path).ok_or("Formato de partitura inválido.")?)?;
        return open_score(&app, &editor, path, false).map(OpenFile::Score);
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
pub(crate) fn decode(bytes: Vec<u8>) -> Result<(String, bool), String> {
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

/// Diz o que se tentava gravar e onde; o motivo vem do sistema.
fn writing(path: &Path, error: std::io::Error) -> String {
    format!("Não foi possível gravar {}: {error}", path.display())
}

fn read_bytes(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => "O arquivo não foi encontrado.".to_owned(),
        std::io::ErrorKind::PermissionDenied => "Sem permissão para ler o arquivo.".to_owned(),
        _ => format!("Erro ao ler {}: {e}", path.display()),
    })
}

fn parse_score(path: &Path, bytes: Vec<u8>) -> Result<(Format, Revision, bool), String> {
    let format =
        supported(Format::from_path(path).ok_or("Escolha um arquivo .gabc, .nabc ou .notker.")?)?;
    if format == Format::Project && bytes.starts_with(b"PK\x03\x04") {
        let project = crate::legacy_project::import(&bytes)?;
        return Ok((format, Revision::parse(format, &project.write()?)?, false));
    }
    let (source, converted) = decode(bytes)?;
    let document = Revision::parse(format, &source)?;
    Ok((format, document, converted))
}

/// As peças de um arquivo, com o GABC de cada uma.
fn attachments(path: &Path) -> Result<Vec<Attached>, String> {
    let bytes = read_bytes(path)?;
    let revisions = match provenance::extract(path, &bytes) {
        Some(sources) => sources?
            .iter()
            .map(|text| Revision::parse(Format::Gabc, text))
            .collect::<Result<_, _>>()?,
        None => vec![parse_score(path, bytes)?.1],
    };
    let mut pieces = Vec::new();
    for revision in revisions {
        for (i, page) in Page::for_document(&revision.document)
            .into_iter()
            .enumerate()
        {
            let source = revision.gabc_source(i)?;
            pieces.push(Attached { page, source });
        }
    }
    Ok(pieces)
}

#[derive(Serialize)]
pub struct Attached {
    page: Page,
    source: String,
}

// Anexos pertencem apenas à prévia, sem substituir o editor nem seu histórico.
#[tauri::command]
pub async fn print_files(app: AppHandle) -> Result<Vec<Attached>, String> {
    let Some(files) = app
        .dialog()
        .file()
        .add_filter("Partituras", EXTENSIONS)
        .add_filter("Exportados pelo Notker", provenance::EXTENSIONS)
        .blocking_pick_files()
    else {
        return Ok(Vec::new());
    };
    let mut pages = Vec::new();
    for file in files {
        let path = file.into_path().map_err(|e| e.to_string())?;
        pages.extend(attachments(&path).map_err(|e| format!("{} — {e}", filename(&path)))?);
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

fn score_folder(documents: &Path) -> Option<PathBuf> {
    let folder = documents.join("Notker");
    fs::create_dir_all(&folder).ok()?;
    Some(folder)
}

/// Uma pasta explicitamente escolhida deve continuar existente: nunca recriar
/// silenciosamente um caminho personalizado que foi removido ou desmontado.
fn preferred_score_folder(preferred: Option<&str>) -> Result<Option<PathBuf>, String> {
    let Some(preferred) = preferred.filter(|p| !p.is_empty()) else {
        return Ok(None);
    };
    let path = PathBuf::from(preferred);
    if !path.is_absolute() || !path.is_dir() {
        return Err(
            "A pasta do Notker não está disponível. Escolha outra pasta em Configurações.".into(),
        );
    }
    Ok(Some(path))
}

#[tauri::command]
pub fn default_score_folder(app: AppHandle) -> Result<String, String> {
    let documents = app.path().document_dir().map_err(|e| e.to_string())?;
    documents
        .join("Notker")
        .to_str()
        .map(str::to_owned)
        .ok_or("Não foi possível obter a pasta do Notker.".into())
}

#[tauri::command]
pub async fn choose_score_folder(
    app: AppHandle,
    current: Option<String>,
) -> Result<Option<String>, String> {
    let title = match crate::language() {
        "en" => "Notker folder",
        "it" => "Cartella di Notker",
        _ => "Pasta do Notker",
    };
    let mut dialog = app.dialog().file().set_title(title);
    let initial = preferred_score_folder(current.as_deref())
        .ok()
        .flatten()
        .or_else(|| {
            app.path().document_dir().ok().map(|p| {
                let suggested = p.join("Notker");
                if suggested.is_dir() { suggested } else { p }
            })
        });
    if let Some(path) = initial {
        dialog = dialog.set_directory(path);
    }
    let Some(folder) = dialog.blocking_pick_folder() else {
        return Ok(None);
    };
    let path = folder.into_path().map_err(|e| e.to_string())?;
    let path = path.to_str().ok_or("Não foi possível obter a pasta do Notker.")?;
    preferred_score_folder(Some(path))?;
    Ok(Some(path.to_owned()))
}

fn choose_destination(
    app: &AppHandle,
    name: &str,
    extension: &str,
    count: usize,
    preferred: Option<&str>,
) -> Result<Option<PathBuf>, String> {
    let stem = Path::new(name)
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy();
    let mut dialog = app.dialog().file();
    if matches!(extension, "gabc" | "notker" | "gly") {
        let folder = preferred_score_folder(preferred)?
            .or_else(|| app.path().document_dir().ok().and_then(|p| score_folder(&p)));
        if let Some(folder) = folder {
            dialog = dialog.set_directory(folder);
        }
    }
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

/// Uma peça exportada: pelo índice no documento aberto ou, se veio de outro arquivo, pelo texto.
#[derive(Deserialize)]
pub struct Piece {
    title: String,
    index: Option<usize>,
    text: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Export {
    /// Vazio quando a pessoa não informou o nome.
    author: String,
    embed_source: bool,
    pieces: Vec<Piece>,
}

fn origin(export: Export, name: &str, revision: &Revision) -> Result<Origin, String> {
    let titles: Vec<_> = export
        .pieces
        .iter()
        .map(|p| p.title.trim())
        .filter(|t| !t.is_empty())
        .collect();
    let title = titles.join(" · ");
    let count = export.pieces.len();
    let mut sources = Vec::new();
    if export.embed_source {
        for (i, piece) in export.pieces.into_iter().enumerate() {
            let text = match (piece.text, piece.index) {
                (Some(text), _) => text,
                (None, Some(index)) => revision.gabc_source(index)?,
                (None, None) => return Err("Peça inexistente.".into()),
            };
            let file = if count == 1 {
                filename(&Path::new(name).with_extension("gabc"))
            } else {
                piece_name(i, count)
            };
            sources.push((file, text));
        }
    }
    Ok(Origin {
        title,
        author: export.author.trim().into(),
        sources,
    })
}

#[tauri::command]
pub async fn export_score(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
    name: String,
    extension: String,
    data: String,
    origin: Export,
) -> Result<Option<String>, String> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    if !matches!(extension.as_str(), "svg" | "png" | "pdf") {
        return Err("Formato de exportação inválido.".into());
    }
    let bytes = STANDARD.decode(data).map_err(|e| e.to_string())?;
    let revision = editor.lock().unwrap().revision();
    let bytes = provenance::embed(&extension, bytes, &self::origin(origin, &name, &revision)?)?;
    let Some(path) = choose_destination(&app, &name, &extension, 1, None)? else {
        return Ok(None);
    };
    notker::save_bytes(&path, &bytes).map_err(|e| writing(&path, e))?;
    Ok(Some(filename(&path)))
}

/// A numeração segue a ordem da coleção, também em ordem alfabética.
fn piece_name(index: usize, count: usize) -> String {
    let width = count.to_string().len().max(2);
    format!("{:0width$}.gabc", index + 1)
}

fn write_collection(folder: &Path, pieces: &[String]) -> Result<(), String> {
    write_folder(
        folder,
        pieces
            .iter()
            .enumerate()
            .map(|(i, text)| (piece_name(i, pieces.len()), text.as_str())),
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
            ("notker.sty".into(), include_str!("../../latex/notker.sty")),
        ],
    )?;
    Ok(Some(filename(&path)))
}

#[tauri::command]
pub async fn export_gabc_compatible(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
    piece: usize,
    name: String,
    folder: Option<String>,
) -> Result<Option<String>, String> {
    let output = editor.lock().unwrap().revision().write(Format::Gabc)?;
    let gabc = output.files.get(piece).ok_or("Peça inexistente.")?;
    let text = notker::chords::plain_gabc(gabc)?;
    let stem = Path::new(&name).file_stem().and_then(|s| s.to_str()).unwrap_or("notker");
    let Some(path) = choose_destination(&app, &format!("{stem}-gregorio.gabc"), "gabc", 1, folder.as_deref())? else {
        return Ok(None);
    };
    // Nunca substituir o documento com a cópia que perde a semântica.
    let mut file = fs::File::create_new(&path).map_err(|e| writing(&path, e))?;
    if let Err(error) = file.write_all(text.as_bytes()) {
        drop(file);
        let _ = fs::remove_file(&path);
        return Err(error.to_string());
    }
    Ok(Some(filename(&path)))
}

#[derive(Serialize)]
pub struct Saved {
    name: String,
    count: usize,
    path: Option<String>,
}

#[tauri::command]
pub async fn offer_clean(app: AppHandle) -> bool {
    ask_clean(&app, crate::language())
}

fn ask_clean(app: &AppHandle, language: &str) -> bool {
    let (title, question, accept, keep) = match language {
        "en" => (
            "Rhythmic marks",
            "This GABC contains episemata or mora dots. Remove these marks?",
            "Remove marks",
            "Keep",
        ),
        "it" => (
            "Segni ritmici",
            "Il GABC contiene episemi o punti di mora. Rimuovere questi segni?",
            "Rimuovi segni",
            "Mantieni",
        ),
        _ => (
            "Sinais rítmicos",
            "O GABC contém episemas ou moras. Retirar esses sinais?",
            "Retirar sinais",
            "Manter",
        ),
    };
    app.dialog()
        .message(question)
        .title(title)
        .buttons(MessageDialogButtons::OkCancelCustom(
            accept.into(),
            keep.into(),
        ))
        .blocking_show()
}

pub(crate) fn import_chants(app: &AppHandle, sources: &mut [String]) -> Result<bool, String> {
    let mut changes = Vec::new();
    for (index, source) in sources.iter().enumerate() {
        let mut document = Revision::parse(Format::Gabc, source)?;
        let score = document
            .document
            .scores_mut()
            .next()
            .ok_or("Sem partitura")?;
        if crate::clean::clean(
            score,
            crate::clean::Clean {
                episemas: true,
                ictus: true,
                moras: true,
                ..Default::default()
            },
        ) > 0
        {
            changes.push((index, document.gabc_source(0)?));
        }
    }
    if changes.is_empty() || !ask_clean(app, crate::language()) {
        return Ok(false);
    }
    for (index, text) in changes {
        sources[index] = text;
    }
    Ok(true)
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
pub async fn export_collection(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
    name: String,
    folder: Option<String>,
) -> Result<Option<String>, String> {
    let revision = editor.lock().unwrap().revision();
    let output = revision.write(Format::Gabc)?;
    let mut dialog = app
        .dialog()
        .file()
        .set_title("Exportar todos os GABC — nova pasta")
        .set_file_name(format!("{name}-gabc"));
    if let Some(path) = preferred_score_folder(folder.as_deref())?
        .or_else(|| app.path().document_dir().ok().and_then(|p| score_folder(&p)))
    {
        dialog = dialog.set_directory(path);
    }
    let Some(path) = dialog.blocking_save_file() else {
        return Ok(None);
    };
    let folder = path.into_path().map_err(|e| e.to_string())?;
    write_collection(&folder, &output.files)?;
    Ok(Some(filename(&folder)))
}
#[tauri::command]
pub async fn save_score(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
    name: String,
    format: String,
    choose: bool,
    automatic: Option<bool>,
    folder: Option<String>,
) -> Result<Option<Saved>, String> {
    let automatic = automatic.unwrap_or(false);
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
    let current =
        file.filter(|f| !choose && count == 1 && Format::from_path(&f.path) == Some(format));

    let mut messages: Vec<_> = result
        .warnings
        .iter()
        .map(|w| format!("Linha {} — {}", w.line, w.message))
        .collect();
    if converted && current.is_some() {
        messages.push("O arquivo original não está em UTF-8 e será convertido.".into());
    }
    if automatic {
        auto_destination(current.as_ref(), &messages, &accepted)?;
    } else if messages.iter().any(|m| !accepted.contains(m))
        && !confirm(
            &app,
            "Avisos ao salvar",
            messages.join("\n"),
            "Salvar mesmo assim",
        )
    {
        return Ok(None);
    }

    let direct = current.is_some();
    let overwrite_external = !automatic && current.as_ref().is_some_and(OnDisk::changed);
    let path = if let Some(file) = &current {
        if overwrite_external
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
        file.path.clone()
    } else {
        let Some(path) = choose_destination(&app, &name, format.extension(), count, folder.as_deref())? else {
            return Ok(None);
        };
        path
    };
    // Não marque nem escreva uma revisão antiga se outro comando mudou o documento
    // enquanto o destino/avisos eram escolhidos. O fluxo automático não abre diálogos.
    let mut editor = editor.lock().unwrap();
    if !std::sync::Arc::ptr_eq(&editor.revision(), &document) {
        return Err("A partitura mudou durante o salvamento.".into());
    }
    let written = if count == 1 {
        let bytes = result.files[0].as_bytes();
        // Um link simbólico continua apontando para o arquivo, que recebe o conteúdo novo.
        let target = if let Some(file) = current.as_ref().filter(|_| !overwrite_external) {
            // A mesma verificação final vale também para Salvar manual, a
            // menos que a pessoa tenha acabado de autorizar a substituição.
            save_unchanged(file, bytes)?
        } else {
            let target = if direct { resolve(&path) } else { path.clone() };
            notker::save_bytes(&target, bytes).map_err(|e| writing(&target, e))?;
            target
        };
        let written = OnDisk::written(path.clone(), &target, bytes);
        recent::remember(&app, &path);
        Some(written)
    } else {
        write_collection(&path, &result.files)?;
        None
    };
    editor.mark_saved(document);
    editor.accepted = messages;
    editor.file = written;
    if count == 1 {
        editor.converted = false;
    }
    Ok(Some(Saved {
        name: filename(&path),
        count,
        path: (count == 1)
            .then(|| path.to_str().map(str::to_owned))
            .flatten(),
    }))
}

fn resolve(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drop_accepts_one_supported_file_and_ignores_internal_drags() {
        let dir = std::env::temp_dir().join(format!("notker-drop-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let score = dir.join("partitura.GABC");
        let image = dir.join("imagem.pdf");
        let other = dir.join("outro.txt");
        for path in [&score, &image, &other] {
            fs::write(path, "%%\n(c4) A(g) (::)\n").unwrap();
        }
        assert_eq!(dropped_path(&[]), Ok(None));
        assert_eq!(dropped_path(std::slice::from_ref(&score)), Ok(Some(score.clone())));
        assert_eq!(dropped_path(std::slice::from_ref(&image)), Ok(Some(image.clone())));
        assert!(dropped_path(&[score, image]).is_err());
        assert!(dropped_path(&[other]).is_err());
        assert!(dropped_path(std::slice::from_ref(&dir)).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn creates_the_score_folder_once_and_keeps_its_contents() {
        let dir = std::env::temp_dir().join(format!("notker-documents-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let folder = score_folder(&dir).unwrap();
        assert_eq!(folder, dir.join("Notker"));
        let saved = folder.join("teste.gabc");
        fs::write(&saved, "teste").unwrap();
        assert_eq!(score_folder(&dir).unwrap(), folder);
        assert_eq!(fs::read_to_string(&saved).unwrap(), "teste");
        assert!(score_folder(&saved).is_none());
        fs::remove_file(saved).unwrap();
        fs::remove_dir(folder).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn preferred_folder_does_not_create_or_move_documents() {
        let dir = std::env::temp_dir().join(format!("notker-preferred-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        assert_eq!(preferred_score_folder(dir.to_str()), Ok(Some(dir.clone())));
        let missing = dir.join("missing");
        assert!(preferred_score_folder(missing.to_str()).is_err());
        assert!(!missing.exists());
        assert!(preferred_score_folder(Some("relative")).is_err());
        assert_eq!(preferred_score_folder(Some("")), Ok(None));
        assert_eq!(preferred_score_folder(None), Ok(None));
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn opens_export_formats_and_scans_as_media() {
        let media: std::collections::HashMap<_, _> = media_types().collect();
        for ext in provenance::EXTENSIONS {
            assert!(media.contains_key(ext));
        }
        assert_eq!(media["pdf"], "application/pdf");
        assert_eq!(media["jpg"], "image/jpeg");
        assert_eq!(media["tif"], "image/tiff");
        assert!(!media.contains_key("gabc"));
    }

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
        assert_eq!(
            named("Kyrie VIII. De Angelis").unwrap(),
            "Kyrie VIII. De Angelis.gabc"
        );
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
    fn the_origin_keeps_the_order_and_only_what_was_allowed() {
        let revision = Revision::parse(Format::Gabc, "name: A;\n%%\n(c4) A(g)\n").unwrap();
        let export = |embed_source, count: usize| Export {
            author: " Ana ".into(),
            embed_source,
            pieces: vec![
                Piece {
                    title: "B".into(),
                    index: None,
                    text: Some("%%\n(c4) B(h)\n".into()),
                },
                Piece {
                    title: "A".into(),
                    index: Some(0),
                    text: None,
                },
            ]
            .split_off(2 - count),
        };
        let both = origin(export(true, 2), "Missa.gabc", &revision).unwrap();
        assert_eq!(
            (both.title.as_str(), both.author.as_str()),
            ("B · A", "Ana")
        );
        assert_eq!(
            both.sources[0],
            ("01.gabc".into(), "%%\n(c4) B(h)\n".into())
        );
        assert_eq!(
            both.sources[1],
            ("02.gabc".into(), revision.gabc_source(0).unwrap())
        );
        let one = origin(export(true, 1), "Missa.gabc", &revision).unwrap();
        assert_eq!(one.sources[0].0, "Missa.gabc");
        assert!(
            origin(export(false, 2), "Missa.gabc", &revision)
                .unwrap()
                .sources
                .is_empty()
        );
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
        let (file, _) = OnDisk::read(path.clone()).unwrap();
        assert!(!file.changed());
        fs::write(&path, "%%\n(c4) A(g) B(h)").unwrap();
        assert!(file.changed());
        fs::remove_file(&path).unwrap();
        assert!(file.changed());
    }

    #[test]
    fn automatic_save_requires_an_existing_file_and_accepted_warnings() {
        let path = std::env::temp_dir().join(format!(
            "notker-auto-destination-{}.gabc",
            std::process::id()
        ));
        fs::write(&path, "%%\n(c4) A(g)").unwrap();
        let (file, _) = OnDisk::read(path.clone()).unwrap();
        let messages = vec!["Primeira gravação converte a codificação".to_string()];
        assert_eq!(
            auto_destination(None, &messages, &[]).err().unwrap(),
            AUTO_DESTINATION
        );
        assert_eq!(
            auto_destination(Some(&file), &messages, &[]).err().unwrap(),
            AUTO_WARNINGS
        );
        assert!(auto_destination(Some(&file), &messages, &messages).is_ok());
        fs::remove_file(&path).unwrap();
        assert_eq!(
            auto_destination(Some(&file), &[], &[]).err().unwrap(),
            AUTO_CONFLICT
        );
        assert!(!path.exists());
    }

    #[test]
    fn automatic_save_keeps_external_content_even_with_the_same_size_and_timestamp() {
        let path =
            std::env::temp_dir().join(format!("notker-auto-content-{}.gabc", std::process::id()));
        let first = b"%%\n(c4) A(g)";
        let second = b"%%\n(c4) A(h)";
        let external = b"%%\n(c4) A(i)";
        fs::write(&path, first).unwrap();
        let (file, _) = OnDisk::read(path.clone()).unwrap();
        let target = save_unchanged(&file, second).unwrap();
        assert_eq!(fs::read(&path).unwrap(), second);
        let saved = OnDisk::written(path.clone(), &target, second);
        assert!(!saved.changed());
        // Mesmo tamanho e timestamp: a comparação do conteúdo precisa detectar a troca.
        let stamp = saved.stamp.unwrap();
        fs::write(&path, external).unwrap();
        fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_times(std::fs::FileTimes::new().set_modified(stamp.0))
            .unwrap();
        assert_eq!(OnDisk::stamp(&path), saved.stamp);
        assert!(saved.changed());
        assert_eq!(save_unchanged(&saved, first).unwrap_err(), AUTO_CONFLICT);
        assert_eq!(fs::read(&path).unwrap(), external);
        fs::remove_file(&path).unwrap();
        assert_eq!(save_unchanged(&saved, first).unwrap_err(), AUTO_CONFLICT);
        assert!(!path.exists());
    }

    #[cfg(unix)]
    #[test]
    fn automatic_save_does_not_follow_a_retargeted_symlink() {
        use std::os::unix::fs::symlink;
        let dir = std::env::temp_dir().join(format!("notker-auto-link-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.gabc");
        let b = dir.join("b.gabc");
        let link = dir.join("link.gabc");
        let original = b"%%\n(c4) A(g)";
        fs::write(&a, original).unwrap();
        fs::write(&b, original).unwrap();
        symlink(&a, &link).unwrap();
        let (file, _) = OnDisk::read(link.clone()).unwrap();
        fs::remove_file(&link).unwrap();
        symlink(&b, &link).unwrap();
        assert_eq!(
            save_unchanged(&file, b"%%\n(c4) A(h)").unwrap_err(),
            AUTO_CONFLICT
        );
        assert_eq!(fs::read(a).unwrap(), original);
        assert_eq!(fs::read(b).unwrap(), original);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_second_launch_resolves_the_file_from_its_own_folder() {
        let args = |list: &[&str]| list.iter().map(OsString::from).collect::<Vec<_>>();
        let incoming = Incoming::from_args(args(&["notker"]), Path::new("/a"));
        assert!(incoming.0.lock().unwrap().is_none());
        incoming.replace(Incoming::from_args(
            args(&["notker", "x.gabc"]),
            Path::new("/a"),
        ));
        incoming.replace(Incoming::from_args(args(&["notker"]), Path::new("/b")));
        assert_eq!(
            *incoming.0.lock().unwrap(),
            Some(PathBuf::from("/a/x.gabc"))
        );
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
