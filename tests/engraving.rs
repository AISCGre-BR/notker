//! Os testes locais independem do Gregorio. Os opcionais confrontam o
//! resultado real do compilador, sílaba por sílaba, inclusive nas barras.
use notker::document::Format;
use notker::music::{
    Element, Event, Glyph, GlyphKind, Liquescence, Mark, Onset, Orientation, Shape, parse_segments,
};
use std::io::Write;
use std::process::{Command, Stdio};

const STUDY: &str = include_str!("../examples/glifos.gabc");
const CHANT: &str = include_str!("visual/scores/556.gabc");

fn groups(notes: &str) -> Vec<Vec<GlyphKind>> {
    let segment = &parse_segments(notes, 0)[0];
    segment
        .elements()
        .into_iter()
        .filter_map(|element| match element {
            Element::Musical(glyphs) => Some(glyphs.iter().map(|g| g.kind).collect()),
            Element::Event(_) => None,
        })
        .collect()
}

#[test]
fn distinguishes_glyphs_from_elements() {
    use GlyphKind::*;
    assert_eq!(groups("ghgf"), [vec![Torculus], vec![Punctum]]);
    assert_eq!(groups("hvGF"), [vec![Virga, InclinataDescending]]);
    assert_eq!(groups("ghij"), [vec![Scandicus], vec![Punctum]]);
    assert_eq!(groups("ed_d."), [vec![Flexa], vec![Punctum]]);
    assert_eq!(groups("ghgih"), [vec![TorculusResupinusFlexus]]);
    assert_eq!(groups("gg"), [vec![Punctum, Punctum]]);
    assert_eq!(groups("g.g"), [vec![Punctum], vec![Punctum]]);
    assert_eq!(groups("ag"), [vec![Punctum], vec![Punctum]]);
    assert_eq!(groups("g!h"), [vec![Punctum, Space, Punctum]]);
    assert_eq!(groups("g/h"), [vec![Punctum], vec![Punctum]]);
    assert_eq!(groups("gxg"), [vec![Alteration, Punctum]]);
    assert_eq!(groups("gvgv"), [vec![Bivirga]]);
}

#[test]
fn liquescent_tails_and_special_shapes_change_grouping() {
    use GlyphKind::*;
    assert_eq!(groups("hgf~"), [vec![Ancus]]);
    assert_eq!(groups("hg[cs:c]f~"), [vec![Ancus]]);
    assert_eq!(groups("ghgf~"), [vec![TorculusLiquescens]]);
    assert_eq!(groups("ghOig"), [vec![SalicusFlexus]]);
    assert_eq!(groups("ghOi~g"), [vec![Salicus], vec![Punctum]]);
    assert_eq!(groups("-ghi"), [vec![Podatus], vec![Punctum]]);
    assert_eq!(groups("gWhg"), [vec![PesQuadratum], vec![Punctum]]);
    assert_eq!(groups("gWf"), [vec![Punctum], vec![Punctum]]);
    assert_eq!(groups("hvGF~"), [vec![Virga, InclinataDescending]]);
    assert_eq!(groups("hvG~F~"), [vec![Virga], vec![InclinataAscending]]);
}

#[test]
fn attack_and_ending_are_independent() {
    let segments = parse_segments("-gh~", 0);
    let elements = segments[0].elements();
    let [Element::Musical(glyphs)] = elements.as_slice() else {
        panic!("esperava um único elemento musical")
    };
    assert_eq!(glyphs.len(), 1);
    assert_eq!(glyphs[0].kind, GlyphKind::Podatus);
    assert_eq!(glyphs[0].onset, Onset::InitioDebilis);
    assert_eq!(glyphs[0].tail, Some(Liquescence::Deminutus));
}

#[test]
fn automatic_fusion_preserves_the_source_and_note_marks() {
    use GlyphKind::*;
    assert_eq!(groups("@[ghg]"), groups("g@hg"));
    assert_eq!(groups("@[hgh]"), [vec![Porrectus]]);
    assert_eq!(groups("@[ghgih]"), [vec![Punctum, Flexa, Flexa]]);
    let parts = parse_segments("@[gg~]", 0);
    let elements = parts[0].elements();
    let Element::Musical(glyphs) = &elements[1] else {
        panic!("fusão ausente")
    };
    assert_eq!(glyphs[1].onset, Onset::Fused);
    assert_eq!(glyphs[1].tail, None);
    let note = glyphs[1].notes().next().unwrap();
    assert_eq!(note.onset, Onset::Normal);
    assert_eq!(note.liquescence(), Some(Liquescence::Deminutus));
}

