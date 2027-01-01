//! Projeção da partitura para desenho. Os detalhes de sintaxe ficam no Rust.
use notker::music::*;
#[cfg(feature = "serde")]
use serde::Serialize;

#[derive(PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct Page {
    pub comments: Vec<String>,
    pub title: String,
    pub headers: Vec<(String, String)>,
    pub office: String,
    pub mode: String,
    pub lines: u8,
    pub groups: Vec<Column>,
    pub nabc: bool,
    #[cfg_attr(feature = "serde", serde(rename = "nabcLines"))]
    pub nabc_lines: usize,
}

#[derive(PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct Column {
    pub nabc: bool,
    pub segments: Vec<SegmentView>,
    pub comments: Vec<String>,
    pub lyric: String,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub chord: Option<ChordView>,
    pub joined: bool,
    pub symbols: Vec<Symbol>,
    #[cfg_attr(feature = "serde", serde(rename = "layoutControls"))]
    pub layout_controls: Vec<String>,
}

#[derive(PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct ChordView {
    pub text: String,
    pub prefix: String,
    pub rubric: String,
    /// Semitons relativos ao dó 4, calculados pelo modelo musical.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub voicing: Option<Vec<i16>>,
}

#[derive(PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct SegmentView {
    pub first: usize,
    pub count: usize,
    pub fields: Vec<String>,
}

/// Só a primeira nota leva os dados do glifo. Todas conservam o índice de edição.
#[derive(PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct GlyphStart {
    pub kind: String,
    pub count: usize,
    pub onset: String,
    pub orientation: Option<String>,
    #[cfg_attr(feature = "serde", serde(rename = "newElement"))]
    pub new_element: bool,
}

#[derive(PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct NoteView {
    pub index: usize,
    pub glyph: Option<Box<GlyphStart>>,
    pub position: char,
    pub shape: String,
    pub orientation: Option<&'static str>,
    pub onset: &'static str,
    pub pitch: Option<&'static str>,
    pub semitones: i16,
    pub cavum: bool,
    pub linea: bool,
    pub special: Option<u8>,
    pub overlay: bool,
    pub bracket: Option<String>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub chord: Option<ChordView>,
    pub extras: Vec<String>,
    pub mora: usize,
    pub dots: Vec<i8>,
    pub episemas: Vec<String>,
    pub ictus: i8,
    pub horizontal: bool,
    pub vertical: bool,
    pub liquescence: Option<&'static str>,
}

#[derive(PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "lowercase"))]
pub enum Symbol {
    Note(NoteView),
    Clef {
        key: char,
        line: u8,
        flat: bool,
    },
    Division {
        sign: String,
    },
    Accidental {
        position: char,
        sign: String,
    },
    Space {
        sign: String,
    },
    Break {
        ragged: bool,
        custos: Option<bool>,
    },
    Custos {
        pitch: Option<char>,
        suppressed: bool,
    },
}

// Para a audição, adotamos dó 5 e fá 4 como referências das claves.
// Uma mudança de clave reposiciona a melodia, sem mudar a oitava por acaso.
fn semitones(clef: Clef, position: StaffPosition) -> i16 {
    let reference = if clef.kind == ClefKind::C { 7 } else { 3 };
    let degree = reference + position.index() as i16 - (2 * i16::from(clef.line) + 1);
    let scale = [0, 2, 4, 5, 7, 9, if clef.flat { 10 } else { 11 }];
    scale[degree.rem_euclid(7) as usize] + 12 * degree.div_euclid(7)
}

fn side(placement: Placement) -> i8 {
    match placement {
        Placement::Above => -1,
        Placement::Auto => 0,
        Placement::Below => 1,
    }
}

fn comment_texts(comments: &[Comment]) -> Vec<String> {
    comments.iter().filter(|c| !notker::maestro::is_comment(&c.text)).map(|c| c.text.clone()).collect()
}

impl Page {
    /// Uma peça com os mesmos comentários do documento que for_document.
    pub fn for_piece(document: &Document, piece: usize) -> Option<Self> {
        let mut page = Self::from(document.scores().nth(piece)?);
        if piece == 0 {
            page.comments.splice(..0, comment_texts(&document.comments));
        }
        Some(page)
    }

