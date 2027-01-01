//! Leitura e gravação do mesmo documento musical no editor e no terminal.
use crate::maestro::{self, Mark, MarkView};
use crate::{
    conversion, gabc, gly,
    music::{Document, Item},
};
use std::{collections::BTreeMap, path::Path, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Gabc,
    Gly,
    Project,
}

/// Formato próprio do editor. Cada peça guarda o GABC integral, sem passagem pelo GLY.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ProjectFile {
    /// Versão do formato: a menor que comporta o conteúdo (`FORMAT`, no máximo).
    pub version: u32,
    pub groups: Vec<ProjectGroup>,
    /// Folheto em HTML e CSS (v4). A música continua só em `chants`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folio: Option<Folio>,
    /// Último número de ID entregue. Um canto excluído não cede o seu.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub last_id: u64,
}
fn is_zero(value: &u64) -> bool {
    *value == 0
}
/// Fonte de autoria do folheto. Páginas, SVG e PDF não são guardados.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Folio {
    pub html: String,
    pub css: String,
    /// "A4" ou "A5".
    pub paper: String,
    /// Margem em milímetros, igual nos quatro lados.
    pub margin: u32,
    /// Imagens do projeto: nome citado no HTML e bytes em `data:`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub assets: BTreeMap<String, String>,
}
impl Folio {
    pub fn validate(&self) -> Result<(), String> {
        if self.html.len() > 512 * 1024 || self.css.len() > 256 * 1024 {
            return Err("O código do folheto é grande demais.".into());
        }
        if !matches!(self.paper.as_str(), "A4" | "A5") || !(5..=30).contains(&self.margin) {
            return Err("Papel ou margem do folheto inválidos.".into());
        }
        let image = |data: &str| {
            ["data:image/png;base64,", "data:image/jpeg;base64,"]
                .iter()
                .find_map(|prefix| data.strip_prefix(prefix))
                .is_some_and(|b| b.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b)))
        };
        if self.assets.len() > 20
            || self.assets.values().map(String::len).sum::<usize>() > 12 * 1024 * 1024
            || !self.assets.iter().all(|(name, data)| name.len() <= 128 && image(data))
        {
            return Err("Imagem do folheto inválida ou grande demais.".into());
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ProjectGroup {
    pub name: String,
    pub chants: Vec<String>,
    /// Mapa legado de projetos v2; migra para comentários GABC ao ler.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub maestro: BTreeMap<usize, Vec<Mark>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub booklet: Vec<BookletEntry>,
    /// ID de cada canto, alinhado a `chants`. Só em projetos com folheto.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ids: Vec<String>,
}
/// Conteúdo editorial guardado no projeto, sem alterar o GABC.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BookletEntry {
    pub basis: String,
    pub blocks: Vec<BookletBlock>,
}
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BookletBlock {
    pub id: u64,
    pub before: usize,
    #[serde(flatten)]
    pub content: BookletContent,
}
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum BookletContent {
    Text { text: String },
    Image { src: String, width: u32, height: u32, name: String, percentage: u32 },
}
impl BookletBlock {
    pub fn validate(&self) -> Result<usize, String> {
        match &self.content {
            BookletContent::Text { text } if text.len() <= 80_000 => Ok(text.len()),
            BookletContent::Image { src, width, height, name, percentage }
                if *width > 0 && *width <= 2400 && *height > 0 && *height <= 2400
                    && (10..=100).contains(percentage) && name.len() <= 1024
                    && src.len() <= 12 * 1024 * 1024
                    && src.strip_prefix("data:image/jpeg;base64,").is_some_and(|bytes|
                        !bytes.is_empty() && bytes.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b))) =>
                Ok(src.len()),
            _ => Err("Bloco editorial inválido.".into()),
        }
    }
}
/// Assinatura estrutural: alterações de altura não mudam o intervalo; mudanças
/// na ordem, letra ou quantidade de eventos exigem revisão antes da impressão.
pub fn booklet_basis(score: &crate::music::Score) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    for group in &score.groups {
        let key = format!("{:?}:{:?}:{}", group.before, group.lyric,
            group.segments.iter().map(|s| s.events.len()).sum::<usize>());
        for b in key.bytes().chain([255]) {
            hash = (hash ^ u64::from(b)).wrapping_mul(0x100000001b3);
        }
    }
    format!("{hash:016x}")
}
#[derive(Debug, serde::Serialize)]
pub struct BookletView {
    pub blocks: Vec<BookletBlock>,
    pub active: bool,
}
impl ProjectGroup {
    pub fn new(name: String, chants: Vec<String>) -> Self {
        Self {
            name,
            chants,
            maestro: BTreeMap::new(),
            booklet: Vec::new(),
            ids: Vec::new(),
        }
    }
}
impl ProjectFile {
    /// Maior versão de formato que este Notker entende.
    pub const FORMAT: u32 = 4;

