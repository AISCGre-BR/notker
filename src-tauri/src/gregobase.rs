//! Busca no GregoBase. A base do dia é baixada quando há conexão, e as três
//! últimas cópias ficam no disco para quando não houver.

use crate::clean::{Clean, clean};
use crate::editor::SharedEditor;
use crate::files::Opened;
use notker::document::{Format, Revision};
use notker_render::{Engraving, Page, preview_with_count};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Manager, State};

const URL: &str = "https://gregobase.net/downloads/";
const DUMP: &str = "gregobase.json.gz";
const KEEP: usize = 3;
const LIMIT: u64 = 64 * 1024 * 1024;

#[derive(Deserialize)]
struct Index {
    generated: String,
    files: Vec<IndexFile>,
}
#[derive(Deserialize)]
struct IndexFile {
    path: String,
    sha256: String,
}

#[derive(Deserialize)]
struct Dump {
    chants: Vec<Chant>,
}
#[derive(Deserialize)]
struct Chant {
    id: u64,
    incipit: Option<String>,
    usage_label: Option<String>,
    mode: Option<String>,
    version: Option<String>,
    transcriber: Option<String>,
    duplicate_of: Option<i64>,
    #[serde(default)]
    sources: Vec<Source>,
    gabc: Option<Gabc>,
}
#[derive(Deserialize)]
struct Source {
    title: Option<String>,
    year: Option<i64>,
    page: Option<String>,
}
#[derive(Deserialize)]
struct Gabc {
    elements: Vec<Element>,
}
#[derive(Deserialize)]
struct Element {
    r#type: String,
    content: Option<String>,
}

pub struct Base {
    chants: Vec<Chant>,
    usages: Vec<String>,
    /// Data de geração da cópia, AAAA-MM-DD.
    date: String,
    /// Preenchido quando não foi possível atualizar.
    warning: Option<String>,
    checked: u64,
}

#[derive(Default)]
pub struct Cache(Mutex<Option<Arc<Base>>>);

#[derive(Serialize)]
pub struct Hit {
    id: u64,
    incipit: String,
    usage: String,
    mode: String,
    version: String,
    source: String,
    nabc: bool,
}

#[derive(Serialize)]
pub struct Found {
    date: String,
    warning: Option<String>,
    total: usize,
    hits: Vec<Hit>,
    usages: Vec<String>,
}

fn today() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400)
}

fn get(url: &str) -> Result<Vec<u8>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(8)))
        .timeout_global(Some(Duration::from_secs(120)))
        .user_agent("Notker")
        .build()
        .into();
    agent
        .get(url)
        .call()
        .and_then(|response| response.into_body().with_config().limit(LIMIT).read_to_vec())
        .map_err(|e| e.to_string())
}

