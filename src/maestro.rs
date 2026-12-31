//! Marcações privadas da partitura: pontos em centésimos do espaço entre linhas,
//! relativos à cabeça de uma nota, não a uma página ou à grafia GABC.
use crate::music::{Event, Score};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Shape {
    Circle,
    Text { text: String, at: [i32; 2] },
    Draw { points: Vec<[i32; 2]> },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draft {
    pub note: usize,
    pub color: String,
    pub shape: Shape,
}

impl Draft {
    pub fn validate(&self) -> Result<(), String> {
        let point = |p: &[i32; 2]| p.iter().all(|v| (-10000..=10000).contains(v));
        let color = self.color.as_bytes();
        if color.len() != 7
            || color[0] != b'#'
            || !color[1..].iter().all(u8::is_ascii_hexdigit)
            || match &self.shape {
                Shape::Circle => false,
                Shape::Text { text, at } => {
                    text.trim().is_empty()
                        || text.chars().count() > 240
                        || text.chars().any(char::is_control)
                        || !point(at)
                }
                Shape::Draw { points } => {
                    points.len() < 2 || points.len() > 2048 || !points.iter().all(point)
                }
            }
        {
            return Err("Marcação do maestro inválida.".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    pub draft: Draft,
    /// Contagem por grupo com notas. Transposição, barras, letra e gravura não
    /// mudam a assinatura; alterações estruturais escondem a marca até revisão.
    pub basis: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct MarkView {
    pub draft: Draft,
    pub active: bool,
}

pub fn basis(score: &Score) -> String {
    score
        .groups
        .iter()
        .map(|g| {
            g.segments
                .iter()
                .flat_map(|s| &s.events)
                .filter(|e| matches!(e, Event::Note(_)))
                .count()
        })
        .filter(|n| *n > 0)
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

impl Mark {
    pub fn new(draft: Draft, score: &Score) -> Result<Self, String> {
        draft.validate()?;
        if draft.note >= score.notes().count() {
            return Err("Nota inexistente.".into());
        }
        Ok(Self {
            draft,
            basis: basis(score),
        })
    }
    pub fn active(&self, signature: &str, count: usize) -> bool {
        self.basis == signature && self.draft.note < count
    }
}

/// Um comentário por marca, no cabeçalho GABC. Outros leitores o ignoram.
pub const COMMENT_PREFIX: &str = "notker-maestro-v1:";

pub fn is_comment(text: &str) -> bool {
    text.trim_start().starts_with(COMMENT_PREFIX)
}

pub fn marks(score: &Score) -> Result<Vec<Mark>, String> {
    let mut marks = Vec::new();
    for comment in &score.comments {
        if let Some(json) = comment.text.trim_start().strip_prefix(COMMENT_PREFIX) {
            let mark: Mark = serde_json::from_str(json)
                .map_err(|_| "Comentário de marcação do maestro inválido.")?;
            mark.draft.validate()?;
            marks.push(mark);
            if marks.len() > 2000 {
                return Err("Quantidade de marcações inválida.".into());
            }
        }
    }
    Ok(marks)
}

/// Substitui somente as linhas reservadas no cabeçalho, preservando GABC,
/// comentários comuns, BOM, grafia e fim de linha.
pub fn with_marks(source: &str, marks: &[Mark]) -> Result<String, String> {
    if marks.len() > 2000 {
        return Err("Quantidade de marcações inválida.".into());
    }
    let (bom, source) = if let Some(rest) = source.strip_prefix('\u{feff}') {
        ("\u{feff}", rest)
    } else {
        ("", source)
    };
    let newline = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut out = String::from(bom);
    for mark in marks {
        mark.draft.validate()?;
        out.push_str("% ");
        out.push_str(COMMENT_PREFIX);
        out.push_str(&serde_json::to_string(mark).map_err(|e| e.to_string())?);
        out.push_str(newline);
    }
    let mut header = true;
    for line in source.split_inclusive('\n') {
        if header && line.trim() == "%%" {
            header = false;
        }
        if header && line.trim_start().strip_prefix('%').is_some_and(is_comment) {
            continue;
        }
        out.push_str(line);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{Format, Revision};
    #[test]
    fn source_comments_are_roundtrippable_and_preserve_original_bytes() {
        let source = "\u{feff}% Comentário comum\r\nname: Ensaio;\r\n%%\r\n(c4) A(g) (::)\r\n";
        let revision = Revision::parse(Format::Gabc, source).unwrap();
        let mark = Mark::new(
            Draft {
                note: 0,
                color: "#a15e08".into(),
                shape: Shape::Text {
                    text: "Respire % &!".into(),
                    at: [0, -100],
                },
            },
            revision.document.scores().next().unwrap(),
        )
        .unwrap();
        let marked = with_marks(source, &[mark.clone()]).unwrap();
        assert!(marked.starts_with("\u{feff}% notker-maestro-v1:"));
        let opened = Revision::parse(Format::Gabc, &marked).unwrap();
        assert_eq!(
            marks(opened.document.scores().next().unwrap()).unwrap(),
            vec![mark.clone()]
        );
        assert_eq!(with_marks(&marked, &[mark]).unwrap(), marked);
        assert_eq!(with_marks(&marked, &[]).unwrap(), source);
        assert!(
            Revision::parse(Format::Gabc, "% notker-maestro-v1:invalid\n%%\n(c4) A(g)").is_err()
        );
    }
}
