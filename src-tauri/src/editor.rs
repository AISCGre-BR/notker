//! O documento em memória é a fonte da partitura, do histórico e da gravação.
use crate::source::{SourceGroup, positions};
use notker::document::{Format, Revision};
use notker::music::Score;
use notker_render::Page;
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

pub type SharedEditor = Mutex<Editor>;

pub struct Editor {
    current: Arc<Revision>,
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
    dirty: bool,
    can_undo: bool,
    can_redo: bool,
    project: Option<Vec<(String, usize)>>,
    maestro: Vec<Vec<notker::maestro::MarkView>>,
    booklet: Vec<notker::document::BookletView>,
}

impl Default for Editor {
    fn default() -> Self {
        let current = Arc::new(Revision::parse(Format::Gabc, "%%\n").expect("GABC vazio válido"));
        Self {
            saved: Some(current.clone()),
            current,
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
        Ok(self.replace(next))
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
        if next != *self.current {
            self.past.push_back(self.current.clone());
            if self.past.len() > 100 {
                self.past.pop_front();
            }
            self.current = Arc::new(next);
            self.future.clear();
        }
        self.view()
    }

    pub(crate) fn history(&mut self, redo: bool) -> View {
        if redo {
            if let Some(next) = self.future.pop() {
                self.past
                    .push_back(std::mem::replace(&mut self.current, next));
            }
        } else if let Some(previous) = self.past.pop_back() {
            self.future
                .push(std::mem::replace(&mut self.current, previous));
        }
        self.view()
    }

    fn view(&self) -> View {
        View {
            pages: Page::for_document(&self.current.document),
            dirty: self.saved.as_ref() != Some(&self.current),
            can_undo: !self.past.is_empty(),
            can_redo: !self.future.is_empty(),
            project: self.current.project_groups(),
            maestro: self.current.maestro_views(),
            booklet: self.current.booklet_views(),
        }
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