#[test]
fn oriscus_looks_past_unisons_and_respects_explicit_orientation() {
    use GlyphKind::*;
    let mut doc = Format::Gabc
        .parse("%%\n(c4) A(ghO) B(h) C(i) D(ghO1) E(f)")
        .unwrap();
    let score = doc.scores_mut().next().unwrap();
    let kind = |index: usize, score: &notker::music::Score| {
        let groups = score.engraving();
        let Element::Musical(glyphs) = &groups[index][0] else {
            panic!("glifo ausente")
        };
        glyphs[0].kind
    };
    assert_eq!(kind(1, score), PesAscendensOriscus);
    score.notes_mut().nth(3).unwrap().position =
        notker::music::StaffPosition::from_letter('g').unwrap();
    assert_eq!(kind(1, score), PesDescendensOriscus);
    assert_eq!(kind(4, score), PesAscendensOriscus);
    assert_eq!(score.groups[1].notation(), "ghO");
}

#[test]
fn study_keeps_its_notation_through_both_formats() {
    let doc = Format::Gabc.parse(STUDY).unwrap();
    let original = doc.scores().next().unwrap();
    assert_eq!(original.notes().count(), 72);
    for format in [Format::Gabc, Format::Gly] {
        let output = format.write(&doc).unwrap();
        let read = format.parse(&output.files[0]).unwrap();
        let score = read.scores().next().unwrap();
        assert!(original.events().eq(score.events()));
        assert_eq!(original.engraving(), score.engraving());
    }
}

#[test]
fn events_remain_in_order_even_with_uninterpreted_input() {
    for segment in parse_segments("c4gh!i[abc]gf,:z|vi|gvv//hg$X|ta|@[ghg~]j@i|vi", 1) {
        let mut events = vec![];
        for element in segment.elements() {
            match element {
                Element::Event(event) => events.push(event),
                Element::Musical(glyphs) => {
                    for glyph in glyphs {
                        events.extend(glyph.events);
                    }
                }
            }
        }
        assert_eq!(events.len(), segment.events.len());
        assert!(
            events
                .into_iter()
                .zip(&segment.events)
                .all(|(a, b)| std::ptr::eq(a, b))
        );
    }
}

#[test]
fn chant_counts_match_gregorio_6_2() {
    let doc = Format::Gabc.parse(CHANT).unwrap();
    let score = doc.scores().next().unwrap();
    let mut elements = 0;
    let mut glyphs = 0;
    for segment in score.groups.iter().flat_map(|group| &group.segments) {
        for element in segment.elements() {
            if let Element::Musical(music) = element {
                elements += 1;
                // O Gregorio não conta como glifo a separação interna (g!h).
                glyphs += music.iter().filter(|g| g.kind != GlyphKind::Space).count();
            }
        }
    }
    assert_eq!((elements, glyphs, score.notes().count()), (27, 35, 58));
}

// O dump expande abreviações e usa o número de notas no nome dos inclinata.
fn glyph_name(glyph: &Glyph<'_>) -> String {
    use GlyphKind::*;
    match glyph.kind {
        InclinataAscending => format!("{}_PUNCTA_INCLINATA_ASCENDENS", glyph.events.len()),
        InclinataDescending => format!("{}_PUNCTA_INCLINATA_DESCENDENS", glyph.events.len()),
        InclinataMixed => "PUNCTA_INCLINATA".into(),
        other => format!("{other:?}").to_ascii_uppercase(),
    }
}

// Valores do campo liquescentia no dump. O ataque e a terminação são independentes.
fn flags(glyph: &Glyph<'_>) -> u8 {
    let head = match glyph.onset {
        Onset::Normal => 0,
        Onset::InitioDebilis => 16,
        Onset::Fused => 32,
    };
    let tail = match glyph.tail {
        None => 0,
        Some(Liquescence::Deminutus) => 1,
        Some(Liquescence::AuctusAscending) => 2,
        Some(Liquescence::AuctusDescending) => 4,
    };
    head | tail
}

fn glyph_signature(glyph: &Glyph<'_>) -> String {
    let mut result = glyph_name(glyph).replace('_', "");
    if flags(glyph) != 0 {
        result.push_str(&format!(":{}", flags(glyph)));
    }
    for event in glyph.events {
        match event {
            Event::Note(note) => {
                let count = match note.shape {
                    Shape::Bivirga | Shape::Distropha => 2,
                    Shape::Trivirga | Shape::Tristropha => 3,
                    _ => 1,
                };
                result.extend(std::iter::repeat_n(note.position.letter(), count));
                match note.shape {
                    Shape::Oriscus | Shape::OriscusScapus => {
                        result.push_str(if note.shape == Shape::Oriscus {
                            "o"
                        } else {
                            "O"
                        });
                        result.push(if note.liquescence() == Some(Liquescence::Deminutus) {
                            '~'
                        } else if glyph.orientation == Some(Orientation::Ascending) {
                            '1'
                        } else {
                            '0'
                        });
                    }
                    Shape::Quilisma | Shape::QuilismaQuadratum => result.push('w'),
                    Shape::Linea => result.push('='),
                    Shape::LineaPunctum => result.push('R'),
                    Shape::Punctum if note.marks.contains(&Mark::Special(0)) => result.push('R'),
                    _ => (),
                }
            }
            Event::Accidental { position, .. } => result.push(position.letter()),
            _ => (),
        }
    }
    result
}

