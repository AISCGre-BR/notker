//! O documento em memória é a fonte da partitura, do histórico e da gravação.
use crate::source::{SourceGroup, positions};
use notker::document::{Format, Revision};
use notker::music::Score;
use notker_render::{Column, Page};
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

pub type SharedEditor = Mutex<Editor>;

pub struct Editor {
    current: Arc<Revision>,
    generation: u64,
    saved: Option<Arc<Revision>>,
    past: VecDeque<Arc<Revision>>,
    future: Vec<Arc<Revision>>,
    /// Arquivo que "Salvar" substitui. Ausente em peças novas, recuperadas ou do GregoBase.
    pub file: Option<crate::files::OnDisk>,
    /// O original não estava em UTF-8 e será convertido na primeira gravação.
    pub converted: bool,
    /// Avisos que a pessoa já aceitou, para não repeti-los a cada gravação.
    pub accepted: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pages: Vec<Page>,
    revision: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    patch: Option<PagePatch>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stale: Option<bool>,
    dirty: bool,
    can_undo: bool,
    can_redo: bool,
    project: Option<Vec<(String, usize)>>,
    maestro: Vec<Vec<notker::maestro::MarkView>>,
    booklet: Vec<notker::document::BookletView>,
    folio: Option<notker::document::Folio>,
    chant_ids: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PagePatch {
    base_revision: u64,
    piece: usize,
    start: usize,
    remove: usize,
    groups: Vec<Column>,
}

impl PagePatch {
    // Devolve a página nova intacta quando o intervalo não pode substituí-la.
    fn between(base_revision: u64, piece: usize, count: usize, mut before: Page, mut after: Page) -> Result<Self, Page> {
        let old = std::mem::take(&mut before.groups);
        let new = std::mem::take(&mut after.groups);
        if before != after {
            after.groups = new;
            return Err(after);
        }
        let start = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
        let end = old[start..].iter().rev().zip(new[start..].iter().rev())
            .take_while(|(a, b)| a == b).count();
        let remove = old.len() - start - end;
        let insert = new.len() - start - end;
        if count == 1 && insert >= new.len().saturating_sub(1) {
            after.groups = new;
            return Err(after);
        }
        Ok(Self { base_revision, piece, start, remove,
            groups: new.into_iter().skip(start).take(insert).collect() })
    }
}

/// Estado imutável da resposta no instante do commit, sem projeções caras
/// dentro do mutex. A revisão musical continua pertencendo ao Editor.
struct ViewSnapshot {
    current: Arc<Revision>,
    generation: u64,
    dirty: bool,
    can_undo: bool,
    can_redo: bool,
}

impl ViewSnapshot {
    fn with_pages(self, pages: Vec<Page>, patch: Option<PagePatch>, stale: Option<bool>) -> View {
        View {
            pages,
            revision: self.generation,
            patch,
            stale,
            dirty: self.dirty,
            can_undo: self.can_undo,
            can_redo: self.can_redo,
            project: self.current.project_groups(),
            maestro: self.current.maestro_views(),
            booklet: self.current.booklet_views(),
            folio: self.current.folio(),
            chant_ids: self.current.chant_ids(),
        }
    }

    fn full(self, stale: Option<bool>) -> View {
        let pages = Page::for_document(&self.current.document);
        self.with_pages(pages, None, stale)
    }
}

pub(crate) struct PendingNoteView {
    snapshot: ViewSnapshot,
    previous: Option<(u64, usize, Arc<Revision>)>,
    stale: Option<bool>,
}

// As projeções de duas revisões imutáveis são independentes. Para peças
// grandes use no máximo duas threads; abaixo do limiar evite criar outra.
fn project_pair(before: &Revision, after: &Revision, piece: usize, parallel: bool) -> (Option<Page>, Option<Page>) {
    let old = || Page::for_piece(&before.document, piece);
    let new = || Page::for_piece(&after.document, piece);
    if parallel {
        std::thread::scope(|scope| {
            match std::thread::Builder::new().spawn_scoped(scope, old) {
                Ok(previous) => {
                    let next = new();
                    (previous.join().expect("projeção anterior falhou"), next)
                }
                // Limites do sistema não devem impedir uma edição válida.
                Err(_) => (old(), new()),
            }
        })
    } else {
        (old(), new())
    }
}

impl PendingNoteView {
    pub(crate) fn finish(self) -> View {
        let Self { snapshot, previous, stale } = self;
        let Some((base, piece, before)) = previous else { return snapshot.full(stale) };
        let count = snapshot.current.document.scores().count();
        let parallel = snapshot.current.document.scores().nth(piece)
            .is_some_and(|score| score.groups.len() >= 512)
            && std::thread::available_parallelism().is_ok_and(|n| n.get() > 1);
        let (Some(old), Some(new)) = project_pair(&before, &snapshot.current, piece, parallel) else {
            return snapshot.full(stale);
        };
        match PagePatch::between(base, piece, count, old, new) {
            Ok(patch) => snapshot.with_pages(Vec::new(), Some(patch), stale),
            Err(page) if count == 1 => snapshot.with_pages(vec![page], None, stale),
            Err(_) => snapshot.full(stale),
        }
    }
}

impl Default for Editor {
    fn default() -> Self {
        let current = Arc::new(Revision::parse(Format::Gabc, "%%\n").expect("GABC vazio válido"));
        Self {
            saved: Some(current.clone()),
            current,
            generation: 0,
            past: VecDeque::new(),
            future: Vec::new(),
            file: None,
            converted: false,
            accepted: Vec::new(),
        }
    }
}

impl Editor {
    pub fn load(&mut self, document: Revision) -> View {
        self.reset(document);
        self.saved = Some(self.current.clone());
        self.view()
    }