    /// Confere a versão antes do restante: um formato futuro pode nem ter a
    /// mesma estrutura. `notker` é a versão do app que gravou o arquivo.
    fn check_format(source: &str) -> Result<(), String> {
        #[derive(serde::Deserialize)]
        struct Header {
            version: u32,
            notker: Option<String>,
        }
        match serde_json::from_str::<Header>(source) {
            Ok(Header { version, notker }) if version > Self::FORMAT => {
                let by = notker.map(|v| format!(" ({v})")).unwrap_or_default();
                Err(format!(
                    "Este projeto foi salvo por uma versão mais nova do Notker{by}. Atualize o Notker para abri-lo."
                ))
            }
            _ => Ok(()),
        }
    }

    /// Dá ID aos cantos que não têm (ou que repetem um), na ordem do projeto.
    fn assign_ids(&mut self) {
        if self.folio.is_none() {
            return;
        }
        let mut used = std::collections::BTreeSet::new();
        for group in &mut self.groups {
            group.ids.resize(group.chants.len(), String::new());
            for id in &mut group.ids {
                if id.is_empty() || !used.insert(id.clone()) {
                    loop {
                        self.last_id += 1;
                        *id = format!("c{}", self.last_id);
                        if used.insert(id.clone()) {
                            break;
                        }
                    }
                }
            }
        }
    }