fn element_signature(element: Element<'_>) -> String {
    match element {
        Element::Event(Event::Division(_)) => "|BAR".into(),
        Element::Event(Event::Break { .. }) => "|BREAK".into(),
        Element::Event(Event::Custos(notker::music::Custos::Manual(position))) => {
            format!("|CUSTOS{}", position.letter())
        }
        Element::Event(Event::Clef(_)) => "|CLEF".into(),
        // O corte simples já aparece como uma fronteira no dump.
        Element::Event(Event::Space(s)) if s == "/" => String::new(),
        Element::Event(Event::Space(_)) => "|SPACE".into(),
        Element::Event(Event::Directive(s)) if matches!(s.as_str(), "@[" | "]") => String::new(),
        // As chaves de polifonia e os arcos aparecem como instruções de TeX,
        // fora do agrupamento melódico. test:summary verifica a saída gráfica.
        Element::Event(Event::Opaque(s)) if matches!(s.as_str(), "{" | "}") => String::new(),
        Element::Event(Event::Directive(s))
            if s.starts_with("[ob:") || s.starts_with("[ocb:") || s.starts_with("[ocba:") =>
        {
            String::new()
        }
        Element::Event(event) => panic!("Evento fora da amostra: {event}"),
        Element::Musical(glyphs) => {
            let names = glyphs.iter().map(glyph_signature).collect::<Vec<_>>();
            format!("| {}", names.join(" "))
        }
    }
}

fn notker(source: &str) -> Vec<(String, String)> {
    let doc = Format::Gabc.parse(source).unwrap();
    let score = doc.scores().next().unwrap();
    // O Gregorio extrai a clave inicial, inclusive quando está em Pó(c3eh/hi).
    let mut groups: Vec<_> = score.groups.iter().zip(score.engraving()).collect();
    if let Some((_, first)) = groups.first_mut()
        && matches!(first.first(), Some(Element::Event(Event::Clef(_))))
    {
        first.remove(0);
        if first.is_empty() {
            groups.remove(0);
        }
    }
    groups
        .into_iter()
        .map(|(group, elements)| {
            let signature = elements.into_iter().map(element_signature).collect();
            (group.notation(), signature)
        })
        .collect()
}

