use super::Export;
use crate::gly::{is_clef, is_control, supported_header};
use crate::music::{Boundary, Document, Item, Score};
use std::fmt::Write;

impl Export {
    // O leitor GLY remove comentários antes de reconhecer o tipo da linha.
    // Um único % literal poderia apagar os grupos seguintes e deslocar a letra.
    fn single_line(&mut self, line: usize, value: &str) -> String {
        let mut value = value.to_owned();
        if value.contains(['\n', '\r']) {
            self.warn(line, "conteúdo multilinha reunido em uma linha no GLY");
            value = value.replace("\r\n", " ").replace(['\r', '\n'], " ");
        }
        if value.contains('%') {
            self.warn(
                line,
                "'%' literal substituído por '％' para não iniciar um comentário GLY",
            );
            value = value.replace('%', "％");
        }
        value
    }

    fn write_lines(&mut self, music: &mut String, lyrics: &mut String) {
        if !music.is_empty() {
            writeln!(self.text, "\\m{music}").unwrap();
            music.clear();
        }
        if !lyrics.is_empty() {
            writeln!(self.text, "\\l {lyrics}").unwrap();
            lyrics.clear();
        }
    }
}

/// Exporta a coleção inteira, mantendo a ordem das peças e das rubricas.
pub fn document_to_gly(document: &Document) -> Export {
    let mut output = Export::default();
    super::write_comments(&mut output.text, &document.comments);
    let mut in_header = false;
    for item in &document.items {
        match item {
            Item::Header(header) => {
                if !in_header {
                    output.text.push_str("\\header\n");
                }
                let value = output.single_line(header.line, &header.value);
                writeln!(output.text, "{}: {value}", header.name).unwrap();
            }
            Item::Markup { text, .. } => {
                writeln!(output.text, "\\markup {}", text.trim_start()).unwrap();
            }
            Item::Score(score) => {
                let export = to_gly(score);
                output.text.push_str(&export.text);
                output.warnings.extend(export.warnings);
            }
        }
        in_header = matches!(item, Item::Header(_));
    }
    output
}

/// Gera uma peça GLY com linhas explícitas para a música e para a letra.
pub fn to_gly(score: &Score) -> Export {
    let mut output = Export {
        text: String::from("\\score\n"),
        warnings: Vec::new(),
    };
    super::write_comments(&mut output.text, &score.comments);
    let mut nabc = false;
    for header in &score.headers {
        if header.name == "nabc-lines" && header.value != "0" && !nabc {
            output.warn(header.line, "NABC preservado sem validação. Confira a compatibilidade do leitor GLY com a notação adiastemática.");
            nabc = true;
        }
        if !supported_header(&header.name) {
            output.warn(header.line, format!("campo '{}' preservado, mas o conversor GLY padrão pode comentá-lo ao gerar GABC", header.name));
        }
        let value = output.single_line(header.line, &header.value);
        writeln!(output.text, "{}: {value}", header.name).unwrap();
    }

    let mut music = String::new();
    let mut lyrics = String::new();
    let mut word_break = false;
    for group in &score.groups {
        let line = group.line;
        word_break |= group.before != Boundary::Continue;
        // Uma quebra física na letra GLY termina a palavra, mesmo se a
        // quebra original tiver sido suprimida por um comentário GABC.
        if group.before == Boundary::Line && !lyrics.is_empty() {
            output.write_lines(&mut music, &mut lyrics);
        }
        if group.has_nabc() && !nabc {
            output.warn(
                line,
                "possível NABC sem 'nabc-lines' positivo. Campos preservados sem validação.",
            );
            nabc = true;
        }
        let mut notes = output.single_line(line, &group.notation());
        let wrap = notes.is_empty() || notes.contains('(') || notes.contains(char::is_whitespace);
        if wrap && notes.contains(')') {
            output.warn(
                line,
                "')' interno substituído por '）' para não fechar o grupo GLY antes da hora",
            );
            notes = notes.replace(')', "）");
        }
        music.push(' ');
        if wrap {
            music.push('(');
        }
        music.push_str(&notes);
        if wrap {
            music.push(')');
        }

        // Termine só a linha de música. A letra pode continuar na mesma palavra.
        if !group.comments.is_empty() {
            write!(output.text, "\\m{music} ").unwrap();
            music.clear();
            super::write_comments(&mut output.text, &group.comments);
        }

        // O leitor GLY nunca consome uma sílaba para uma clave isolada,
        // mesmo quando ela começa com a diretiva de alinhamento '!'.
        let lyric = group.lyric.as_deref().unwrap_or_default();
        if is_clef(&notes) {
            if !lyric.is_empty() {
                output.warn(
                    line,
                    "o GLY não associa texto a uma clave isolada. Letra mantida em comentário.",
                );
                for part in lyric.lines() {
                    writeln!(output.text, "% {part}({notes})").unwrap();
                }
            }
            continue;
        }

        if !lyrics.is_empty() {
            lyrics.push_str(if word_break { " " } else { " -- " });
        }
        word_break = false;
        let mut token = output.single_line(line, lyric);
        if token.contains('_') {
            output.warn(
                line,
                "'_' literal substituído por '＿' porque o GLY lê '_' como espaço na letra",
            );
            token = token.replace('_', "＿");
        }
        // '!' sozinho reserva um lugar sem letra. Como prefixo, força a
        // associação a controles e protege '!' inicial ou '--' literal.
        if token.is_empty() || token.starts_with('!') || token == "--" || is_control(&notes) {
            lyrics.push('!');
        }
        lyrics.push_str(&token.replace(|ch: char| ch.is_ascii_whitespace(), "_"));
    }
    output.write_lines(&mut music, &mut lyrics);
    if let Some(first) = score.pending_lyrics.first() {
        output.warn(
            first.line,
            "letra excedente preservada em linha própria no GLY",
        );
        let mut start_line = true;
        for syllable in &score.pending_lyrics {
            if start_line {
                output.text.push_str("\\l ");
            }
            start_line = syllable.after == Boundary::Line;
            output.text.push_str(&syllable.text);
            output.text.push_str(match syllable.after {
                Boundary::Continue => " -- ",
                Boundary::Word => " ",
                Boundary::Line => "\n",
            });
        }
    }
    output
}
