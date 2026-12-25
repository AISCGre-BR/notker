//! Leitura e escrita de documentos GLY.

mod parser;
mod writer;

pub use parser::parse;
pub use writer::write;

#[derive(Debug)]
pub struct Document<'a> {
    pub lines: Vec<Line<'a>>,
}

#[derive(Debug)]
pub struct Line<'a> {
    pub number: usize,
    pub content: Content<'a>,
    prefix: &'a str,
    suffix: &'a str,
}

impl Line<'_> {
    pub fn comment(&self) -> Option<&str> {
        let (_, text) = self.suffix.split_once('%')?;
        let text = text.trim();
        (!text.is_empty()).then_some(text)
    }
}

#[derive(Debug)]
pub enum Content<'a> {
    Empty,
    Score,
    DocumentHeader,
    Header {
        name: &'a str,
        separator: &'a str,
        value: &'a str,
    },
    Markup(&'a str),
    MusicBlock,
    LyricsBlock,
    Music(Vec<Token<'a>>),
    Lyrics(Vec<Token<'a>>),
}

#[derive(Debug)]
pub struct Token<'a> {
    pub text: &'a str,
    padding: &'a str,
    parenthesized: bool,
}

pub(crate) fn is_clef(notes: &str) -> bool {
    matches!(
        notes.as_bytes(),
        [b'c' | b'f', b'1'..=b'4'] | [b'c' | b'f', b'b', b'1'..=b'4']
    )
}

// Reconhece as sequências que o leitor de referência pula por padrão.
// Outros controles, como z+ e c5, também recebem '!' quando não têm letra.
pub(crate) fn is_control(notes: &str) -> bool {
    let mut bytes = notes.as_bytes();
    while !bytes.is_empty() {
        bytes = match bytes {
            [b'c' | b'f', b'b', b'1'..=b'4', rest @ ..]
            | [b'c' | b'f', b'1'..=b'4', rest @ ..]
            | [b';', b'1'..=b'6', rest @ ..]
            | [b':', b'\'', rest @ ..]
            | [b'z', b'0', rest @ ..]
            | [b'a'..=b'm' | b'n' | b'p', b'+', rest @ ..]
            | [b',' | b'`' | b':' | b';' | b'z' | b'Z', rest @ ..] => rest,
            _ => return false,
        }
    }
    !notes.is_empty()
}

// Lista usada por Gly::GabcConvertor quando comment_headers está ativo.
pub(crate) fn supported_header(name: &str) -> bool {
    matches!(
        name,
        "name"
            | "gabc-copyright"
            | "score-copyright"
            | "office-part"
            | "occasion"
            | "meter"
            | "commentary"
            | "arranger"
            | "gabc-version"
            | "author"
            | "date"
            | "manuscript"
            | "manuscript-reference"
            | "manuscript-storage-place"
            | "book"
            | "transcriber"
            | "transcription-date"
            | "gregoriotex-font"
            | "mode"
            | "initial-style"
            | "centering-scheme"
            | "user-notes"
            | "annotation"
            | "nabc-lines"
            | "staff-lines"
    )
}