fn gregorio(source: &str) -> Vec<String> {
    let executable = std::env::var_os("GREGORIO").unwrap_or_else(|| "gregorio".into());
    let mut child = Command::new(executable)
        .args(["-s", "-S", "-F", "dump"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("Gregorio no PATH ou em GREGORIO");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let dump = String::from_utf8(output.stdout).unwrap();
    let mut result = Vec::new();
    for syllable in dump.split("(GRE_SYLLABLE)").skip(1) {
        let mut line = String::new();
        for row in syllable.lines() {
            let mut fields = row.split_whitespace();
            match fields.next() {
                Some("type") => match fields.nth(1) {
                    Some("(GRE_ELEMENT)") => line.push('|'),
                    Some("(GRE_BAR)") => line.push_str("|BAR"),
                    Some("(GRE_END_OF_LINE)") => line.push_str("|BREAK"),
                    Some("(GRE_CUSTOS)") => line.push_str("|CUSTOS"),
                    Some("(GRE_CLEF)") => line.push_str("|CLEF"),
                    Some("(GRE_SPACE)") if row.starts_with("       ") => line.push_str(" SPACE"),
                    Some("(GRE_SPACE)") => line.push_str("|SPACE"),
                    _ => (),
                },
                Some("glyph_type") => {
                    let name = fields
                        .nth(1)
                        .unwrap()
                        .strip_prefix("(G_")
                        .unwrap()
                        .trim_end_matches(')');
                    line.push(' ');
                    line.push_str(&name.replace('_', ""));
                }
                // O dump também imprime o campo nas notas individuais.
                Some("liquescentia") if row.starts_with("       liquescentia ") => {
                    line.push(':');
                    line.push_str(fields.next().unwrap());
                }
                Some("shape") => line.push_str(match fields.nth(1) {
                    Some("(S_ORISCUS_ASCENDENS)") => "o1",
                    Some("(S_ORISCUS_DESCENDENS)") => "o0",
                    Some("(S_ORISCUS_DEMINUTUS)") => "o~",
                    Some("(S_ORISCUS_SCAPUS_ASCENDENS)") => "O1",
                    Some("(S_ORISCUS_SCAPUS_DESCENDENS)") => "O0",
                    Some("(S_QUILISMA)") => "w",
                    Some("(S_LINEA)") => "=",
                    Some("(S_LINEA_PUNCTUM)") => "R",
                    _ => "",
                }),
                Some("pitch") => line.push_str(fields.next().unwrap()),
                _ => (),
            }
        }
        result.push(line);
    }
    assert!(!result.is_empty(), "Dump sem sílabas");
    result
}

fn compare(source: &str) {
    let actual = notker(source);
    let expected = gregorio(source);
    assert_eq!(actual.len(), expected.len());
    for (i, ((notation, got), wanted)) in actual.into_iter().zip(expected).enumerate() {
        assert_eq!(got, wanted, "sílaba {} ({notation})", i + 1);
    }
}

#[test]
#[ignore = "requer o executável gregorio"]
fn compare_summary() {
    compare(include_str!("../examples/resumo-gabc.gabc"));
}

#[test]
#[ignore = "requer o executável gregorio"]
fn compare_gregorio() {
    compare(CHANT);
    compare(STUDY);
    let mut source = String::from("name: Agrupamentos;\n%%\n(c4)");
    for notes in contours() {
        source.push_str(&format!(" A({notes})"));
    }
    for notes in [
        "ghgf", "hvGF", "ghij", "g_h_g", "g.h", "g.g", "g!h", "g/h", "g/0h", "g/!h", "g//h", "g h",
        "gh/ig", "hvv", "gvgv", "gxf", "gqh", "ag", "gfG", "gfgf", "ghgih", "g:zh", "c3hg",
    ] {
        source.push_str(&format!(" A({notes})"));
    }
    compare(&source);
}

fn contours() -> Vec<String> {
    let mut result = Vec::new();
    // Todos os 363 contornos de uma a cinco notas em três alturas.
    for length in 1..=5 {
        for mut number in 0..3usize.pow(length) {
            let mut notes = String::new();
            for _ in 0..length {
                notes.push(['f', 'g', 'h'][number % 3]);
                number /= 3;
            }
            result.push(notes);
        }
    }
    result
}

#[test]
#[ignore = "requer o executável gregorio"]
fn compare_liquescence_and_fusion() {
    for (prefix, suffix) in [
        ("", "~"),
        ("", "<"),
        ("", ">"),
        ("-", ""),
        ("@[", "]"),
        ("@[", "~]"),
    ] {
        let mut source = String::from("name: Variantes;\n%%\n(c4)");
        for notes in contours() {
            source.push_str(&format!(" A({prefix}{notes}{suffix})"));
        }
        compare(&source);
    }
}

#[test]
#[ignore = "requer o executável gregorio"]
fn compare_special_glyphs() {
    let mut source = String::from("name: Especiais;\n%%\n(c4)");
    for notes in [
        // A ordem das quatro primeiras sílabas testa a orientação entre grupos.
        "ghO",
        "i",
        "ghO",
        "g",
        "ghO0i",
        "ghO1g",
        "ghOi",
        "ghOig",
        "ghOi~",
        "ghOi>",
        "ghOig~",
        "goi",
        "go0i",
        "go1f",
        "ho~",
        "ho<i",
        "go>h",
        "go0",
        "go1",
        "gOh",
        "hOij",
        // Quilisma e quadratum.
        "gwh",
        "gwhi",
        "gwhg",
        "gwhgf~",
        "gWj",
        "gWf",
        "gqh",
        "gqf",
        "gqhg",
        // Stropha, virga, linea e inclinata.
        "gs>",
        "gs<",
        "gs~",
        "gss<",
        "gsss>",
        "gvv<",
        "gV>",
        "g=",
        "gR",
        "hvGF~",
        "G~F~",
        // Fusões explícitas e ataques combinados com terminações.
        "g@h",
        "g@hg~",
        "f@g@h",
        "gh@i",
        "gv@h",
        "g@hi",
        "-gh~",
        "-ghg~",
        "g>h",
        "hg~f",
        // Fusões automáticas com mudanças de forma e separadores.
        "@[ghg~h]",
        "@[ghgfgh]",
        "@[gwhg]",
        "@[gvhg]",
        "@[g@hgf]",
        "@[-ghg]",
        "@[g!h]",
        "@[g/h]",
        "f@[ghg]i",
    ] {
        source.push_str(&format!(" A({notes})"));
    }
    compare(&source);
}

#[test]
#[ignore = "requer os exemplos locais e o executável gregorio"]
fn compare_chants() {
    for name in [
        "examples/FactusEst.gabc",
        "doc/veni.gabc",
        "doc/omnes.gabc",
        "doc/factus.gabc",
        "examples/PopulusSion.gabc",
    ] {
        let path = format!("reference/gregorio/gregorio-6.2.0/{name}");
        compare(&std::fs::read_to_string(path).unwrap());
    }
}