    fn reset(&mut self, document: Revision) {
        self.generation += 1;
        self.current = Arc::new(document);
        self.saved = None;
        self.past.clear();
        self.future.clear();
        self.file = None;
        self.converted = false;
        self.accepted.clear();
    }

    pub fn revision(&self) -> Arc<Revision> {
        self.current.clone()
    }

    /// Uma recuperação ou leitura óptica ainda precisa ser salva em um arquivo próprio.
    pub fn load_draft(&mut self, document: Revision) -> View {
        self.reset(document);
        self.view()
    }

    pub fn mark_saved(&mut self, written: Arc<Revision>) {
        self.saved = Some(written);
    }

    pub fn edit(
        &mut self,
        piece: usize,
        change: impl FnOnce(&mut Score) -> Result<(), String>,
    ) -> Result<View, String> {
        self.commit_edit(piece, change)?;
        Ok(self.view())
    }

    fn commit_edit(
        &mut self,
        piece: usize,
        change: impl FnOnce(&mut Score) -> Result<(), String>,
    ) -> Result<(), String> {
        // Só publicamos a nova versão quando a operação inteira teve sucesso.
        let mut next = (*self.current).clone();
        let score = next
            .document
            .scores_mut()
            .nth(piece)
            .ok_or("Peça inexistente.")?;
        change(score)?;
        separate_bars(score);
        // Uma extensão GABC já presente no original não deve impedir edições
        // independentes. Rejeite apenas novos erros de emparelhamento.
        if let Err(error) = crate::tools::check_pairs(score)
            && let Some(original) = self.current.document.scores().nth(piece)
            && crate::tools::check_pairs(original).is_ok()
        {
            return Err(error);
        }
        self.commit(next);
        Ok(())
    }

    /// O cliente só pode aplicar um intervalo sobre a revisão que recebeu.
    /// A edição continua atômica e a comparação usa a projeção real, inclusive
    /// efeitos em grupos vizinhos, alterações, alturas e renumeração.
    pub(crate) fn prepare_note_edit(
        &mut self,
        piece: usize,
        base_revision: Option<u64>,
        change: impl FnOnce(&mut Score) -> Result<(), String>,
    ) -> Result<PendingNoteView, String> {
        if base_revision.is_some_and(|base| base != self.generation) {
            return Ok(PendingNoteView { snapshot: self.snapshot(), previous: None, stale: Some(true) });
        }
        let previous = base_revision.map(|base| (base, piece, self.revision()));
        self.commit_edit(piece, change)?;
        Ok(PendingNoteView { snapshot: self.snapshot(), previous, stale: None })
    }

    #[cfg(test)]
    fn edit_compact(&mut self, piece: usize, base_revision: Option<u64>,
        change: impl FnOnce(&mut Score) -> Result<(), String>) -> Result<View, String> {
        Ok(self.prepare_note_edit(piece, base_revision, change)?.finish())
    }

    /// Várias mudanças em uma só revisão. Se uma falhar, nenhuma vale.
    pub fn batch(
        &mut self,
        changes: impl FnOnce(&mut Editor) -> Result<(), String>,
    ) -> Result<View, String> {
        let mut draft = Editor {
            current: self.current.clone(),
            ..Editor::default()
        };
        changes(&mut draft)?;
        Ok(self.replace((*draft.current).clone()))
    }

    pub fn replace(&mut self, next: Revision) -> View {
        self.commit(next);
        self.view()
    }

    fn commit(&mut self, next: Revision) {
        if next != *self.current {
            self.past.push_back(self.current.clone());
            if self.past.len() > 100 {
                self.past.pop_front();
            }
            self.current = Arc::new(next);
            self.generation += 1;
            self.future.clear();
        }
    }

