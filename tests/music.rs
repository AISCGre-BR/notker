use notker::music::{
    self, Accidental, Boundary, ClefKind, Custos, Division, Event, Item, Mark, NeumeKind, Onset,
    PitchClass, Placement, Shape, StaffPosition,
};
use notker::{conversion, gabc, gly};

fn score(source: &str) -> music::Score {
    conversion::from_gabc(&gabc::parse(source).unwrap())
}

fn position(letter: char) -> StaffPosition {
    StaffPosition::from_letter(letter).unwrap()
}

#[test]
fn both_sources_produce_the_same_events_and_alignment() {
    let gabc = score("%%\n(c4) A(gh)(,)men.(f.) (::)");
    let doc = conversion::from_gly(&gly::parse("\\m c4 gh , f. ::\n\\l A -- men.").unwrap());
    let gly = doc.scores().next().unwrap();
    assert!(gabc.events().eq(gly.events()));
    assert_eq!(gabc.groups.len(), gly.groups.len());
    for (a, b) in gabc.groups.iter().zip(&gly.groups) {
        assert_eq!(a.lyric, b.lyric);
        assert_eq!(a.before, b.before);
    }
    assert_eq!(gly.groups[2].before, Boundary::Continue);
    assert_eq!(gly.groups[3].before, Boundary::Continue);
    assert_eq!(gly.notes().count(), 3);
    assert_eq!(
        gly.notes().last().unwrap().marks,
        [Mark::Mora(Placement::Auto)]
    );
}

#[test]
fn editing_an_owned_note_reclassifies_and_exports_both_formats() {
    let mut music = score(&String::from(
        "name: Kyrie;\n%%\n(c4) Ky(gh)ri(g)e(f.) (::)",
    ));
    let kind = |s: &music::Score| s.groups[1].segments[0].neumes().next().unwrap().kind;
    assert_eq!(kind(&music), NeumeKind::Pes);
    music.notes_mut().nth(1).unwrap().position = position('f');
    assert_eq!(kind(&music), NeumeKind::Clivis);

    let gabc = conversion::to_gabc(&music).unwrap().text;
    assert_eq!(gabc, "name: Kyrie;\n%%\n(c4) Ky(gf)ri(g)e(f.) (::)\n");
    let gly = conversion::to_gly(&music).text;
    assert!(gly.contains("\\m c4 gf g f. ::"));
    let back = conversion::from_gly(&gly::parse(&gly).unwrap());
    assert!(music.events().eq(back.scores().next().unwrap().events()));
    assert!(music.events().eq(score(&gabc).events()));
}

#[test]
fn typed_changes_to_clef_marks_and_bars_reach_the_writer() {
    let mut music = score("%%\n(c4) A(g.) (::)");
    let Event::Clef(clef) = &mut music.groups[0].segments[0].events[0] else {
        panic!()
    };
    clef.kind = ClefKind::F;
    clef.flat = true;
    clef.line = 3;
    let first = music.notes_mut().next().unwrap();
    first.shape = Shape::Virga;
    first.marks[0] = Mark::VerticalEpisema(Placement::Above);
    music.groups[2].segments[0].events[0] = Event::Division(Division::Minor);
    assert_eq!(
        conversion::to_gabc(&music).unwrap().text,
        "%%\n(fb3) A(gv'1) (;)\n"
    );
}

#[test]
fn notes_follow_the_active_primary_clef_and_staff_limits() {
    let music = score("staff-lines: 5;\n%%\n(g) (c4@f3) (j) (c3h) (fb3h) (p)");
    let pitches: Vec<_> = music.notes_with_pitch().map(|(_, pitch)| pitch).collect();
    use PitchClass::*;
    assert_eq!(pitches, [None, Some(Do), Some(Do), Some(Fa), Some(Fa)]);
    assert_eq!(
        position('n').step(1, music.staff_lines()),
        Some(position('p'))
    );
    assert_eq!(position('m').step(1, 4), None);
    assert_eq!(position('a').step(-1, 4), None);
    assert_eq!(StaffPosition::from_letter('o'), None);
}

