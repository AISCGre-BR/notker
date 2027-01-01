//! Importa os ZIPs do Notker antigo em memória. Os nomes internos nunca viram caminhos no disco.
use flate2::read::DeflateDecoder;
use notker::document::{ProjectFile, ProjectGroup};
use serde::Deserialize;
use std::{collections::HashMap, io::Read};

const INVALID: &str = "Arquivo .notker antigo incompleto ou inválido.";
const LIMIT: usize = 64 * 1024 * 1024;

fn number(data: &[u8], offset: usize, len: usize) -> Result<usize, String> {
    let bytes = data.get(offset..offset + len).ok_or(INVALID)?;
    Ok(bytes.iter().rev().fold(0, |n, b| n * 256 + usize::from(*b)))
}

// O empacotador antigo usa ZIP32 com entradas armazenadas ou DEFLATE.
// Leia o índice central: no modo streaming, o cabeçalho local omite os tamanhos.
fn unzip(data: &[u8]) -> Result<HashMap<String, String>, String> {
    let end = data
        .windows(4)
        .rposition(|s| s == b"PK\x05\x06")
        .ok_or(INVALID)?;
    let mut at = number(data, end + 16, 4)?;
    let count = number(data, end + 10, 2)?;
    let mut files = HashMap::new();
    let mut remaining = LIMIT;
    for _ in 0..count {
        if data.get(at..at + 4) != Some(b"PK\x01\x02") {
            return Err(INVALID.into());
        }
        let method = number(data, at + 10, 2)?;
        let checksum = number(data, at + 16, 4)?;
        let size = number(data, at + 20, 4)?;
        let length = number(data, at + 24, 4)?;
        let name_len = number(data, at + 28, 2)?;
        let local = number(data, at + 42, 4)?;
        let name = std::str::from_utf8(data.get(at + 46..at + 46 + name_len).ok_or(INVALID)?)
            .map_err(|_| INVALID)?;
        at += 46 + name_len + number(data, at + 30, 2)? + number(data, at + 32, 2)?;
        if name != "project.json" && !name.ends_with(".gabc") {
            continue;
        }
        if length > remaining || data.get(local..local + 4) != Some(b"PK\x03\x04") {
            return Err(INVALID.into());
        }
        remaining -= length;
        let from = local + 30 + number(data, local + 26, 2)? + number(data, local + 28, 2)?;
        let bytes = data.get(from..from + size).ok_or(INVALID)?;
        let mut source = String::new();
        match method {
            0 if size == length => {
                source.push_str(std::str::from_utf8(bytes).map_err(|_| INVALID)?)
            }
            8 => {
                DeflateDecoder::new(bytes)
                    .take(length as u64 + 1)
                    .read_to_string(&mut source)
                    .map_err(|_| INVALID)?;
            }
            _ => return Err(INVALID.into()),
        }
        if source.len() != length
            || crc32fast::hash(source.as_bytes()) as usize != checksum
            || files.insert(name.into(), source).is_some()
        {
            return Err(INVALID.into());
        }
    }
    Ok(files)
}

#[derive(Deserialize)]
struct Manifest {
    #[serde(default = "first_schema")]
    schema: u32,
    #[serde(default)]
    family: Option<String>,
    #[serde(default)]
    documents: Vec<Chant>,
    #[serde(default)]
    chants: Vec<Chant>,
    #[serde(default)]
    tree: Vec<Node>,
}
#[derive(Deserialize)]
struct Chant {
    #[serde(default)]
    id: String,
    file: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    family: Option<String>,
}
fn first_schema() -> u32 {
    1
}
#[derive(Deserialize)]
#[serde(untagged)]
enum Node {
    Leaf { chant: String },
    Group { title: String, children: Vec<Node> },
}