    pub fn for_document(document: &Document) -> Vec<Self> {
        let mut pages: Vec<_> = document.scores().map(Self::from).collect();
        if let Some(first) = pages.first_mut() {
            first
                .comments
                .splice(..0, comment_texts(&document.comments));
        }
        pages
    }
}

fn project_group(
    elements: Vec<Element<'_>>,
    mut project: impl FnMut(&Event, Option<GlyphStart>) -> Option<Symbol>,
) -> Vec<Symbol> {
    let mut symbols = Vec::new();
    for element in elements {
        match element {
            Element::Event(Event::Opaque(t)) if t == "}" => {
                if let Some(Symbol::Note(note)) = symbols.last_mut() {
                    note.overlay = true;
                }
            }
            Element::Event(Event::Directive(t))
                if t.starts_with("[ob:") || t.starts_with("[ocb:") || t.starts_with("[ocba:") =>
            {
                if let Some(Symbol::Note(note)) = symbols.last_mut() {
                    note.bracket = Some(t.clone());
                }
            }
            Element::Event(event) => symbols.extend(project(event, None)),
            Element::Musical(glyphs) => {
                for (i, glyph) in glyphs.into_iter().enumerate() {
                    let mut start = Some(GlyphStart {
                        kind: format!("{:?}", glyph.kind),
                        count: glyph.events.len(),
                        onset: format!("{:?}", glyph.onset),
                        orientation: glyph.orientation.map(|o| format!("{o:?}")),
                        new_element: i == 0,
                    });
                    for event in glyph.events {
                        symbols.extend(project(event, start.take()));
                    }
                }
            }
        }
    }
    symbols
}

