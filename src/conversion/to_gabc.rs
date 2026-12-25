use super::{Export, Warning};
use crate::gabc::{self, ParseError};
use crate::gly::supported_header;
use crate::music::{Boundary, Document, Item, Score};
use std::fmt::Write;

#[derive(Debug, Default)]
pub struct GabcExport {
    pub scores: Vec<String>,
    pub warnings: Vec<Warning>,
}

/// Produz uma saída por peça. Rubricas e metadados do documento geram avisos.
pub fn document_to_gabc(document: &Document) -> Result<GabcExport, ParseError> {
    let mut result = GabcExport::default();
    let mut warned_header = false;
    let mut warned_markup = false;
    for item in &document.items {
        match item {
            Item::Score(score) => {
                let export = to_gabc(score)?;
                result.scores.push(export.text);
                result.warnings.extend(export.warnings);
            }
            Item::Header(header) if !warned_header => {
                result.warnings.push(Warning {
                    line: header.line,
                    message: "o cabeçalho do documento fica apenas no GLY".into(),
                });
                warned_header = true;
            }
            Item::Markup { line, .. } if !warned_markup => {
                result.warnings.push(Warning {
                    line: *line,
                    message: "as rubricas de \\markup ficam apenas no GLY".into(),
                });
                warned_markup = true;
            }
            _ => {}
        }
    }
    if result.scores.is_empty() {
        return Err(ParseError {
            column: None,
            line: 1,
            message: "documento GLY sem peças para exportar",
        });
    }
    let mut prefix = String::new();
    super::write_comments(&mut prefix, &document.comments);
    result.scores[0].insert_str(0, &prefix);
    Ok(result)
}

/// Escreve uma peça e verifica se a leitura do resultado conserva os grupos.
pub fn to_gabc(score: &Score) -> Result<Export, ParseError> {
    let mut output = Export::default();
    super::write_comments(&mut output.text, &score.comments);
    for header in &score.headers {
        if !gabc_header(&header.name) {
            output.warn(
                header.line,
                format!("campo '{}' preservado como comentário GABC", header.name),
            );
            let value = header.value.replace('\n', "\n% ");
            writeln!(output.text, "% {}: {value};", header.name).unwrap();
            continue;
        }
        let end = if header.value.contains('\n') {
            ";;"
        } else {
            ";"
        };
        writeln!(output.text, "{}: {}{end}", header.name, header.value).unwrap();
    }
    output.text.push_str("%%\n");

    for (index, group) in score.groups.iter().enumerate() {
        if let Some(lyric) = &group.lyric {
            output.text.push_str(lyric);
        }
        write!(output.text, "({})", group.notation()).unwrap();
        let next = score.groups.get(index + 1).map(|group| group.before);
        // O Gregorio só reconhece o fim de palavra junto ao parêntese.
        // Se houver comentário, o espaço precisa vir antes do sinal de %.
        match next {
            Some(Boundary::Line) if group.comments.is_empty() => output.text.push('\n'),
            Some(Boundary::Word | Boundary::Line) => output.text.push(' '),
            _ => {}
        }
        super::write_comments(&mut output.text, &group.comments);
    }
    if !output.text.ends_with('\n') {
        output.text.push('\n');
    }
    if let Some(first) = score.pending_lyrics.first() {
        output.warn(
            first.line,
            "sobraram sílabas sem música, preservadas em comentário no GABC",
        );
        output.text.push_str("% Letra sem música:");
        for syllable in &score.pending_lyrics {
            write!(output.text, " {}", syllable.text).unwrap();
            if syllable.after == Boundary::Continue {
                output.text.push_str(" --");
            }
        }
        output.text.push('\n');
    }

    // Uma letra com parênteses sem escape poderia introduzir grupos adicionais.
    let parsed = gabc::parse(&output.text)?;
    if parsed.groups.len() != score.groups.len() {
        return Err(ParseError {
            column: None,
            line: 1,
            message: "a letra alterou o número de grupos GABC. Confira os escapes de parênteses",
        });
    }
    if let Some(group) = score.groups.iter().find(|group| group.has_nabc()) {
        let message = if score.nabc_lines() > 0 {
            "NABC preservado sem validação"
        } else {
            "possível NABC sem 'nabc-lines' positivo"
        };
        output.warn(group.line, message);
    }
    Ok(output)
}

// Inclui campos atuais do Gregorio que o leitor GLY de referência desconhece.
pub(crate) fn gabc_header(name: &str) -> bool {
    supported_header(name)
        || matches!(
            name,
            "language" | "mode-modifier" | "mode-differentia" | "oriscus-orientation" | "style"
        )
        || matches!(name.as_bytes(), [b'd', b'e', b'f', b'-', b'm', b'0'..=b'9'])
}
