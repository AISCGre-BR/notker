//! Leitura e gravação do mesmo documento musical no editor e no terminal.
use crate::{
    conversion, gabc, gly,
    music::{Document, Item},
};
use std::{path::Path, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Gabc,
    Gly,
}

#[derive(Debug)]
pub struct Output {
    pub files: Vec<String>,
    pub warnings: Vec<conversion::Warning>,
}

impl Format {
    pub fn from_path(path: &Path) -> Option<Self> {
        Self::from_extension(path.extension()?.to_str()?)
    }

    pub fn from_extension(extension: &str) -> Option<Self> {
        // Arquivos .nabc são GABC com camadas NABC.
        if extension.eq_ignore_ascii_case("nabc") {
            return Some(Self::Gabc);
        }
        [Self::Gabc, Self::Gly]
            .into_iter()
            .find(|format| extension.eq_ignore_ascii_case(format.extension()))
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Gabc => "gabc",
            Self::Gly => "gly",
        }
    }

    pub fn parse(self, source: &str) -> Result<Document, String> {
        match self {
            Self::Gabc => gabc::parse(source).map(|score| Document {
                items: vec![Item::Score(conversion::from_gabc(&score))],
                ..Document::default()
            }),
            Self::Gly => gly::parse(source).map(|doc| conversion::from_gly(&doc)),
        }
        .map_err(|error| error.to_string())
    }

    pub fn write(self, doc: &Document) -> Result<Output, String> {
        match self {
            Format::Gabc => {
                let result = conversion::document_to_gabc(doc).map_err(|e| e.to_string())?;
                Ok(Output {
                    files: result.scores,
                    warnings: result.warnings,
                })
            }
            Format::Gly => {
                let result = conversion::document_to_gly(doc);
                Ok(Output {
                    files: vec![result.text],
                    warnings: result.warnings,
                })
            }
        }
    }
}

/// A grafia de origem é compartilhada entre edições. Só é reutilizada quando
/// a leitura do resultado reproduz o documento musical atual.
#[derive(Clone, PartialEq, Eq)]
pub struct Revision {
    pub document: Document,
    format: Format,
    template: Arc<str>,
}

impl Revision {
    pub fn parse(format: Format, text: &str) -> Result<Self, String> {
        Ok(Self {
            document: format.parse(text)?,
            format,
            template: text.into(),
        })
    }

    pub fn format(&self) -> Format {
        self.format
    }

    /// Na coleção, só a peça selecionada passa pelo editor GABC. Campos
    /// exclusivos do GLY ficam no modelo, sem convertê-los em comentários.
    pub fn gabc_source(&self, piece: usize) -> Result<String, String> {
        let score = self
            .document
            .scores()
            .nth(piece)
            .ok_or("Peça inexistente.")?;
        if self.format == Format::Gabc {
            return Ok(self.write(Format::Gabc)?.files.remove(0));
        }
        let mut visible = score.clone();
        visible.pending_lyrics.clear();
        visible.headers.retain(|h| conversion::gabc_header(&h.name));
        conversion::to_gabc(&visible)
            .map(|out| out.text)
            .map_err(|e| e.to_string())
    }

    pub fn with_gabc(&self, piece: usize, text: &str) -> Result<Self, String> {
        let mut parsed = Self::parse(Format::Gabc, text)?;
        if self.format == Format::Gabc {
            return if piece == 0 {
                Ok(parsed)
            } else {
                Err("Peça inexistente.".into())
            };
        }
        let mut next = self.clone();
        let old = next
            .document
            .scores_mut()
            .nth(piece)
            .ok_or("Peça inexistente.")?;
        let updated = parsed.document.scores_mut().next().unwrap();
        updated.pending_lyrics = std::mem::take(&mut old.pending_lyrics);
        for (i, header) in old.headers.drain(..).enumerate() {
            if !conversion::gabc_header(&header.name)
                && !updated.headers.iter().any(|h| h.name == header.name)
            {
                updated.headers.insert(i.min(updated.headers.len()), header);
            }
        }
        std::mem::swap(old, updated);
        Ok(next)
    }