#[test]
fn recognizes_accidentals_custos_and_breaks_without_singing_them() {
    let music = score("%%\n(c4gx?hyj##kXg+z0[nocustos]z+Z-;4:?::)");
    assert_eq!(music.notes().count(), 0);
    let events: Vec<_> = music.events().collect();
    assert!(matches!(
        events[1],
        Event::Accidental {
            kind: Accidental::ParenthesizedFlat,
            ..
        }
    ));
    assert!(matches!(
        events[3],
        Event::Accidental {
            kind: Accidental::ConditionalSharp,
            ..
        }
    ));
    assert_eq!(events[5], &Event::Custos(Custos::Manual(position('g'))));
    assert_eq!(events[6], &Event::Custos(Custos::Automatic));
    assert_eq!(events[7], &Event::Custos(Custos::Suppressed));
    assert_eq!(
        events[8],
        &Event::Break {
            ragged: false,
            custos: Some(true)
        }
    );
    assert_eq!(
        events[9],
        &Event::Break {
            ragged: true,
            custos: Some(false)
        }
    );
    assert_eq!(events[10], &Event::Division(Division::Dominican(4)));
    assert_eq!(events[11], &Event::Division(Division::DottedMaior));
    assert_eq!(events[12], &Event::Division(Division::Finalis));
}

#[test]
fn keeps_nabc_separate_from_notes_in_both_formats() {
    let source = "nabc-lines: 2;\n%%\nAl(f!gwh|ql||ef||pu)";
    let music = score(source);
    let segments = &music.groups[0].segments;
    assert_eq!(segments.len(), 2);
    assert_eq!(segments[0].nabc, ["ql", ""]);
    assert_eq!(segments[1].nabc, ["", "pu"]);
    assert_eq!(music.notes().count(), 5);
    assert_eq!(music.notes().nth(1).unwrap().shape, Shape::Quilisma);

    let mut doc =
        conversion::from_gly(&gly::parse("nabc-lines: 2\n\\m f!gwh|ql||ef||pu\n\\l Al").unwrap());
    let piece = doc.scores_mut().next().unwrap();
    assert_eq!(piece.groups[0].segments, *segments);
    piece.notes_mut().last().unwrap().position = position('g');
    assert_eq!(piece.groups[0].notation(), "f!gwh|ql||eg||pu");
}

#[test]
fn separates_escaped_pipes_and_preserves_unknown_text() {
    for raw in [
        "",
        " ",
        "g[alt:abc$|d]h|vi",
        "g|abc$|def|h|",
        "g||",
        "g$|h",
        "čΩ€g",
        "g[cs:t]//h",
        "gvvisss",
        "g<nlba>h</nlba>",
        "@[gh]",
        "[[gh]]",
        "-g~@hR_01'0..",
    ] {
        let group = music::Group {
            comments: vec![],
            line: 1,
            lyric: None,
            before: Boundary::Word,
            segments: music::parse_segments(raw, 1),
        };
        assert_eq!(group.notation(), raw);
    }
    let music = score("%%\n(g[alt:abc$|d]h) (@[ij]) ([[kl]]) (vΩ)");
    assert_eq!(music.notes().count(), 6);
    assert!(!music.groups[0].has_nabc());
    assert!(matches!(music.events().last(), Some(Event::Opaque(text)) if text == "Ω"));
}

#[test]
fn parses_note_shapes_marks_and_spacings() {
    let music = score("%%\n(-g~@hv.0'1_23H2go1gO0gWgvvgsss//[alt:abc])");
    let notes: Vec<_> = music.notes().collect();
    assert_eq!(notes[0].onset, Onset::InitioDebilis);
    assert_eq!(notes[0].marks, [Mark::Deminutus]);
    assert_eq!(notes[1].onset, Onset::Fused);
    assert_eq!(
        notes[1].marks,
        [
            Mark::Mora(Placement::Below),
            Mark::VerticalEpisema(Placement::Above),
            Mark::HorizontalEpisema("23".into())
        ]
    );
    assert_eq!(notes[2].shape, Shape::Inclinatum);
    assert_eq!(notes[3].shape, Shape::Oriscus);
    assert_eq!(notes[4].shape, Shape::OriscusScapus);
    assert_eq!(notes[5].shape, Shape::QuilismaQuadratum);
    assert_eq!(notes[6].shape, Shape::Bivirga);
    assert_eq!(notes[7].shape, Shape::Tristropha);
}

#[test]
fn derives_simple_neumes_and_keeps_complex_runs_unclassified() {
    use NeumeKind::*;
    let music = score("%%\n(g/gh/hg/ghg/hgh/ghi/ivHG/ghij)");
    let segment = &music.groups[0].segments[0];
    let kinds: Vec<_> = segment.neumes().map(|n| n.kind).collect();
    assert_eq!(
        kinds,
        [
            Punctum, Pes, Clivis, Torculus, Porrectus, Scandicus, Climacus, Other
        ]
    );
    assert_eq!(segment.neumes().nth(1).unwrap().notes().count(), 2);
}