fn flatten(
    nodes: Vec<Node>,
    parent: &str,
    chants: &mut HashMap<String, String>,
    groups: &mut Vec<ProjectGroup>,
) -> Result<(), String> {
    let mut current = None;
    for node in nodes {
        match node {
            Node::Leaf { chant } => {
                let index = *current.get_or_insert_with(|| {
                    groups.push(ProjectGroup {
                        name: if parent.is_empty() {
                            "Cantos".into()
                        } else {
                            parent.to_owned()
                        },
                        chants: vec![],
                        maestro: Default::default(),
                        booklet: Vec::new(),
                        ids: Vec::new(),
                    });
                    groups.len() - 1
                });
                groups[index]
                    .chants
                    .push(chants.remove(&chant).ok_or(INVALID)?);
            }
            Node::Group { title, children } => {
                let path = if parent.is_empty() {
                    title
                } else {
                    format!("{parent} / {title}")
                };
                if children.is_empty() {
                    groups.push(ProjectGroup {
                        name: path,
                        chants: vec![],
                        maestro: Default::default(),
                        booklet: Vec::new(),
                        ids: Vec::new(),
                    });
                } else {
                    flatten(children, &path, chants, groups)?;
                }
                current = None;
            }
        }
    }
    Ok(())
}

pub fn import(bytes: &[u8]) -> Result<ProjectFile, String> {
    if bytes.len() > LIMIT {
        return Err(INVALID.into());
    }
    let mut files = unzip(bytes)?;
    let meta: Manifest = serde_json::from_str(&files.remove("project.json").ok_or(INVALID)?)
        .map_err(|e| format!("{INVALID} {e}"))?;
    let entries = match meta.schema {
        1 => meta.documents,
        2 => meta.chants,
        _ => return Err("Versão de projeto desconhecida.".into()),
    };
    let mut chants = HashMap::new();
    let mut order = Vec::new();
    for (index, mut item) in entries.into_iter().enumerate() {
        if item.id.is_empty() {
            item.id = format!("import-{index}");
        }
        order.push(item.id.clone());
        let mut source = files.remove(&item.file).ok_or(INVALID)?;
        let family = item.family.as_deref().or(meta.family.as_deref());
        let mut changes = Vec::new();
        if let Some(family @ ("laon" | "stgall")) = family {
            changes.push(("x-notker-family".to_owned(), family.to_owned()));
        }
        if !item.title.trim().is_empty() && !item.title.contains([';', '%', '\r', '\n']) {
            changes.push(("name".to_owned(), item.title));
        }
        if !changes.is_empty() {
            source = notker::gabc::update_headers(&source, &changes).map_err(|e| e.to_string())?;
        }
        if chants.insert(item.id, source).is_some() {
            return Err(INVALID.into());
        }
    }
    if !files.is_empty() {
        return Err("Há GABC fora do índice do projeto.".into());
    }
    let mut groups = Vec::new();
    flatten(meta.tree, "", &mut chants, &mut groups)?;
    let rest = order
        .iter()
        .filter_map(|id| chants.remove(id))
        .collect::<Vec<_>>();
    if !rest.is_empty() {
        groups.push(ProjectGroup {
            name: "Cantos".into(),
            chants: rest,
            maestro: Default::default(),
                        booklet: Vec::new(),
                        ids: Vec::new(),
        })
    }
    Ok(ProjectFile { version: 1, groups, folio: None, last_id: 0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    const OLD: &[u8] = include_bytes!("../tests/legacy.notker");
    #[test]
    fn import_groups_in_tree_order() {
        let file = import(OLD).unwrap();
        assert_eq!(file.groups.len(), 2);
        assert_eq!(file.groups[1].name, "A / B");
        let scores = file.sources().collect::<Vec<_>>();
        assert!(scores[0].starts_with("name: B;"));
        assert!(scores[1].starts_with("name: A;"));
        assert!(scores[1].contains("x-notker-family: laon;"));
        let source = file.write().unwrap();
        let parsed =
            notker::document::Revision::parse(notker::document::Format::Project, &source).unwrap();
        assert_eq!(parsed.project_file().unwrap(), file);
    }
    #[test]
    fn reject_partial_zip_and_bad_checksum() {
        assert!(import(&OLD[..OLD.len() - 16]).is_err());
        let mut bad = OLD.to_vec();
        let at = bad.windows(4).position(|s| s == b"PK\x01\x02").unwrap();
        bad[at + 16] ^= 1;
        assert!(import(&bad).is_err());
    }
}