impl From<&Score> for Page {
    fn from(score: &Score) -> Self {
        let mut note_index = 0;
        let mut active_clef: Option<Clef> = None;
        let default_clef = Clef {
            kind: ClefKind::C,
            line: score.staff_lines(),
            flat: false,
            secondary: false,
        };
        let mut symbol = |event: &Event, glyph: Option<GlyphStart>| {
            Some(match event {
                Event::Note(note) => {
                    let index = note_index;
                    note_index += 1;
                    let pitch = active_clef.map(|c| c.pitch(note.position));
                    let marks = &note.marks;
                    Symbol::Note(NoteView {
                        index,
                        glyph: glyph.map(Box::new),
                        position: note.position.letter(),
                        shape: format!("{:?}", note.shape),
                        orientation: note.orientation().map(|o| match o {
                            Orientation::Ascending => "Ascending",
                            Orientation::Descending => "Descending",
                            Orientation::Upright => "Upright",
                        }),
                        onset: match note.onset {
                            Onset::Normal => "Normal",
                            Onset::Fused => "Fused",
                            Onset::InitioDebilis => "InitioDebilis",
                        },
                        pitch: pitch.map(|pitch| match pitch {
                            PitchClass::Do => "Do",
                            PitchClass::Re => "Re",
                            PitchClass::Mi => "Mi",
                            PitchClass::Fa => "Fa",
                            PitchClass::Sol => "Sol",
                            PitchClass::La => "La",
                            PitchClass::Si => "Si",
                        }),
                        semitones: semitones(active_clef.unwrap_or(default_clef), note.position),
                        cavum: marks.contains(&Mark::Cavum) || marks.contains(&Mark::Special(0)),
                        linea: marks.contains(&Mark::Special(0)),
                        special: marks.iter().rev().find_map(|m| match m {
                            Mark::Special(n @ 1..=5) => Some(*n),
                            _ => None,
                        }),
                        overlay: false,
                        bracket: None,
                        chord: None,
                        extras: marks
                            .iter()
                            .filter_map(|m| match m {
                                Mark::ChoralSign(t) => Some(format!("[cs:{t}]")),
                                Mark::NabcChoralSign(t) => Some(format!("[cn:{t}]")),
                                _ => None,
                            })
                            .collect(),
                        mora: marks.iter().filter(|m| matches!(m, Mark::Mora(_))).count(),
                        dots: marks
                            .iter()
                            .filter_map(|m| match m {
                                Mark::Mora(p) => Some(side(*p)),
                                _ => None,
                            })
                            .collect(),
                        episemas: marks
                            .iter()
                            .filter_map(|m| match m {
                                Mark::HorizontalEpisema(options) => Some(options.clone()),
                                _ => None,
                            })
                            .collect(),
                        ictus: marks
                            .iter()
                            .find_map(|m| match m {
                                Mark::VerticalEpisema(p) => Some(side(*p)),
                                _ => None,
                            })
                            .unwrap_or_default(),
                        horizontal: marks
                            .iter()
                            .any(|m| matches!(m, Mark::HorizontalEpisema(_))),
                        vertical: marks.iter().any(|m| matches!(m, Mark::VerticalEpisema(_))),
                        liquescence: note.liquescence().map(|tail| match tail {
                            Liquescence::Deminutus => "Deminutus",
                            Liquescence::AuctusAscending => "AuctusAscending",
                            Liquescence::AuctusDescending => "AuctusDescending",
                        }),
                    })
                }
                Event::Clef(clef) if !clef.secondary => {
                    active_clef = Some(*clef);
                    Symbol::Clef {
                        key: if clef.kind == ClefKind::C { 'c' } else { 'f' },
                        line: clef.line,
                        flat: clef.flat,
                    }
                }
                Event::Accidental { position, .. } => Symbol::Accidental {
                    position: position.letter(),
                    sign: event.to_string()[1..].to_owned(),
                },
                Event::Division(_) => Symbol::Division {
                    sign: event.to_string(),
                },
                Event::Space(sign) => Symbol::Space { sign: sign.clone() },
                Event::Break { ragged, custos } => Symbol::Break {
                    ragged: *ragged,
                    custos: *custos,
                },
                Event::Custos(c) => Symbol::Custos {
                    pitch: if let Custos::Manual(p) = c {
                        Some(p.letter())
                    } else {
                        None
                    },
                    suppressed: *c == Custos::Suppressed,
                },
                _ => return None,
            })
        };
        let mut first = 0;
        let mut groups: Vec<Column> = score
            .groups
            .iter()
            .zip(score.engraving())
            .map(|(group, elements)| Column {
                nabc: group.has_nabc(),
                segments: group
                    .segments
                    .iter()
                    .map(|s| {
                        let count = s.events.iter().filter(|e| e.note().is_some()).count();
                        let segment = SegmentView {
                            first,
                            count,
                            fields: s.nabc.clone(),
                        };
                        first += count;
                        segment
                    })
                    .collect(),
                comments: comment_texts(&group.comments),
                lyric: group.lyric.clone().unwrap_or_default(),
                chord: group.lyric.as_deref().and_then(|lyric| {
                    let a = notker::chords::annotation_in_lyric(lyric)?;
                    Some(ChordView { text: a.chord.to_string(), prefix: a.prefix.into(), rubric: a.rubric.into(), voicing: a.chord.voicing() })
                }),
                joined: group.before == Boundary::Continue,
                symbols: {
                    let mut symbols = project_group(elements, &mut symbol);
                    let notes = symbols.iter_mut().filter_map(|symbol| match symbol {
                        Symbol::Note(note) => Some(note),
                        _ => None,
                    });
                    for (note, positions) in notes.zip(notker::chords::note_annotations(group)) {
                        for directive in positions {
                            if let Some(a) = notker::chords::annotation(directive.text) {
                                note.chord = Some(ChordView {
                                    text: a.chord.to_string(),
                                    prefix: a.prefix.into(),
                                    rubric: a.rubric.into(),
                                    voicing: a.chord.voicing(),
                                });
                            }
                            note.extras.push(format!("[alt:{}]", directive.text));
                        }
                    }
                    let mut projected = symbols.iter_mut().filter(|s| matches!(s, Symbol::Note(_)));
                    for segment in &group.segments {
                        let mut pending = None;
                        for event in &segment.events {
                            match event {
                                Event::Note(_) => pending = projected.next(),
                                Event::Directive(t)
                                    if t.starts_with("[cs:")
                                        || t.starts_with("[cn:")
                                        || t.starts_with("[oll:")
                                        || t.starts_with("[ull:") =>
                                {
                                    if let Some(Symbol::Note(note)) = pending.as_deref_mut() {
                                        note.extras.push(t.clone());
                                    }
                                }
                                Event::Space(t) => {
                                    if let Some(Symbol::Note(note)) = pending.as_deref_mut() {
                                        note.extras.push(t.clone());
                                    }
                                }
                                Event::Directive(t)
                                    if matches!(
                                        t.as_str(),
                                        "@[" | "]" | "[[" | "]]" | "<nlba>" | "</nlba>"
                                    ) =>
                                {
                                    pending = None;
                                }
                                Event::Directive(_) => (),
                                _ => pending = None,
                            }
                        }
                    }
                    symbols
                },
                layout_controls: group
                    .segments
                    .iter()
                    .flat_map(|s| &s.events)
                    .filter_map(|e| match e {
                        Event::Directive(t) if matches!(t.as_str(), "<nlba>" | "</nlba>") => {
                            Some(t.clone())
                        }
                        _ => None,
                    })
                    .collect(),
            })
            .collect();
        // Os acidentes valem até o fim da palavra, uma divisão ou uma clave.
        let mut alterations = [None; 15];
        let mut clef = default_clef;
        for group in &mut groups {
            if !group.joined {
                alterations.fill(None);
            }
            for item in &mut group.symbols {
                match item {
                    Symbol::Clef { key, line, flat } => {
                        clef = Clef {
                            kind: if *key == 'c' {
                                ClefKind::C
                            } else {
                                ClefKind::F
                            },
                            line: *line,
                            flat: *flat,
                            secondary: false,
                        };
                        alterations.fill(None);
                    }
                    Symbol::Division { .. } => alterations.fill(None),
                    Symbol::Accidental { position, sign } => {
                        let pos = StaffPosition::from_letter(*position).unwrap();
                        alterations[pos.index() as usize] = Some(match sign.as_bytes()[0] {
                            b'x' | b'X' => -1,
                            b'#' => 1,
                            _ => 0,
                        });
                    }
                    Symbol::Note(NoteView {
                        position,
                        semitones: height,
                        ..
                    }) => {
                        let pos = StaffPosition::from_letter(*position).unwrap();
                        if let Some(delta) = alterations[pos.index() as usize] {
                            *height = semitones(
                                Clef {
                                    flat: false,
                                    ..clef
                                },
                                pos,
                            ) + delta;
                        }
                    }
                    _ => (),
                }
            }
        }
        Self {
            comments: comment_texts(&score.comments),
            headers: score
                .headers
                .iter()
                .map(|h| (h.name.clone(), h.value.clone()))
                .collect(),
            title: score.header("name").unwrap_or("Sem título").into(),
            office: score.header("office-part").unwrap_or_default().into(),
            mode: score.header("mode").unwrap_or_default().into(),
            lines: score.staff_lines(),
            groups,
            nabc_lines: score.nabc_lines(),
            nabc: score.groups.iter().any(Group::has_nabc),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use notker::document::Format;

    #[test]
    fn glyphs_keep_individual_note_indices_and_element_boundaries() {
        let document = Format::Gabc.parse("%%\n(c4) A(ghgf) B(hvGF)").unwrap();
        let page = Page::from(document.scores().next().unwrap());
        let notes = page
            .groups
            .iter()
            .flat_map(|col| &col.symbols)
            .filter_map(|s| match s {
                Symbol::Note(NoteView { index, glyph, .. }) => Some((
                    *index,
                    glyph
                        .as_ref()
                        .map(|g| (g.kind.as_str(), g.count, g.new_element)),
                )),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(
            notes,
            [
                (0, Some(("Torculus", 3, true))),
                (1, None),
                (2, None),
                (3, Some(("Punctum", 1, true))),
                (4, Some(("Virga", 1, true))),
                (5, Some(("InclinataDescending", 2, false))),
                (6, None),
            ]
        );
    }

    #[test]
    fn projection_omits_out_of_staff_notes_without_renumbering_valid_notes() {
        let document = Format::Gabc.parse("%%\n(c4) A(nopq) B(mng)").unwrap();
        let page = Page::from(document.scores().next().unwrap());
        let notes = page
            .groups
            .iter()
            .flat_map(|g| &g.symbols)
            .filter_map(|s| match s {
                Symbol::Note(n) => Some((n.index, n.position)),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(notes, [(0, 'm'), (1, 'g')]);
    }

    #[test]
    fn visual_projection_keeps_fusion_and_oriscus_context() {
        let doc = Format::Gabc
            .parse("%%\n(c4) A(@[ghg~]) B(ghO) C(i)")
            .unwrap();
        let page = Page::from(doc.scores().next().unwrap());
        let [
            _,
            Symbol::Note(NoteView {
                glyph: Some(flexa), ..
            }),
            Symbol::Note(NoteView {
                liquescence: Some(tail),
                ..
            }),
        ] = page.groups[1].symbols.as_slice()
        else {
            panic!("esperada flexa fundida")
        };
        assert_eq!(flexa.onset, "Fused");
        assert!(!flexa.new_element);
        assert_eq!(*tail, "Deminutus");
        let Symbol::Note(NoteView {
            glyph: Some(pes), ..
        }) = &page.groups[2].symbols[0]
        else {
            panic!("esperado pes")
        };
        assert_eq!(pes.kind, "PesAscendensOriscus");
        assert_eq!(pes.orientation.as_deref(), Some("Ascending"));
    }

    #[test]
    fn comments_follow_their_piece_and_group() {
        let document = Format::Gly
            .parse("% coleção\n\\score\n% peça\n\\m c4 g % neuma\n\\l A\n\\score\n\\m h\n")
            .unwrap();
        let pages = Page::for_document(&document);
        assert_eq!(pages[0].comments, ["coleção", "peça"]);
        assert_eq!(pages[0].groups[1].comments, ["neuma"]);
        assert!(pages[1].comments.is_empty());
        assert!(pages[1].groups[0].comments.is_empty());
    }

    #[test]
    fn code_example_projects_signs_and_custodes() {
        let document = Format::Gabc
            .parse(include_str!("../../examples/edicao-03.gabc"))
            .unwrap();
        let page = Page::from(document.scores().next().unwrap());
        let symbols = || page.groups.iter().flat_map(|g| &g.symbols);
        assert!(symbols().any(|s| matches!(
            s,
            Symbol::Break {
                custos: Some(false),
                ..
            }
        )));
        assert!(symbols().any(|s| matches!(
            s,
            Symbol::Custos {
                pitch: Some('h'),
                suppressed: false
            }
        )));
        assert!(
            symbols().any(
                |s| matches!(s, Symbol::Note(NoteView { episemas, .. }) if episemas.len() == 3)
            )
        );
        assert!(
            symbols().any(|s| matches!(s, Symbol::Note(NoteView { dots, .. }) if dots == &[0, 0]))
        );
        assert!(
            symbols().any(|s| matches!(s, Symbol::Note(NoteView { dots, .. }) if dots == &[1]))
        );
        assert!(symbols().any(|s| matches!(s, Symbol::Note(NoteView { ictus: -1, .. }))));
    }

    #[test]
    fn preview_follows_clef_changes_and_skips_nabc() {
        let document = Format::Gabc
            .parse("nabc-lines: 1;\n%%\n(c4) A(j|vi) (c3) B(h|ta)")
            .unwrap();
        let page = Page::from(document.scores().next().unwrap());
        assert!(page.nabc);
        for (index, group) in [1, 3].into_iter().enumerate() {
            let [
                Symbol::Note(NoteView {
                    index: id,
                    semitones: 12,
                    ..
                }),
            ] = page.groups[group].symbols.as_slice()
            else {
                panic!("esperado um dó por sílaba");
            };
            assert_eq!(*id, index);
        }
    }
}