#[test]
fn retains_document_order_and_unmatched_lyrics() {
    let text = "\\header\ntitle: Missa\n\\markup Intróito\n\\score\n\\m c4 g\n\\l ! Extra\n\\score\n\\m f3 h\n\\l B";
    let doc = conversion::from_gly(&gly::parse(text).unwrap());
    assert!(matches!(
        doc.items.as_slice(),
        [
            Item::Header(_),
            Item::Markup { .. },
            Item::Score(_),
            Item::Score(_)
        ]
    ));
    let mut scores = doc.scores();
    let first = scores.next().unwrap();
    assert_eq!(first.groups[0].lyric, None);
    assert_eq!(first.groups[1].lyric.as_deref(), Some(""));
    assert_eq!(first.pending_lyrics[0].text, "Extra");
    assert_eq!(scores.next().unwrap().groups[1].lyric.as_deref(), Some("B"));
}

#[test]
fn exports_an_edited_collection_from_one_owned_document() {
    let mut doc = conversion::from_gly(
        &gly::parse(
            "\\header\ntitle: Missa\n\\score\n\\m g\n\\l A\n\\markup Texto\n\\score\n\\m h\n\\l B",
        )
        .unwrap(),
    );
    let last = doc.scores_mut().last().unwrap();
    last.notes_mut().next().unwrap().position = position('j');
    let gly = conversion::document_to_gly(&doc);
    assert!(gly.text.starts_with("\\header\ntitle: Missa\n\\score\n"));
    assert!(gly.text.contains("\\markup Texto\n\\score\n\\m j"));
    let reread = conversion::from_gly(&gly::parse(&gly.text).unwrap());
    let gabc = conversion::document_to_gabc(&reread).unwrap();
    assert_eq!(gabc.scores, ["%%\nA(g)\n", "%%\nB(j)\n"]);
}

#[test]
fn undeclared_nabc_never_turns_annotation_letters_into_notes() {
    let music = score("%%\nA(g|abc|fi)");
    assert_eq!(music.notes().count(), 1);
    assert_eq!(music.groups[0].segments[0].nabc, ["abc", "fi"]);
    assert_eq!(music.groups[0].notation(), "g|abc|fi");
    assert_eq!(conversion::to_gabc(&music).unwrap().warnings.len(), 1);
}

#[test]
fn out_of_staff_gabc_tokens_stay_literal_and_do_not_become_notes() {
    let source = "%%\n(c4) A(mnopq) B(g) (n+ p#)";
    let music = score(source);
    assert_eq!(
        music
            .notes()
            .map(|n| n.position.letter())
            .collect::<String>(),
        "mg"
    );
    assert_eq!(music.groups[1].notation(), "mnopq");
    assert_eq!(music.groups[3].notation(), "n+ p#");
    assert_eq!(
        gabc::positions(source)
            .unwrap()
            .iter()
            .map(|g| g.notes.len())
            .collect::<Vec<_>>(),
        [0, 1, 1, 0]
    );
    let five = score("staff-lines: 5;\n%%\n(c4) A(mnopq)");
    assert_eq!(
        five.notes()
            .map(|n| n.position.letter())
            .collect::<String>(),
        "mnp"
    );
    let three = score("staff-lines: 3;\n%%\n(c3) A(jklm)");
    assert_eq!(
        three
            .notes()
            .map(|n| n.position.letter())
            .collect::<String>(),
        "jk"
    );
}

#[test]
fn clefs_respect_staff_lines_and_preserve_invalid_spelling() {
    use notker::music::{Event, parse_staff_segments};
    for lines in 2..=5 {
        for key in ["c", "cb", "f", "fb", "@c", "@fb"] {
            for line in 0..=6 {
                let text = format!("{key}{line}");
                let segments = parse_staff_segments(&text, 0, lines);
                let event = &segments[0].events[0];
                assert_eq!(segments[0].events.len(), 1, "{text}");
                assert_eq!(event.to_string(), text);
                assert_eq!(matches!(event, Event::Clef(_)), (1..=lines).contains(&line),
                    "{text} on {lines} lines");
            }
        }
    }
    let invalid = score("%%\n(f5) A(g) (c0) B(h) (cb6)");
    assert_eq!(invalid.notes().count(), 2);
    assert!(invalid.groups.iter().flat_map(|g| &g.segments).flat_map(|s| &s.events)
        .all(|event| !matches!(event, Event::Clef(_))));
}