    pub fn read(source: &str) -> Result<Self, String> {
        Self::check_format(source)?;
        let mut project: Self =
            serde_json::from_str(source).map_err(|e| format!("Projeto inválido: {e}"))?;
        if !matches!(project.version, 1..=Self::FORMAT)
            || project.groups.is_empty()
            || project.groups.iter().all(|g| g.chants.is_empty())
        {
            return Err("Versão de projeto não suportada ou projeto sem cantos.".into());
        }
        if let Some(folio) = &project.folio {
            folio.validate()?;
        }
        let mut total = 0usize;
        for group in &mut project.groups {
            if group.booklet.len() > group.chants.len() {
                return Err("Blocos fora dos cantos do projeto.".into());
            }
            for entry in &group.booklet {
                if entry.blocks.len() > 200 || entry.basis.len() > 32 {
                    return Err("Quantidade de blocos editoriais inválida.".into());
                }
                let mut ids = std::collections::BTreeSet::new();
                for block in &entry.blocks {
                    if !ids.insert(block.id) { return Err("ID de bloco repetido.".into()); }
                    total += block.validate()?;
                    if total > 24 * 1024 * 1024 {
                        return Err("O conteúdo editorial ultrapassa 24 MB.".into());
                    }
                }
            }
            for (index, legacy) in std::mem::take(&mut group.maestro) {
                if legacy.len() > 2000 {
                    return Err("Quantidade de marcações inválida.".into());
                }
                let source = group
                    .chants
                    .get_mut(index)
                    .ok_or("Marcações do maestro fora da peça.")?;
                let document = Format::Gabc.parse(source)?;
                let score = document.scores().next().ok_or("Peça inexistente.")?;
                let mut marks = maestro::marks(score)?;
                for mark in legacy {
                    mark.draft.validate()?;
                    if !marks.contains(&mark) {
                        marks.push(mark);
                    }
                }
                *source = maestro::with_marks(source, &marks)?;
            }
        }
        project.assign_ids();
        Ok(project)
    }
    pub fn write(&self) -> Result<String, String> {
        let mut project = self.clone();
        project.assign_ids();
        project.serialize()
    }
    fn serialize(&self) -> Result<String, String> {
        // Projetos sem marcas continuam v1. A versão 2 impede que um Notker
        // antigo abra e descarte silenciosamente a camada ao salvar.
        let version = if self.folio.is_some() {
            4
        } else if self.groups.iter().any(|g| g.booklet.iter().any(|b| !b.blocks.is_empty())) {
            3
        } else if self
            .groups
            .iter()
            .any(|g| {
                g.maestro.values().any(|m| !m.is_empty())
                    || g.chants.iter().any(|c| {
                        c.lines().any(|line| {
                            line.trim_start_matches('\u{feff}')
                                .trim_start()
                                .strip_prefix('%')
                                .is_some_and(maestro::is_comment)
                        })
                    })
            })
        {
            2
        } else {
            self.version
        };
        #[derive(serde::Serialize)]
        struct File<'a> {
            version: u32,
            /// Versão do app que gravou o arquivo pela última vez.
            notker: &'static str,
            groups: &'a [ProjectGroup],
            #[serde(skip_serializing_if = "Option::is_none")]
            folio: &'a Option<Folio>,
            #[serde(skip_serializing_if = "Option::is_none")]
            last_id: Option<u64>,
        }
        serde_json::to_string_pretty(&File {
            version,
            notker: env!("CARGO_PKG_VERSION"),
            groups: &self.groups,
            folio: &self.folio,
            last_id: (self.last_id > 0).then_some(self.last_id),
        })
        .map_err(|e| e.to_string())
    }
    pub fn sources(&self) -> impl Iterator<Item = &String> {
        self.groups.iter().flat_map(|g| &g.chants)
    }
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
        [Self::Gabc, Self::Gly, Self::Project]
            .into_iter()
            .find(|format| extension.eq_ignore_ascii_case(format.extension()))
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Gabc => "gabc",
            Self::Gly => "gly",
            Self::Project => "notker",
        }
    }

    pub fn parse(self, source: &str) -> Result<Document, String> {
        match self {
            Self::Gabc => {
                let syntax = gabc::parse(source).map_err(|e| e.to_string())?;
                let score = conversion::from_gabc(&syntax);
                maestro::marks(&score)?;
                return Ok(Document {
                    items: vec![Item::Score(score)],
                    ..Document::default()
                });
            },
            Self::Gly => gly::parse(source).map(|doc| conversion::from_gly(&doc)),
            Self::Project => {
                let mut doc = Document::default();
                for text in ProjectFile::read(source)?.sources() {
                    doc.items.extend(Self::Gabc.parse(text)?.items);
                }
                return Ok(doc);
            }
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
            Format::Project => {
                let result = conversion::document_to_gabc(doc).map_err(|e| e.to_string())?;
                let project = ProjectFile {
                    version: 1,
                    groups: vec![ProjectGroup::new("Cantos".into(), result.scores)],
                    folio: None,
                    last_id: 0,
                };
                Ok(Output {
                    files: vec![project.write()?],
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
        if self.format == Format::Project {
            let project = ProjectFile::read(&self.template)?;
            let source = project.sources().nth(piece).ok_or("Peça inexistente.")?;
            let mut revision = Revision::parse(Format::Gabc, source)?;
            revision.document.items = vec![Item::Score(score.clone())];
            return revision.gabc_source(0);
        }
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
        if self.format == Format::Project {
            let mut project = self.project_file()?;
            let source = project
                .groups
                .iter_mut()
                .flat_map(|g| &mut g.chants)
                .nth(piece)
                .ok_or("Peça inexistente.")?;
            *source = text.into();
            return Self::parse(Format::Project, &project.write()?);
        }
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

    pub fn project_groups(&self) -> Option<Vec<(String, usize)>> {
        if self.format != Format::Project {
            return None;
        }
        let project = ProjectFile::read(&self.template).ok()?;
        Some(
            project
                .groups
                .into_iter()
                .map(|g| (g.name, g.chants.len()))
                .collect(),
        )
    }

    pub fn maestro_views(&self) -> Vec<Vec<MarkView>> {
        self.document.scores().map(|score| {
            let marks = maestro::marks(score).unwrap_or_default();
            // Sem marcações, não há uma assinatura musical para validar.
            if marks.is_empty() { return Vec::new() }
            let signature = maestro::basis(score);
            let count = score.notes().count();
            marks.into_iter().map(|mark| MarkView {
                active: mark.active(&signature, count),
                draft: mark.draft,
            }).collect()
        }).collect()
    }

    pub fn booklet_views(&self) -> Vec<BookletView> {
        if self.format != Format::Project { return Vec::new() }
        let Ok(project) = ProjectFile::read(&self.template) else { return Vec::new() };
        let entries = project.groups.iter().flat_map(|g| (0..g.chants.len()).map(|i| g.booklet.get(i)));
        self.document.scores().zip(entries).map(|(score, entry)| {
            let Some(entry) = entry else { return BookletView { blocks: vec![], active: true } };
            BookletView {
                active: entry.blocks.is_empty() || (entry.basis == booklet_basis(score)
                    && entry.blocks.iter().all(|b| b.before < score.groups.len())),
                blocks: entry.blocks.clone(),
            }
        }).collect()
    }

    /// IDs dos cantos na ordem das peças; vazio sem folheto.
    pub fn chant_ids(&self) -> Vec<String> {
        if self.format != Format::Project {
            return Vec::new();
        }
        ProjectFile::read(&self.template)
            .map(|p| p.groups.into_iter().flat_map(|g| g.ids).collect())
            .unwrap_or_default()
    }

    pub fn folio(&self) -> Option<Folio> {
        if self.format != Format::Project {
            return None;
        }
        ProjectFile::read(&self.template).ok()?.folio
    }

    pub fn project_file(&self) -> Result<ProjectFile, String> {
        if self.format != Format::Project {
            return Ok(ProjectFile {
                version: 1,
                groups: vec![ProjectGroup::new(
                    "Cantos".into(),
                    self.write(Format::Gabc)?.files,
                )],
                folio: None,
                last_id: 0,
            });
        }
        let mut project = ProjectFile::read(&self.template)?;
        for (score, source) in self
            .document
            .scores()
            .zip(project.groups.iter_mut().flat_map(|g| &mut g.chants))
        {
            let mut revision = Revision::parse(Format::Gabc, source)?;
            revision.document.items = vec![Item::Score(score.clone())];
            *source = revision.gabc_source(0)?;
        }
        Ok(project)
    }

    pub fn write(&self, format: Format) -> Result<Output, String> {
        if format == Format::Project {
            return Ok(Output {
                files: vec![self.project_file()?.write()?],
                warnings: vec![],
            });
        }
        if self.format == Format::Project && format == Format::Gabc {
            return Ok(Output {
                files: self.project_file()?.sources().cloned().collect(),
                warnings: vec![],
            });
        }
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
            Format::Project => return None,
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