    pub fn write(&self, format: Format) -> Result<Output, String> {
        if self.format == format
            && let Some(text) = self.formatted()
        {
            return Ok(Output {
                files: vec![text],
                warnings: vec![],
            });
        }
        let mut result = format.write(&self.document)?;
        if self.format == format {
            result.warnings.push(conversion::Warning {
                line: 1,
                message: "A edição exigiu reformatar o arquivo. Confira a nova disposição antes de substituir o original.".into(),
            });
        }
        Ok(result)
    }

    fn formatted(&self) -> Option<String> {
        let text = match self.format {
            Format::Gabc => self.gabc()?,
            Format::Gly => self.gly()?,
        };
        // Uma mudança de alinhamento no GLY pode exigir uma nova tokenização.
        // Nesse caso a saída normalizada é mais segura que reutilizar a grafia.
        (self.format.parse(&text).ok()? == self.document).then_some(text)
    }

    fn gabc(&self) -> Option<String> {
        // O texto digitado é a referência, inclusive grafias equivalentes de uma nota.
        let mut syntax = gabc::parse(&self.template).ok()?;
        let score = self.document.scores().next()?;
        if &conversion::from_gabc(&syntax) == score {
            return Some(self.template.to_string());
        }
        if let Some(lines) = score.header("nabc-lines")
            && let Some(header) = syntax
                .headers
                .iter_mut()
                .rev()
                .find(|h| h.name == "nabc-lines")
        {
            header.value = lines.to_owned();
        }
        let mut music: Vec<_> = score.groups.iter().map(|g| g.notation()).collect();
        for ((group, original), notes) in
            score.groups.iter().zip(&mut syntax.groups).zip(&mut music)
        {
            original.restore_music_comments(notes);
            original.lyric = group.lyric.clone().unwrap_or_default();
            original.fields = vec![notes];
        }
        Some(gabc::write(&syntax))
    }

    fn gly(&self) -> Option<String> {
        let mut music = Vec::new();
        let mut lyrics = Vec::new();
        for score in self.document.scores() {
            for group in &score.groups {
                music.push(group.notation());
                if let Some(text) = &group.lyric {
                    lyrics.push(text.replace(' ', "_"));
                }
            }
            // As sílabas excedentes ainda têm o prefixo de alinhamento do GLY.
            lyrics.extend(
                score
                    .pending_lyrics
                    .iter()
                    .map(|s| s.text.strip_prefix('!').unwrap_or(&s.text).to_owned()),
            );
        }
        let mut music = music.iter();
        let mut lyrics = lyrics.iter_mut();
        let mut syntax = gly::parse(&self.template).ok()?;
        for line in &mut syntax.lines {
            match &mut line.content {
                gly::Content::Music(tokens) => {
                    for token in tokens {
                        token.text = music.next()?;
                    }
                }
                gly::Content::Lyrics(tokens) => {
                    for token in tokens.iter_mut().filter(|t| t.text != "--") {
                        let text = lyrics.next()?;
                        if token.text.starts_with('!') || text.starts_with('!') || text == "--" {
                            text.insert(0, '!');
                        }
                        token.text = text;
                    }
                }
                _ => {}
            }
        }
        Some(gly::write(&syntax))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_comments_and_spacing_after_visual_edits() {
        for (format, input) in [
            (Format::Gabc, "%%\n(c4)  Ky(gh)ri(g)e(h) % fim\n"),
            (
                Format::Gly,
                "\\score\n\\m c4  (gh) g h\n\\l Ky -- ri -- e % fim\n",
            ),
        ] {
            let mut revision = Revision::parse(format, input).unwrap();
            let score = revision.document.scores_mut().next().unwrap();
            score.groups[2].lyric = Some("rí".into());
            score.notes_mut().next().unwrap().position =
                crate::music::StaffPosition::from_letter('f').unwrap();
            assert_eq!(
                revision.formatted().unwrap(),
                input.replace("ri", "rí").replace("gh", "fh")
            );
        }
    }
}
