//! Fontes instaladas no sistema, para a letra, o título, a capitular e o modo.
use base64::{Engine, engine::general_purpose::STANDARD};
use fontdb::{Database, FaceInfo, Style};
use std::collections::BTreeMap;

/// O nome vai para o CSS, o SVG e o LaTeX, onde estes sinais têm outro sentido.
fn safe(name: &str) -> bool {
    !name.is_empty() && !name.contains(|c: char| c.is_control() || r#""'\<>{}%#$&^~,;"#.contains(c))
}

/// Uma face por família, a mais próxima do peso normal e sem inclinação.
fn families(db: &Database) -> BTreeMap<&str, &FaceInfo> {
    let rank = |face: &FaceInfo| {
        (
            face.style != Style::Normal,
            face.stretch.to_number().abs_diff(5),
            face.weight.0.abs_diff(400),
        )
    };
    let mut families: BTreeMap<&str, &FaceInfo> = BTreeMap::new();
    for face in db.faces() {
        let Some((name, _)) = face.families.first().filter(|(name, _)| safe(name)) else {
            continue;
        };
        let best = families.entry(name).or_insert(face);
        if rank(face) < rank(best) {
            *best = face;
        }
    }
    families
}

fn installed() -> Database {
    let mut db = Database::new();
    db.load_system_fonts();
    db
}

/// Só as fontes que têm letras latinas maiúsculas.
#[tauri::command(async)]
pub fn system_fonts() -> Vec<String> {
    let db = installed();
    families(&db)
        .into_iter()
        .filter(|(_, face)| {
            db.with_face_data(face.id, |data, index| {
                ttf_parser::Face::parse(data, index)
                    .is_ok_and(|font| font.glyph_index('A').is_some())
            }) == Some(true)
        })
        .map(|(name, _)| name.to_owned())
        .collect()
}

#[tauri::command(async)]
pub fn system_font(name: String) -> Result<String, String> {
    let db = installed();
    let missing = || format!("A fonte {name} não está instalada.");
    let id = families(&db).get(name.as_str()).ok_or_else(missing)?.id;
    db.with_face_data(id, single_face)
        .flatten()
        .map(|data| STANDARD.encode(data))
        .ok_or_else(|| format!("Não foi possível ler a fonte {name}."))
}

/// Uma coleção (.ttc) reúne várias fontes. O CSS e o PDF precisam de uma só.
fn single_face(data: &[u8], index: u32) -> Option<Vec<u8>> {
    if !data.starts_with(b"ttcf") {
        return Some(data.to_vec());
    }
    let number = |at: usize| Some(u32::from_be_bytes(*data.get(at..)?.first_chunk()?) as usize);
    let start = number(12 + 4 * index as usize)?;
    let count = u16::from_be_bytes(*data.get(start + 4..)?.first_chunk()?) as usize;
    let directory = 12 + 16 * count;
    let mut out = data.get(start..start + directory)?.to_vec();
    for entry in (12..directory).step_by(16) {
        let (offset, length) = (number(start + entry + 8)?, number(start + entry + 12)?);
        let position = u32::try_from(out.len()).ok()?;
        out[entry + 8..entry + 12].copy_from_slice(&position.to_be_bytes());
        out.extend(data.get(offset..offset.checked_add(length)?)?);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FONT: &[u8] = include_bytes!("../../ui/fonts/texgyretermes-regular.otf");

    #[test]
    fn a_collection_yields_a_standalone_font() {
        // Uma coleção com uma fonte só, deslocada pelo cabeçalho de 16 bytes.
        let mut collection = b"ttcf\0\x01\0\0\0\0\0\x01\0\0\0\x10".to_vec();
        collection.extend(FONT);
        let count = u16::from_be_bytes([FONT[4], FONT[5]]) as usize;
        for entry in (16 + 12..16 + 12 + 16 * count).step_by(16) {
            let at = entry + 8..entry + 12;
            let offset = u32::from_be_bytes(collection[at.clone()].try_into().unwrap()) + 16;
            collection[at].copy_from_slice(&offset.to_be_bytes());
        }
        let font = single_face(&collection, 0).unwrap();
        let width = |data: &[u8]| {
            let face = ttf_parser::Face::parse(data, 0).unwrap();
            face.glyph_hor_advance(face.glyph_index('A').unwrap())
        };
        assert_eq!(width(&font), width(FONT));
        assert!(single_face(&collection[..200], 0).is_none());
        assert_eq!(single_face(FONT, 0).unwrap(), FONT);
    }

    #[test]
    fn families_are_unique_and_have_safe_names() {
        let mut db = Database::new();
        db.load_font_data(FONT.to_vec());
        db.load_font_data(FONT.to_vec());
        assert_eq!(families(&db).len(), 1);
        assert!(safe("EileenCaps-Black") && safe("3270 Nerd Font"));
        for name in ["", "a\"b", "a}b", "a,b", "a\nb"] {
            assert!(!safe(name), "{name}");
        }
    }

    #[test]
    #[ignore = "depende das fontes instaladas"]
    fn every_listed_font_can_be_read() {
        let names = system_fonts();
        for name in &names {
            let data = STANDARD.decode(system_font(name.clone()).unwrap()).unwrap();
            let font = ttf_parser::Face::parse(&data, 0).unwrap();
            assert!(font.glyph_index('A').is_some(), "{name}");
        }
        println!("{} fontes: {}", names.len(), names.join(", "));
    }
}
