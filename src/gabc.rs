//! Leitura e escrita de uma peça GABC. A formatação fica junto dos elementos
//! aos quais pertence, para que editar uma sílaba não reformate a partitura.

mod parser;
mod positions;
pub use positions::{GroupPosition, positions};
mod writer;
pub use parser::parse;
pub use writer::write;

use std::fmt;

/// Atualiza o último campo de cada nome sem reformatar música ou comentários.
pub fn update_headers(source: &str, changes: &[(String, String)]) -> Result<String, ParseError> {
    let mut score = parse(source)?;
    let ending = if source.contains("\r\n") {
        ";\r\n"
    } else {
        ";\n"
    };
    let bom = score.headers.is_empty() && score.section_break.starts_with('\u{feff}');
    if bom && !changes.is_empty() {
        score.section_break = &score.section_break['\u{feff}'.len_utf8()..];
    }
    for (name, value) in changes {
        if let Some(header) = score.headers.iter_mut().rev().find(|h| h.name == name) {
            header.value = value.clone();
        } else {
            score.headers.push(Header {
                line: 1,
                name,
                value: value.clone(),
                leading: if bom && score.headers.is_empty() {
                    "\u{feff}"
                } else {
                    ""
                },
                separator: ": ",
                ending,
            });
        }
    }
    Ok(write(&score))
}

/// Retira todas as ocorrências de um campo, sem mexer no resto do arquivo.
pub fn remove_header(source: &str, name: &str) -> Result<String, ParseError> {
    let mut score = parse(source)?;
    for header in score.headers.iter_mut().filter(|h| h.name == name) {
        // O que vem antes do campo, como um comentário, continua no lugar.
        (header.name, header.separator, header.ending) = ("", "", "");
        header.value.clear();
    }
    Ok(write(&score))
}

#[derive(Debug)]
pub struct Score<'a> {
    pub headers: Vec<Header<'a>>,
    pub groups: Vec<Group<'a>>,
    pub(crate) comments: Vec<Comment<'a>>,
    section_break: &'a str,
    trailing: &'a str,
}

#[derive(Debug)]
pub(crate) struct Comment<'a> {
    pub line: usize,
    pub group: Option<usize>,
    pub text: &'a str,
}

#[derive(Debug)]
pub struct Header<'a> {
    pub line: usize,
    pub name: &'a str,
    pub value: String,
    leading: &'a str,
    separator: &'a str,
    ending: &'a str,
}

#[derive(Debug)]
pub struct Group<'a> {
    pub line: usize,
    pub starts_word: bool,
    pub lyric: String,
    /// Primeiro campo GABC, seguido dos campos alternados de NABC e GABC.
    /// Campos vazios são significativos. Um `$|` literal não separa campos.
    pub fields: Vec<&'a str>,
    start: usize,
    music_start: usize,
    end: usize,
    spacing: &'a str,
    comments: Vec<InlineComment<'a>>,
    music_comments: Vec<InlineComment<'a>>,
}

impl Group<'_> {
    // Os campos da árvore de sintaxe retêm a grafia original. Apenas a
    // música sem comentários deve chegar ao leitor de notas e NABC.
    pub(crate) fn uncommented_music(&self) -> Option<String> {
        if self.music_comments.is_empty() {
            return None;
        }
        let mut text = self.fields.join("|");
        for comment in self.music_comments.iter().rev() {
            let start = comment.byte_offset;
            let range = start..start + comment.text.len();
            // Uma edição direta em fields pode já ter retirado o comentário.
            if text.get(range.clone()) == Some(comment.text) {
                text.replace_range(range, "");
            }
        }
        Some(text)
    }

    pub(crate) fn restore_music_comments(&self, text: &mut String) {
        for comment in &self.music_comments {
            let offset = text.floor_char_boundary(comment.byte_offset);
            text.insert_str(offset, comment.text);
        }
    }
}

#[derive(Debug)]
struct InlineComment<'a> {
    byte_offset: usize,
    text: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParseError {
    pub column: Option<usize>,
    pub line: usize,
    pub message: &'static str,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "linha {}", self.line)?;
        if let Some(column) = self.column {
            write!(f, ", coluna {column}")?;
        }
        write!(f, ": {}", self.message)
    }
}

impl std::error::Error for ParseError {}

// Uma linha iniciada por % termina no próprio comentário. Qualquer
// espaço fora dele separa palavras, inclusive uma quebra de linha.
fn has_word_break(spacing: &str) -> bool {
    spacing.lines().any(|line| !line.starts_with('%'))
}