fn hash(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

fn parse(data: &[u8]) -> Result<Vec<Chant>, String> {
    let mut json = Vec::new();
    flate2::read::GzDecoder::new(data)
        .take(4 * LIMIT)
        .read_to_end(&mut json)
        .map_err(|e| e.to_string())?;
    let dump: Dump = serde_json::from_slice(&json).map_err(|e| e.to_string())?;
    if dump.chants.is_empty() {
        return Err("a base veio vazia".into());
    }
    Ok(dump.chants)
}

/// Cópias guardadas, da mais nova para a mais antiga.
fn backups(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut found: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let date = name.strip_prefix("gregobase-")?.strip_suffix(".json.gz")?;
            Some((date.to_string(), entry.path()))
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found
}

/// Guarda a base do dia, se ainda não houver, e mantém só as três últimas.
fn update(dir: &Path, fetch: impl Fn(&str) -> Result<Vec<u8>, String>) -> Result<(), String> {
    let index: Index = serde_json::from_slice(&fetch(&format!("{URL}index.json"))?)
        .map_err(|e| format!("índice inválido: {e}"))?;
    let expected = index
        .files
        .iter()
        .find(|f| f.path == DUMP)
        .ok_or("o índice não lista a base")?;
    let date = index
        .generated
        .get(..10)
        .filter(|d| d.bytes().all(|b| b.is_ascii_digit() || b == b'-'))
        .ok_or("data inválida no índice")?;
    let same = backups(dir)
        .first()
        .and_then(|(_, path)| fs::read(path).ok())
        .is_some_and(|data| hash(&data) == expected.sha256);
    if same {
        return Ok(());
    }
    let data = fetch(&format!("{URL}{DUMP}"))?;
    if hash(&data) != expected.sha256 {
        return Err("o arquivo baixado não confere com o índice".into());
    }
    parse(&data)?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    // A troca por renomeação evita uma cópia pela metade.
    let partial = dir.join("baixando.tmp");
    fs::write(&partial, &data).map_err(|e| e.to_string())?;
    fs::rename(&partial, dir.join(format!("gregobase-{date}.json.gz")))
        .map_err(|e| e.to_string())?;
    for (_, old) in backups(dir).into_iter().skip(KEEP) {
        let _ = fs::remove_file(old);
    }
    Ok(())
}

fn load(dir: &Path, fetch: impl Fn(&str) -> Result<Vec<u8>, String>) -> Result<Base, String> {
    let failure = update(dir, fetch).err();
    // Se a cópia mais nova estiver estragada, tente a anterior.
    for (date, path) in backups(dir) {
        if let Ok(chants) = fs::read(&path).map_err(|e| e.to_string()).and_then(|d| parse(&d)) {
            let warning = failure.map(|e| format!("Sem atualizar ({e}). Usando a cópia salva."));
            let usages = chants
                .iter()
                .filter(|c| c.duplicate_of.is_none() && c.gabc.is_some())
                .filter_map(|c| c.usage_label.as_deref())
                .filter(|label| !label.is_empty())
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .map(str::to_owned)
                .collect();
            return Ok(Base {
                usages,
                chants,
                date,
                warning,
                checked: today(),
            });
        }
    }
    Err(format!(
        "Não há cópia do GregoBase salva e não foi possível baixar{}",
        failure.map_or(String::from("."), |e| format!(": {e}"))
    ))
}

fn folder(app: &AppHandle) -> Result<PathBuf, String> {
    let data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(data.join("gregobase"))
}

/// Apaga só as cópias da base, e nada mais que esteja na pasta.
fn remove_backups(dir: &Path) -> Result<(), String> {
    for (_, path) in backups(dir) {
        fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Volta ao estado da primeira abertura: esquece os recentes e, se pedido, a base de cantos.
#[tauri::command]
pub async fn reset_memory(app: AppHandle, chants: bool) -> Result<(), String> {
    if chants {
        let cache = app.state::<Cache>();
        let mut current = cache.0.lock().unwrap();
        remove_backups(&folder(&app)?)?;
        *current = None;
    }
    crate::recent::clear(&app).map_err(|e| e.to_string())
}

fn base(app: &AppHandle, refresh: bool) -> Result<Arc<Base>, String> {
    let cache = app.state::<Cache>();
    let mut current = cache.0.lock().unwrap();
    if let Some(base) = current.as_ref()
        && !refresh
        && base.checked == today()
    {
        return Ok(base.clone());
    }
    let dir = folder(app)?;
    let loaded = Arc::new(load(&dir, get)?);
    *current = Some(loaded.clone());
    Ok(loaded)
}

/// Minúsculas, sem acentos e sem ligaduras, para "caeli" achar "Cǽli".
fn fold(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'ā' | 'ă' => out.push('a'),
            'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ĕ' => out.push('e'),
            'í' | 'ì' | 'î' | 'ï' | 'ī' | 'ĭ' => out.push('i'),
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ō' | 'ŏ' => out.push('o'),
            'ú' | 'ù' | 'û' | 'ü' | 'ū' | 'ŭ' => out.push('u'),
            'ý' | 'ÿ' => out.push('y'),
            'ç' => out.push('c'),
            'æ' | 'ǽ' | 'ǣ' | 'œ' => out.push_str(if c == 'œ' { "oe" } else { "ae" }),
            '\u{300}'..='\u{36f}' => {}
            c => out.push(c),
        }
    }
    out
}

fn music(chant: &Chant) -> Option<String> {
    let parts: Vec<_> = chant
        .gabc
        .as_ref()?
        .elements
        .iter()
        .filter(|e| e.r#type == "gabc")
        .filter_map(|e| e.content.as_deref())
        .collect();
    (!parts.is_empty()).then(|| parts.join("\n").replace("\r\n", "\n"))
}

/// Procura um campo depois de `|` dentro dos parênteses da música.
fn has_nabc(body: &str) -> bool {
    let mut inside = false;
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        match c {
            '$' => drop(chars.next()),
            '(' => inside = true,
            ')' => inside = false,
            '|' if inside => return true,
            _ => (),
        }
    }
    false
}

fn source(chant: &Chant) -> String {
    chant.sources.first().map_or(String::new(), book)
}

fn book(s: &Source) -> String {
    let mut text = s.title.clone().unwrap_or_default();
    if let Some(year) = s.year {
        text += &format!(" ({year})");
    }
    if let Some(page) = &s.page {
        text += &format!(", p. {page}");
    }
    text
}

/// `mode` vai de "1" a "8". "outro" reúne os tons especiais e os cantos sem modo; vazio aceita todos.
fn in_mode(chant: &Chant, mode: &str) -> bool {
    let own = chant.mode.as_deref().unwrap_or_default().trim();
    let numbered = matches!(own.as_bytes(), [b'1'..=b'8']);
    match mode {
        "" => true,
        "outro" => !numbered,
        _ => own == mode,
    }
}

#[cfg(test)]
fn search(chants: &[Chant], query: &str, mode: &str) -> (usize, Vec<Hit>) {
    search_filtered(chants, query, mode, "", "")
}

fn search_filtered(
    chants: &[Chant],
    query: &str,
    mode: &str,
    notation: &str,
    usage: &str,
) -> (usize, Vec<Hit>) {
    let query = fold(query.trim());
    let words: Vec<_> = query.split_whitespace().collect();
    if words.is_empty() && mode.is_empty() && notation.is_empty() && usage.is_empty() {
        return (0, Vec::new());
    }
    type Candidate<'a> = (bool, bool, String, &'a Chant, String);
    let mut found: Vec<Candidate<'_>> = chants
        .iter()
        .filter(|c| c.duplicate_of.is_none() && c.gabc.is_some() && in_mode(c, mode))
        .filter(|c| usage.is_empty() || c.usage_label.as_deref() == Some(usage))
        .filter_map(|c| {
            let title = fold(c.incipit.as_deref().unwrap_or_default());
            let all = fold(&format!(
                "{title} {} {} {}",
                c.usage_label.as_deref().unwrap_or_default(),
                c.version.as_deref().unwrap_or_default(),
                c.id
            ));
            // O que não está no canto precisa estar em um dos livros, e o resultado mostra esse livro.
            let rest: Vec<_> = words.iter().filter(|w| !all.contains(**w)).collect();
            let place = if rest.is_empty() {
                source(c)
            } else {
                book(c.sources.iter().find(|s| {
                    let year = s.year.map(|y| y.to_string()).unwrap_or_default();
                    let text = fold(&format!("{} {year}", s.title.as_deref().unwrap_or_default()));
                    rest.iter().all(|w| text.contains(**w))
                })?)
            };
            if !notation.is_empty() && has_nabc(&music(c)?) != (notation == "nabc") {
                return None;
            }
            Some((!title.starts_with(&query), !rest.is_empty(), title, c, place))
        })
        .collect();
    // Só os cem primeiros entram na resposta, mesmo numa busca sem título.
    let total = found.len();
    let rank = |a: &Candidate<'_>, b: &Candidate<'_>| {
        (a.0, a.1, &a.2, a.3.id).cmp(&(b.0, b.1, &b.2, b.3.id))
    };
    if total > 100 {
        found.select_nth_unstable_by(100, rank);
        found.truncate(100);
    }
    found.sort_by(rank);
    let hits = found
        .into_iter()
        .map(|(_, _, _, c, source)| {
            let body = music(c).unwrap_or_default();
            Hit {
                id: c.id,
                incipit: c.incipit.clone().unwrap_or_default(),
                usage: c.usage_label.clone().unwrap_or_default(),
                mode: c.mode.clone().unwrap_or_default(),
                version: c.version.clone().unwrap_or_default(),
                source,
                nabc: has_nabc(&body),
            }
        })
        .collect();
    (total, hits)
}