    pub(crate) fn history(&mut self, redo: bool) -> View {
        if redo {
            if let Some(next) = self.future.pop() {
                self.generation += 1;
                self.past
                    .push_back(std::mem::replace(&mut self.current, next));
            }
        } else if let Some(previous) = self.past.pop_back() {
            self.generation += 1;
            self.future
                .push(std::mem::replace(&mut self.current, previous));
        }
        self.view()
    }

    fn snapshot(&self) -> ViewSnapshot {
        ViewSnapshot {
            current: self.revision(),
            generation: self.generation,
            dirty: self.saved.as_ref() != Some(&self.current),
            can_undo: !self.past.is_empty(),
            can_redo: !self.future.is_empty(),
        }
    }

    fn view(&self) -> View {
        self.snapshot().full(None)
    }

}

// Barras vizinhas sem espaço mudam de leitura: duas maiores viram a final.
fn separate_bars(score: &mut Score) {
    use notker::music::{Division, Event};
    for segment in score.groups.iter_mut().flat_map(|g| &mut g.segments) {
        let events = &mut segment.events;
        for i in (1..events.len()).rev() {
            if matches!(events[i - 1], Event::Division(Division::Maior))
                && matches!(
                    events[i],
                    Event::Division(Division::Maior | Division::DottedMaior | Division::Finalis)
                )
            {
                events.insert(i, Event::Space(" ".into()));
            }
        }
    }
}

// Ao comparar duas representações, ignore apenas as linhas de origem e as
// quebras de linha que o GABC trata como espaços entre palavras.
pub(crate) fn normalize(mut doc: notker::music::Document) -> notker::music::Document {
    use notker::music::{Boundary, Item};
    for comment in &mut doc.comments {
        comment.line = 0;
    }
    for item in &mut doc.items {
        match item {
            Item::Header(h) => h.line = 0,
            Item::Markup { line, .. } => *line = 0,
            Item::Score(s) => {
                for h in &mut s.headers {
                    h.line = 0;
                }
                for c in &mut s.comments {
                    c.line = 0;
                }
                for l in &mut s.pending_lyrics {
                    l.line = 0;
                }
                for g in &mut s.groups {
                    g.line = 0;
                    if g.before == Boundary::Line {
                        g.before = Boundary::Word;
                    }
                    for c in &mut g.comments {
                        c.line = 0;
                    }
                }
            }
        }
    }
    doc
}

// A recuperação contém o arquivo inteiro, não apenas a peça ativa. Não
// substituímos o original e recusamos uma saída que descarte dados.
fn recovery_source(current: &Revision) -> Result<String, String> {
    let mut files = current.write(current.format())?.files;
    if files.len() != 1 {
        return Err("Não foi possível reunir o documento para recuperação.".into());
    }
    let text = files.remove(0);
    let reopened = Revision::parse(current.format(), &text)?;
    if normalize(current.document.clone()) != normalize(reopened.document) {
        return Err(
            "A revisão não pode ser recuperada sem perda de dados neste formato. Salve uma cópia."
                .into(),
        );
    }
    Ok(text)
}

#[tauri::command]
pub fn recovery_text(
    editor: tauri::State<'_, SharedEditor>,
) -> Result<(String, &'static str), String> {
    let current = editor.lock().unwrap().revision();
    Ok((recovery_source(&current)?, current.format().extension()))
}

#[tauri::command]
pub fn restore_recovery(
    editor: tauri::State<'_, SharedEditor>,
    format: String,
    text: String,
) -> Result<View, String> {
    let format = Format::from_extension(&format).ok_or("Formato de recuperação inválido.")?;
    let current = Revision::parse(format, &text)?;
    Ok(editor.lock().unwrap().load_draft(current))
}

#[tauri::command]
pub fn start_document(
    editor: tauri::State<'_, SharedEditor>,
    example: bool,
) -> Result<View, String> {
    let source = if example {
        // Peça real com NABC, da documentação do Gregorio.
        include_str!("../../examples/omnes-qui-in-christo.gabc")
    } else {
        "name: Sem título;\n%%\n(c4) A(g) (::)\n"
    };
    let doc = Revision::parse(Format::Gabc, source)?;
    Ok(editor.lock().unwrap().load(doc))
}

#[tauri::command]
pub fn history(editor: tauri::State<'_, SharedEditor>, redo: bool) -> View {
    editor.lock().unwrap().history(redo)
}

#[tauri::command]
pub fn editor_view(editor: tauri::State<'_, SharedEditor>) -> View {
    editor.lock().unwrap().view()
}

#[tauri::command]
pub fn gabc_source(
    editor: tauri::State<'_, SharedEditor>,
    piece: usize,
) -> Result<(String, bool, Vec<SourceGroup>), String> {
    let current = editor.lock().unwrap().revision();
    let text = current.gabc_source(piece)?;
    let groups = positions(&text)?;
    Ok((text, current.format() == Format::Gly, groups))
}

fn apply_text(editor: &mut Editor, piece: usize, text: &str) -> Result<View, String> {
    let next = editor.current.with_gabc(piece, text)?;
    Ok(editor.replace(next))
}

#[derive(Deserialize)]
pub struct HeaderChange {
    pub(crate) name: String,
    /// Sem valor, o campo é retirado.
    pub(crate) value: Option<String>,
}

pub(crate) fn update_metadata(
    editor: &mut Editor,
    piece: usize,
    changes: Vec<HeaderChange>,
) -> Result<View, String> {
    let mut values = Vec::new();
    for HeaderChange { name, value } in changes {
        if matches!(name.as_str(), "staff-lines" | "nabc-lines") {
            return Err("Altere os campos estruturais na aba Código.".into());
        }
        if name.is_empty()
            || !name.split('-').all(|part| {
                !part.is_empty() && part.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
            })
        {
            return Err("Nome de campo inválido.".into());
        }
        if let Some(value) = &value
            && (value.contains(['\n', '\r', ';', '%']) || value.trim() != value)
        {
            return Err(format!(
                "Campo {name}: use uma linha sem ';' ou '%', nem espaços nas extremidades."
            ));
        }
        values.push((name, value));
    }
    if editor.current.format() == Format::Gabc {
        let current = editor.current.gabc_source(piece)?;
        let (mut next, mut changed) = (current, Vec::new());
        for (name, value) in values {
            if let Some(value) = value {
                changed.push((name, value));
            } else {
                next = notker::gabc::remove_header(&next, &name).map_err(|e| e.to_string())?;
            }
        }
        next = notker::gabc::update_headers(&next, &changed).map_err(|e| e.to_string())?;
        return apply_text(editor, piece, &next);
    }
    editor.edit(piece, |score| {
        for (name, value) in values {
            let Some(value) = value else {
                score.headers.retain(|h| h.name != name);
                continue;
            };
            if let Some(header) = score.headers.iter_mut().rev().find(|h| h.name == name) {
                header.value = value;
            } else {
                score.headers.push(notker::music::Header {
                    line: 1,
                    name,
                    value,
                });
            }
        }
        Ok(())
    })
}

#[tauri::command]
pub fn set_metadata(
    editor: tauri::State<'_, SharedEditor>,
    piece: usize,
    changes: Vec<HeaderChange>,
) -> Result<View, String> {
    update_metadata(&mut editor.lock().unwrap(), piece, changes)
}

#[tauri::command]
pub fn apply_gabc(
    editor: tauri::State<'_, SharedEditor>,
    piece: usize,
    text: String,
) -> Result<(View, Vec<SourceGroup>), String> {
    let groups = positions(&text)?;
    let view = apply_text(&mut editor.lock().unwrap(), piece, &text)?;
    Ok((view, groups))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_note_revisions_reconstruct_the_full_projection() {
        use crate::edit::{Edit, edit_group};
        let mut editor = Editor::default();
        let source = format!("name: Exercício;\n%%\n(c4) {} (::)", "A(gh) la(ih) ".repeat(300));
        let initial = editor.load(Revision::parse(Format::Gabc, &source).unwrap());
        let mut client = initial.pages;
        let mut revision = initial.revision;
        for action in [Edit::Step(1), Edit::Vertical, Edit::Insert, Edit::Remove, Edit::Step(-1)] {
            let view = editor.edit_compact(0, Some(revision), |score| edit_group(score, 600, action)).unwrap();
            let bytes = serde_json::to_vec(&view).unwrap().len();
            let full = editor.view();
            let full_bytes = serde_json::to_vec(&full).unwrap().len();
            if let Some(patch) = view.patch {
                assert_eq!(patch.base_revision, revision);
                let groups = &mut client[patch.piece].groups;
                groups.splice(patch.start..patch.start + patch.remove, patch.groups);
                assert!(bytes < full_bytes);
            } else {
                client = view.pages;
            }
            assert!(client == full.pages, "a projeção reconstruída divergiu");
            println!("IPC: {full_bytes} → {bytes} bytes");
            revision = view.revision;
        }
        let old = editor.revision();
        let stale = editor.edit_compact(0, Some(revision - 1), |_| panic!("base antiga editou documento")).unwrap();
        assert_eq!(stale.stale, Some(true));
        assert!(stale.patch.is_none());
        assert!(Arc::ptr_eq(&old, &editor.revision()));
        let undone = editor.history(false);
        assert!(undone.revision > revision && undone.patch.is_none());
        let redone = editor.history(true);
        assert!(redone.revision > undone.revision && redone.patch.is_none());
        assert!(redone.pages == client);
        let reset = editor.load(Revision::parse(Format::Gabc, "%%\n(c4) A(g)").unwrap());
        assert!(reset.revision > redone.revision);
    }

    #[test]
    fn compact_revisions_keep_other_pieces_and_fall_back_for_page_metadata() {
        use crate::edit::{Edit, edit_group};
        let mut editor = Editor::default();
        let original = editor.load(Revision::parse(Format::Gly, include_str!("../../examples/edicao-03.gly")).unwrap());
        let mut pages = original.pages;
        let response = editor.edit_compact(1, Some(original.revision), |score| edit_group(score, 0, Edit::Vertical)).unwrap();
        let patch = response.patch.expect("outra peça não precisa ser enviada");
        assert_eq!(patch.piece, 1);
        pages[1].groups.splice(patch.start..patch.start + patch.remove, patch.groups);
        assert!(pages == editor.view().pages);
        // Alterar o cabeçalho deve invalidar o contrato de patch de grupos.
        let before = Page::for_piece(&editor.current.document, 1).unwrap();
        let altered = editor.edit_compact(1, Some(response.revision), |score| {
            score.headers.iter_mut().find(|h| h.name == "name").unwrap().value.push_str(" — teste");
            Ok(())
        }).unwrap();
        assert!(altered.patch.is_none() && altered.pages.len() > 1);
        assert_ne!(altered.pages[1].title, before.title);
    }

    #[test]
    fn pending_note_view_is_independent_of_later_history() {
        use crate::edit::{Edit, edit_group};
        let mut editor = Editor::default();
        let source = format!("%%\n(c4) {} (::)", "A(gh) la(ih) ".repeat(300));
        let initial = editor.load(Revision::parse(Format::Gabc, &source).unwrap());
        let pending = editor.prepare_note_edit(0, Some(initial.revision), |score| edit_group(score, 600, Edit::Step(1))).unwrap();
        let expected = editor.view();
        // O worker pode terminar mesmo depois de o mutex atender outra operação.
        let undo = editor.history(false);
        assert!(undo.revision > expected.revision);
        let response = std::thread::spawn(move || pending.finish()).join().unwrap();
        assert_eq!(response.revision, expected.revision);
        assert_eq!(response.can_undo, expected.can_undo);
        assert_eq!(response.can_redo, expected.can_redo);
        assert_eq!(response.dirty, expected.dirty);
        let patch = response.patch.unwrap();
        let mut pages = initial.pages;
        pages[0].groups.splice(patch.start..patch.start + patch.remove, patch.groups);
        assert!(pages == expected.pages);
        assert!(pages != undo.pages);
        let before = editor.revision();
        let rejected = editor.prepare_note_edit(0, Some(undo.revision), |score| {
            score.groups.clear();
            Err("falha".to_owned())
        });
        assert!(rejected.is_err() && Arc::ptr_eq(&before, &editor.revision()));
    }

    #[test]
    #[ignore = "medição local, sem limiar de tempo dependente da máquina"]
    fn projection_pair_benchmark() {
        use crate::edit::{Edit, edit_group};
        use notker::document::{ProjectFile, ProjectGroup};
        use std::{hint::black_box, time::Instant};
        for (pieces, repeats) in [(1, 32), (1, 300), (1, 1200), (12, 300)] {
            let source = format!("%%\n(c4) {} (::)", "A(gh) la(ih) ".repeat(repeats));
            let project = ProjectFile { version: 3, groups: vec![ProjectGroup::new("Exercício".into(), vec![source; pieces])], folio: None, last_id: 0 };
            let old = Revision::parse(Format::Project, &project.write().unwrap()).unwrap();
            let mut new = old.clone();
            let piece = pieces / 2;
            edit_group(new.document.scores_mut().nth(piece).unwrap(), repeats * 2, Edit::Step(1)).unwrap();
            let serial = project_pair(&old, &new, piece, false);
            assert!(serial == project_pair(&old, &new, piece, true));
            let mut times = [Vec::new(), Vec::new(), Vec::new()];
            for _ in 0..9 {
                for (mode, durations) in times.iter_mut().enumerate() {
                    let start = Instant::now();
                    for _ in 0..5 {
                        let pair = if mode == 0 {
                            // Caminho anterior: calculava toda a coleção antes do patch.
                            let before = Page::for_piece(&old.document, piece);
                            let mut all = Page::for_document(&new.document);
                            (before, Some(all.remove(piece)))
                        } else {
                            project_pair(&old, &new, piece, mode == 2)
                        };
                        black_box(pair);
                    }
                    durations.push(start.elapsed().as_secs_f64() * 200.0);
                }
            }
            let ms = times.map(|mut t| { t.sort_by(f64::total_cmp); t[t.len()/2] });
            println!("{pieces} peça(s) × {} notas — integral {:.3} ms, par serial {:.3} ms, par paralelo {:.3} ms", repeats * 4, ms[0], ms[1], ms[2]);
        }
    }

    /// `cargo test --release -p notker-desktop command_benchmark -- --ignored --nocapture`
    #[test]
    #[ignore = "medição local, sem limiar de tempo dependente da máquina"]
    fn command_benchmark() {
        use crate::edit::{Edit, edit_group};
        use crate::lyrics::{LyricChange, change_lyrics};
        use std::{hint::black_box, time::Instant};
        fn median<T>(mut run: impl FnMut() -> T) -> (f64, T) {
            let mut times = Vec::new();
            let mut last = None;
            for _ in 0..7 {
                let start = Instant::now();
                let value = black_box(run());
                times.push(start.elapsed().as_secs_f64() * 1000.0);
                last = Some(value);
            }
            times.sort_by(f64::total_cmp);
            (times[3], last.unwrap())
        }
        for (name, headers, word) in [
            ("quadrada", "", "A(gh) la(ih) "),
            ("triplex", "nabc-lines: 2;\n", "A(gh|pe|pe) la(ih|cl|cl) "),
        ] {
            for notes in [300usize, 1200, 4800] {
                let source = format!("{headers}%%\n(c4) {} (::)", word.repeat(notes / 4));
                let mut editor = Editor::default();
                editor.load(Revision::parse(Format::Gabc, &source).unwrap());
                let base = editor.revision();
                let middle = notes / 4;
                println!("\n{name}, {notes} notas, GABC de {} KB", source.len() / 1024);
                let (ms, _) = median(|| Revision::parse(Format::Gabc, &source).unwrap());
                println!("  ler GABC              {ms:9.2} ms");
                let (ms, view) = median(|| editor.view());
                println!("  projetar tudo         {ms:9.2} ms");
                let (ms, bytes) = median(|| serde_json::to_vec(&view).unwrap().len());
                println!("  serializar resposta   {ms:9.2} ms  ({} KB)", bytes / 1024);
                let mut report = |label: &str, run: &mut dyn FnMut(&mut Editor)| {
                    let mut times = Vec::new();
                    for _ in 0..7 {
                        editor.load(Revision::clone(&base));
                        let start = Instant::now();
                        run(&mut editor);
                        times.push(start.elapsed().as_secs_f64() * 1000.0);
                    }
                    times.sort_by(f64::total_cmp);
                    println!("  {label:<22}{:9.2} ms", times[3]);
                };
                report("mudar altura (patch)", &mut |e| {
                    let revision = e.generation;
                    black_box(e.edit_compact(0, Some(revision), |s| edit_group(s, middle, Edit::Step(1))).unwrap());
                });
                report("inserir nota", &mut |e| {
                    black_box(e.edit(0, |s| edit_group(s, middle, Edit::Insert)).unwrap());
                });
                report("mudar letra", &mut |e| {
                    let change = LyricChange { group: middle / 2, lyric: "Lu".into(), joined: false, append: false };
                    black_box(e.edit(0, |s| change_lyrics(s, vec![change])).unwrap());
                });
                report("desfazer (com ida)", &mut |e| {
                    black_box(e.edit(0, |s| edit_group(s, middle, Edit::Step(1))).unwrap());
                    black_box(e.history(false));
                });
                let changed = source.replacen("A(gh", "O(gh", 1);
                report("aplicar GABC", &mut |e| {
                    black_box(positions(&changed).unwrap());
                    black_box(apply_text(e, 0, &changed).unwrap());
                });
                report("gerar para salvar", &mut |e| {
                    black_box(e.revision().write(Format::Gabc).unwrap());
                });
                report("texto de recuperação", &mut |e| {
                    black_box(e.revision().gabc_source(0).unwrap());
                });
            }
        }
    }

    #[test]
    fn metadata_uses_one_revision_and_leaves_music_and_unknown_fields_intact() {
        let mut editor = Editor::default();
        let source = "name: Antigo; % cabeçalho\r\nx-custom: valor;\r\n%%\r\n(c4) Ky(g_h_g)ri(hi..)e(g.)\r\n";
        editor.load(Revision::parse(Format::Gabc, source).unwrap());
        let original = editor.revision();
        let changes = vec![
            HeaderChange {
                name: "name".into(),
                value: Some("Novo".into()),
            },
            HeaderChange {
                name: "author".into(),
                value: Some("Anônimo".into()),
            },
        ];
        assert!(update_metadata(&mut editor, 0, changes).unwrap().dirty);
        let text = editor.current.gabc_source(0).unwrap();
        assert!(text.contains("name: Novo; % cabeçalho\r\n"));
        assert!(text.contains("x-custom: valor;\r\n"));
        assert!(text.contains("author: Anônimo;\r\n%%\r\n(c4) Ky(g_h_g)ri(hi..)e(g.)"));
        assert_eq!(
            editor
                .current
                .document
                .scores()
                .next()
                .unwrap()
                .groups
                .iter()
                .map(|g| g.notation())
                .collect::<Vec<_>>(),
            original
                .document
                .scores()
                .next()
                .unwrap()
                .groups
                .iter()
                .map(|g| g.notation())
                .collect::<Vec<_>>()
        );
        assert!(
            update_metadata(
                &mut editor,
                0,
                vec![HeaderChange {
                    name: "nabc-lines".into(),
                    value: Some("3".into())
                }]
            )
            .is_err()
        );
        assert!(!editor.history(false).dirty);
        assert_eq!(editor.current.gabc_source(0).unwrap(), source);
        assert!(editor.history(true).dirty);
    }

    #[test]
    fn the_score_style_is_a_removable_header() {
        for (format, source) in [
            (
                Format::Gabc,
                "name: A; % nota\nmode: 1;\n%%\n(c4) A(g) (::)\n",
            ),
            (Format::Gly, "\\score\n\\name A\n\\m c4 g ::\n\\l A\n"),
        ] {
            let mut editor = Editor::default();
            editor.load(Revision::parse(format, source).unwrap());
            let style = r##"{"scale":120,"staffColor":"#e5352c","textFont":"TeX Gyre Pagella"}"##;
            let change = |value: Option<&str>| {
                vec![HeaderChange {
                    name: "notker-style".into(),
                    value: value.map(Into::into),
                }]
            };
            update_metadata(&mut editor, 0, change(Some(style))).unwrap();
            let written = editor.current.write(format).unwrap().files.remove(0);
            let reopened = format.parse(&written).unwrap();
            let score = reopened.scores().next().unwrap();
            assert_eq!(score.header("notker-style"), Some(style), "{written}");
            update_metadata(&mut editor, 0, change(None)).unwrap();
            assert_eq!(
                editor.current.write(format).unwrap().files.remove(0),
                source
            );
        }
    }

    #[test]
    fn recovery_round_trips_advanced_gabc_and_collection() {
        for (format, source) in [
            (Format::Gabc, include_str!("../../examples/edicao-08.gabc")),
            (Format::Gly, include_str!("../../examples/edicao-03.gly")),
        ] {
            let mut editor = Editor::default();
            editor.load(Revision::parse(format, source).unwrap());
            let before = editor.current.clone();
            assert_eq!(recovery_source(&before).unwrap(), source);
            update_metadata(
                &mut editor,
                0,
                vec![HeaderChange {
                    name: "name".into(),
                    value: Some("Recuperado".into()),
                }],
            )
            .unwrap();
            let text = recovery_source(&editor.current).unwrap();
            let recovered = Revision::parse(format, &text).unwrap();
            assert_eq!(
                recovered.document.scores().count(),
                before.document.scores().count()
            );
            assert_eq!(
                recovered.document.scores().next().unwrap().header("name"),
                Some("Recuperado")
            );
        }
    }

    #[test]
    fn code_and_sheet_share_history_without_committing_parse_errors() {
        let mut editor = Editor::default();
        let original = "name: A;\n%%\n(c4) A(h) (::)\n";
        editor.load(Revision::parse(Format::Gabc, original).unwrap());
        let code = "name: Kýrie;\nnabc-lines: 1;\n%%\n(c4)  Ký(gh|pe) % respirar\nri(i|vi) (::)\n";
        assert!(apply_text(&mut editor, 0, code).unwrap().dirty);
        assert_eq!(editor.current.gabc_source(0).unwrap(), code);
        editor
            .edit(0, |s| {
                s.notes_mut().next().unwrap().position =
                    notker::music::StaffPosition::from_letter('f').unwrap();
                Ok(())
            })
            .unwrap();
        assert_eq!(
            editor.current.gabc_source(0).unwrap(),
            code.replace("gh|", "fh|")
        );
        editor.history(false);
        assert!(
            apply_text(&mut editor, 0, "%%\nKy(g")
                .err()
                .unwrap()
                .contains("linha 2")
        );
        assert!(apply_text(&mut editor, 1, code).is_err());
        assert_eq!(editor.current.gabc_source(0).unwrap(), code);
        assert!(editor.view().can_redo);
        assert!(!editor.history(false).dirty);
        assert_eq!(editor.current.gabc_source(0).unwrap(), original);
        editor.history(true);
        assert_eq!(editor.current.write(Format::Gabc).unwrap().files, [code]);
    }

    #[test]
    fn code_only_updates_one_score_of_a_gly_collection() {
        let mut editor = Editor::default();
        let input = include_str!("../../examples/edicao-03.gly");
        let original = Revision::parse(Format::Gly, input).unwrap();
        editor.load(original.clone());
        let code = original.gabc_source(1).unwrap();
        assert!(!code.contains("sobra"));
        assert!(!code.contains("Primeiro"));
        let view = apply_text(&mut editor, 1, &code.replace("A(h)", "A(i.)")).unwrap();
        assert!(view.dirty);
        let mut expected = original.document.clone();
        let second = expected.scores_mut().nth(1).unwrap();
        assert_eq!(second.pending_lyrics.len(), 1);
        let edited = editor.current.document.scores().nth(1).unwrap();
        assert_eq!(edited.groups[1].notation(), "i.");
        assert_eq!(edited.pending_lyrics, second.pending_lyrics);
        *second = edited.clone();
        assert_eq!(editor.current.document, expected);
        let saved = editor.current.write(Format::Gly).unwrap();
        assert!(saved.files[0].contains("Rubrica"));
        assert!(saved.files[0].contains("sobra"));
        let reopened = Revision::parse(Format::Gly, &saved.files[0]).unwrap();
        assert_eq!(reopened.gabc_source(0), original.gabc_source(0));
        assert_eq!(reopened.gabc_source(1), editor.current.gabc_source(1));
        assert!(!editor.history(false).dirty);
    }

    #[test]
    fn glyphs_follow_edits_undo_and_redo() {
        use notker::music::{Element, GlyphKind, StaffPosition};
        fn kind(editor: &Editor) -> GlyphKind {
            let score = editor.current.document.scores().next().unwrap();
            let elements = score.groups[0].segments[0].elements();
            let [Element::Musical(glyphs)] = elements.as_slice() else {
                panic!("esperado um elemento musical")
            };
            glyphs[0].kind
        }

        let mut editor = Editor::default();
        editor.load(Revision::parse(Format::Gabc, "%%\nKy(gh)").unwrap());
        assert_eq!(kind(&editor), GlyphKind::Podatus);
        editor
            .edit(0, |score| {
                score.notes_mut().nth(1).unwrap().position =
                    StaffPosition::from_letter('f').unwrap();
                Ok(())
            })
            .unwrap();
        assert_eq!(kind(&editor), GlyphKind::Flexa);
        editor.history(false);
        assert_eq!(kind(&editor), GlyphKind::Podatus);
        editor.history(true);
        assert_eq!(kind(&editor), GlyphKind::Flexa);
    }

    #[test]
    fn undo_and_redo_follow_the_saved_document() {
        let mut editor = Editor::default();
        editor.load(Revision::parse(Format::Gabc, "%%\nA(g)").unwrap());
        let view = editor
            .edit(0, |s| {
                s.groups[0].lyric = Some("B".into());
                Ok(())
            })
            .unwrap();
        assert!(view.dirty && view.can_undo);
        editor.mark_saved(editor.revision());
        let old = editor.history(false);
        assert!(old.dirty && old.can_redo);
        assert!(!editor.history(true).dirty);
        editor.history(false);
        assert!(
            !editor
                .replace(Revision::parse(Format::Gabc, "%%\nC(h)").unwrap())
                .can_redo
        );
    }

    #[test]
    fn adjacent_bars_are_not_saved_as_a_final_bar() {
        use notker::music::{Division, Event};
        let mut editor = Editor::default();
        editor.load(Revision::parse(Format::Gabc, "%%\n(c4) A(g:) (::)\n").unwrap());
        editor
            .edit(0, |s| {
                s.groups[1].segments[0]
                    .events
                    .insert(1, Event::Division(Division::Maior));
                Ok(())
            })
            .unwrap();
        let text = recovery_source(&editor.current).unwrap();
        assert!(text.contains("A(g: :)"), "{text}");
    }

    #[test]
    fn a_rejected_change_is_atomic() {
        let mut editor = Editor::default();
        let original = Revision::parse(Format::Gabc, "%%\nA(g)").unwrap();
        editor.load(original.clone());
        let result = editor.edit(0, |s| {
            s.groups.clear();
            Err("falha".into())
        });
        assert!(result.is_err());
        assert_eq!(editor.revision().document, original.document);
        assert!(!editor.view().can_undo);
    }
}