/// A base traz só a música: monte o cabeçalho com os dados do registro.
fn score(chant: &Chant) -> Result<String, String> {
    let body = music(chant).ok_or("Este registro não tem GABC.")?;
    let mut text = String::new();
    for (name, value) in [
        ("name", chant.incipit.clone()),
        ("office-part", chant.usage_label.clone()),
        ("mode", chant.mode.clone()),
        ("book", Some(source(chant))),
        ("transcriber", chant.transcriber.clone()),
    ] {
        if let Some(value) = value.filter(|v| !v.trim().is_empty()) {
            let value = value.replace([';', '\r', '\n'], " ");
            text += &format!("{name}: {value};\n");
        }
    }
    // A base omite este cabeçalho. Os cantos dela alternam música e uma linha
    // NABC; sem a declaração, as notas seguintes seriam lidas como NABC.
    if has_nabc(&body) {
        text += "nabc-lines: 1;\n";
    }
    Ok(format!("{text}%%\n{body}\n"))
}

#[tauri::command]
pub async fn gregobase_search(
    app: AppHandle,
    query: String,
    mode: String,
    refresh: bool,
    notation: Option<String>,
    usage: Option<String>,
) -> Result<Found, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let base = base(&app, refresh)?;
        let filter = match notation.as_deref() {
            Some(filter @ ("nabc" | "plain")) => filter,
            _ => "",
        };
        let (total, hits) = search_filtered(
            &base.chants,
            &query,
            &mode,
            filter,
            usage.as_deref().unwrap_or_default(),
        );
        Ok(Found {
            usages: base.usages.clone(),
            date: base.date.clone(),
            warning: base.warning.clone(),
            total,
            hits,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// O canto sem os sinais recusados. A versão limpa passa a ser o original.
fn revision(chant: &Chant, options: Clean) -> Result<Revision, String> {
    let mut revision = Revision::parse(Format::Gabc, &score(chant)?)?;
    let score = revision.document.scores_mut().next();
    if score.is_some_and(|score| clean(score, options) > 0) {
        revision = Revision::parse(Format::Gabc, &revision.gabc_source(0)?)?;
    }
    Ok(revision)
}

fn preview(chant: &Chant, options: Clean) -> Result<(String, usize), String> {
    let pages = Page::for_document(&revision(chant, options)?.document);
    pages
        .first()
        .and_then(|page| preview_with_count(page, &Engraving::default()))
        .ok_or_else(|| "Este registro não tem música.".into())
}

/// Primeira pauta do canto, em SVG.
#[tauri::command]
pub async fn gregobase_preview(
    app: AppHandle,
    id: u64,
    clean: Clean,
) -> Result<(String, usize), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let base = base(&app, false)?;
        let chant = base.chants.iter().find(|c| c.id == id);
        preview(chant.ok_or("Canto não encontrado.")?, clean)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Acrescenta o canto do GregoBase a um grupo do projeto aberto.
#[tauri::command]
pub async fn project_add_gregobase(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
    group: usize,
    id: u64,
    clean: Clean,
) -> Result<crate::editor::View, String> {
    let before = editor.lock().unwrap().revision();
    let source = tauri::async_runtime::spawn_blocking(move || {
        let base = base(&app, false)?;
        let chant = base.chants.iter().find(|c| c.id == id);
        revision(chant.ok_or("Canto não encontrado.")?, clean)
            .map_err(|e| format!("O Notker ainda não lê este canto: {e}"))?
            .gabc_source(0)
    })
    .await
    .map_err(|e| e.to_string())??;
    crate::project::append(&editor, &before, group, vec![source])
}

#[tauri::command]
pub async fn gregobase_open(
    app: AppHandle,
    editor: State<'_, SharedEditor>,
    id: u64,
    clean: Clean,
) -> Result<Opened, String> {
    let base = tauri::async_runtime::spawn_blocking(move || base(&app, false))
        .await
        .map_err(|e| e.to_string())??;
    let chant = base
        .chants
        .iter()
        .find(|c| c.id == id)
        .ok_or("Canto não encontrado.")?;
    let document = revision(chant, clean)
        .map_err(|e| format!("O Notker ainda não lê este canto: {e}"))?;
    let title: String = chant
        .incipit
        .as_deref()
        .unwrap_or("GregoBase")
        .chars()
        .map(|c| if r#"/\:*?"<>|"#.contains(c) { '-' } else { c })
        .collect();
    let view = editor.lock().unwrap().load(document);
    Ok(Opened::new(format!("{title}.gabc"), "gabc", view))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn dump(incipit: &str) -> Vec<u8> {
        let json = format!(
            r#"{{"chants":[{{"id":1,"incipit":"{incipit}","mode":"8","duplicate_of":null,
            "gabc":{{"elements":[{{"type":"gabc","content":"(c4) A(g) (::)"}}]}}}}]}}"#
        );
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), Default::default());
        gz.write_all(json.as_bytes()).unwrap();
        gz.finish().unwrap()
    }

    fn site(day: u32) -> impl Fn(&str) -> Result<Vec<u8>, String> {
        move |url| {
            let data = dump(&format!("Cǽli {day}"));
            Ok(if url.ends_with("index.json") {
                format!(
                    r#"{{"generated":"2026-01-0{day}T00:00:00Z","files":[{{"path":"{DUMP}","sha256":"{}"}}]}}"#,
                    hash(&data)
                )
                .into_bytes()
            } else {
                data
            })
        }
    }

    #[test]
    fn a_reset_removes_only_the_saved_dumps() {
        let dir = std::env::temp_dir().join(format!("notker-reset-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("gregobase-2026-12-28.json.gz"), "x").unwrap();
        fs::write(dir.join("meu-canto.gabc"), "x").unwrap();
        remove_backups(&dir).unwrap();
        assert!(backups(&dir).is_empty());
        assert!(dir.join("meu-canto.gabc").exists());
        fs::remove_dir_all(&dir).unwrap();
        remove_backups(&dir).unwrap();
    }

    #[test]
    fn keeps_three_copies_and_works_offline() {
        let dir = std::env::temp_dir().join(format!("notker-gb-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let offline = |_: &str| Err("sem rede".to_string());
        assert!(load(&dir, offline).is_err());
        for day in 1..=5 {
            assert!(load(&dir, site(day)).unwrap().warning.is_none());
        }
        let dates: Vec<_> = backups(&dir).into_iter().map(|b| b.0).collect();
        assert_eq!(dates, ["2026-01-05", "2026-01-04", "2026-01-03"]);
        fs::write(&backups(&dir)[0].1, "estragado").unwrap();
        let base = load(&dir, offline).unwrap();
        assert_eq!(base.date, "2026-01-04");
        assert!(base.warning.is_some());
        let (total, hits) = search(&base.chants, "caeli", "");
        assert_eq!((total, hits[0].id), (1, 1));
        assert!(Revision::parse(Format::Gabc, &score(&base.chants[0]).unwrap()).is_ok());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn finds_by_book_and_mode() {
        let chants: Vec<Chant> = serde_json::from_str(
            r#"[
            {"id":1,"incipit":"Kyrie XI","mode":"1","gabc":{"elements":[]},
             "sources":[{"title":"Graduale Romanum","year":1961,"page":"46"},{"title":"The Liber Usualis","year":1961}]},
            {"id":2,"incipit":"Kyrie VIII","mode":"5","gabc":{"elements":[]},
             "sources":[{"title":"Graduale simplex","year":1975}]},
            {"id":3,"incipit":"Kyrie ad libitum","gabc":{"elements":[]}},
            {"id":4,"incipit":"Liber generationis","mode":"p","gabc":{"elements":[]}}]"#,
        )
        .unwrap();
        let ids = |query: &str, mode: &str| -> Vec<u64> {
            search(&chants, query, mode).1.iter().map(|h| h.id).collect()
        };
        assert_eq!(ids("kyrie", ""), [3, 2, 1]);
        assert_eq!(ids("kyrie", "5"), [2]);
        assert_eq!(ids("kyrie", "outro"), [3]);
        assert_eq!(ids("", "1"), [1]);
        assert!(ids("", "").is_empty());
        // O que está no canto vem antes do que só está no livro, e o livro achado é o que aparece.
        assert_eq!(ids("liber", ""), [4, 1]);
        assert_eq!(search(&chants, "kyrie usualis", "").1[0].source, "The Liber Usualis (1961)");
        assert_eq!(search(&chants, "kyrie xi", "").1[0].source, "Graduale Romanum (1961), p. 46");
        // Os termos do livro precisam estar no mesmo livro.
        assert!(ids("kyrie usualis simplex", "").is_empty());
    }

    #[test]
    fn keeps_the_first_hundred_in_rank_order() {
        let chants: Vec<Chant> = (1..=205)
            .rev()
            .map(|id| {
                serde_json::from_value(serde_json::json!({
                    "id": id, "incipit": "Teste", "usage_label": "Hymnus", "gabc": {"elements":[]}
                }))
                .unwrap()
            })
            .collect();
        let (total, hits) = search(&chants, "teste", "");
        assert_eq!(total, 205);
        assert_eq!(search_filtered(&chants, "", "", "", "Hymnus").0, 205);
        assert_eq!(search_filtered(&chants, "", "", "", "Psalmus").0, 0);
        assert_eq!(hits.len(), 100);
        assert!(hits.iter().zip(1..=100).all(|(hit, id)| hit.id == id));
    }

    #[test]
    fn declares_nabc_and_previews_it() {
        let chant = |body: &str| Chant {
            gabc: Some(Gabc {
                elements: vec![Element {
                    r#type: "gabc".into(),
                    content: Some(body.into()),
                }],
            }),
            incipit: Some("Teste".into()),
            ..serde_json::from_str(r#"{"id":1}"#).unwrap()
        };
        let plain = chant("(c4) A<v>|</v>(g) (::)");
        let marked = chant("(c4) A(g|vi|h|ta) (::)");
        assert!(!search(std::slice::from_ref(&plain), "teste", "").1[0].nabc);
        assert!(search(std::slice::from_ref(&marked), "teste", "").1[0].nabc);
        assert_eq!(
            search_filtered(std::slice::from_ref(&plain), "", "", "nabc", "").0,
            0
        );
        assert_eq!(
            search_filtered(std::slice::from_ref(&marked), "", "", "nabc", "").0,
            1
        );
        assert_eq!(preview(&plain, Clean::default()).unwrap().1, 1);
        assert!(!score(&plain).unwrap().contains("nabc-lines"));
        let document = Format::Gabc.parse(&score(&marked).unwrap()).unwrap();
        assert_eq!(document.scores().next().unwrap().notes().count(), 2);
        assert!(
            preview(&marked, Clean::default())
                .unwrap()
                .0
                .contains("gregall")
        );
    }

    /// `GREGOBASE=caminho cargo test -p notker-desktop -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn reads_the_real_dump() {
        let chants = parse(&fs::read(std::env::var("GREGOBASE").unwrap()).unwrap()).unwrap();
        let (mut total, mut drawn, mut largest) = (0, 0, 0);
        let mut slowest = Duration::ZERO;
        let mut failed = Vec::new();
        for chant in chants.iter().filter(|c| c.gabc.is_some() && c.duplicate_of.is_none()) {
            let Ok(text) = score(chant) else { continue };
            total += 1;
            if let Err(e) = Revision::parse(Format::Gabc, &text) {
                failed.push((chant.id, e));
                continue;
            }
            let start = std::time::Instant::now();
            match preview(chant, Clean::default()) {
                Ok((svg, _)) => {
                    assert!(!svg.contains("NaN") && !svg.contains("inf\""), "{}", chant.id);
                    drawn += 1;
                    largest = largest.max(svg.len());
                }
                Err(e) => println!("sem prévia: {} {e}", chant.id),
            }
            slowest = slowest.max(start.elapsed());
        }
        // Retirar os sinais não pode perder notas nem deixar indicações para trás.
        let all = Clean {
            episemas: true,
            heights: true,
            ictus: true,
            moras: true,
            repeats: true,
            stars: true,
            breaks: Some('Z'),
        };
        for chant in chants.iter().filter(|c| c.gabc.is_some() && c.duplicate_of.is_none()) {
            let Ok(original) = revision(chant, Clean::default()) else { continue };
            let mut cleaned = revision(chant, all).unwrap();
            let count = |r: &Revision| r.document.scores().flat_map(|s| s.notes()).count();
            assert_eq!(count(&original), count(&cleaned), "{}", chant.id);
            let score = cleaned.document.scores_mut().next().unwrap();
            let music = |s: &notker::music::Score| {
                s.groups.iter().map(|g| g.notation() + " ").collect::<String>()
            };
            let before = music(score);
            if clean(score, all) != 0 {
                println!("segunda passada em {}: {before}\n{}", chant.id, music(score));
            }
            for lyric in score.groups.iter().filter_map(|g| g.lyric.as_deref()) {
                if lyric.contains('*') || lyric.contains("ij.") {
                    println!("restou em {}: {lyric}", chant.id);
                }
            }
        }
        println!("{} de {total} não abriram: {:?}", failed.len(), &failed[..failed.len().min(8)]);
        println!("{drawn} prévias; maior: {largest} bytes; mais lenta: {slowest:?}");
    }

    /// Como o anterior, mas só da busca, em segundos.
    #[test]
    #[ignore]
    fn searches_the_real_dump() {
        let chants = parse(&fs::read(std::env::var("GREGOBASE").unwrap()).unwrap()).unwrap();
        for (query, mode) in [
            ("puer natus", ""),
            ("puer natus", "7"),
            ("puer natus graduale romanum", ""),
            ("", "8"),
            ("kyrie", "outro"),
        ] {
            let start = std::time::Instant::now();
            let (total, hits) = search(&chants, query, mode);
            assert!(total > 0, "{query} {mode}");
            let first = &hits[0];
            println!(
                "{query:?} modo {mode:?}: {total} em {:?}; {} · {} · {}",
                start.elapsed(), first.incipit, first.mode, first.source
            );
        }
        let all = search(&chants, "puer natus", "").0;
        assert!(search(&chants, "puer natus", "7").0 < all);
        assert!(search(&chants, "puer natus graduale romanum", "").0 < all);
    }
}
