use notker::conversion;
use notker::gly::{self, Content};

fn convert(source: &str) -> conversion::GabcExport {
    conversion::document_to_gabc(&conversion::from_gly(&gly::parse(source).unwrap())).unwrap()
}

#[test]
fn preserves_layout_and_writes_edits_from_parsed_tokens() {
    let source = "\u{feff}% introdução\r\n  \\score\nname:\tKyrie  % título\r\n\\m  c4\t(gh h)  g ::\n\\l Ky -- rie";
    let mut doc = gly::parse(source).unwrap();
    assert_eq!(gly::write(&doc), source);
    let Content::Header { value, .. } = &mut doc.lines[2].content else {
        panic!()
    };
    *value = "Kýrie";
    let Content::Music(notes) = &mut doc.lines[3].content else {
        panic!()
    };
    notes[1].text = "gf h";
    let Content::Lyrics(lyrics) = &mut doc.lines[4].content else {
        panic!()
    };
    lyrics[0].text = "Ký";

    let written = gly::write(&doc);
    assert_eq!(written, source.replace("Ky", "Ký").replace("gh h", "gf h"));
    assert_eq!(
        convert(&written).scores,
        ["% introdução\n% título\nname: Kýrie;\n%%\n(c4) Ký(gf h)rie(g) (::)\n"]
    );
}

#[test]
fn shares_alignment_across_blocks_with_explicit_overrides() {
    let result = convert("\\lyrics\nA -- men.\n\\m c4 g ,\nV.\n\\music\nh () ::\n");
    assert_eq!(result.scores, ["%%\n(c4) A(g)(,)men.(h)\nV.() (::)\n"]);
    assert!(result.warnings.is_empty());
}

#[test]
fn follows_reference_rules_for_controls_and_reserved_tokens() {
    let result = convert(
        "\\m cb4 (g a) , h :: f3 ; i z0 j ()\n\\l A[Dois_termos] -- men * !V. !!Sal ! x -- y",
    );
    assert_eq!(
        result.scores,
        ["%%\n(cb4) A[Dois termos](g a)(,)men(h) *(::) (f3) V.(;) !Sal(i) (z0) x(j)y()\n"]
    );
}

#[test]
fn preserves_multiple_nabc_fields_and_duplicate_headers() {
    let result = convert(
        "annotation: Ant.\nannotation: VIII\nnabc-lines: 2\n\\m g|pu||h||vi i|pe|\nA -- men",
    );
    assert_eq!(
        result.scores,
        ["annotation: Ant.;\nannotation: VIII;\nnabc-lines: 2;\n%%\nA(g|pu||h||vi)men(i|pe|)\n"]
    );
    assert_eq!(result.warnings.len(), 1);
    assert!(result.warnings[0].message.contains("NABC"));
}

#[test]
fn separates_scores_from_markup_and_document_headers() {
    let source = "\\header\ntitle: Missa\n\\markup Título\n\\score\n\\score\nname: A\n\\m c4 g\n\\l A\n\\markup\nRubrica\n\\score\nname: B\n\\m h\n\\l B\n";
    let doc = gly::parse(source).unwrap();
    assert_eq!(gly::write(&doc), source);
    let result = conversion::document_to_gabc(&conversion::from_gly(&doc)).unwrap();
    assert_eq!(
        result.scores,
        ["name: A;\n%%\n(c4) A(g)\n", "name: B;\n%%\nB(h)\n"]
    );
    assert_eq!(result.warnings.len(), 2);
}

#[test]
fn warns_and_retains_unmatched_lyrics_and_custom_fields() {
    let result =
        convert("custom-header: exemplo\nlanguage: latin\n\\m g ::\n\\l Sal -- ve Re -- gí -- na");
    assert_eq!(
        result.scores,
        [
            "% custom-header: exemplo;\nlanguage: latin;\n%%\nSal(g)(::)\n% Letra sem música: ve Re -- gí -- na\n"
        ]
    );
    assert_eq!(result.warnings.len(), 2);
    assert_eq!(result.warnings[1].line, 4);
}

#[test]
fn rejects_malformed_groups_and_detects_no_score() {
    for source in [
        "% nota\n\\m (g h",
        "name: Exemplo\n\\m a b)",
        "\\header\nsem campo",
    ] {
        assert_eq!(gly::parse(source).unwrap_err().line, 2);
    }
    for source in ["", "% só comentário", "\\markup Texto\n\\score\n"] {
        let doc = gly::parse(source).unwrap();
        assert_eq!(gly::write(&doc), source);
        assert!(conversion::document_to_gabc(&conversion::from_gly(&doc)).is_err());
    }
}

#[test]
fn protects_an_edited_group_with_spaces_and_an_escaped_parenthesis() {
    let mut doc = gly::parse("\\m g h\n\\l A -- men").unwrap();
    let Content::Music(groups) = &mut doc.lines[0].content else {
        panic!()
    };
    groups[0].text = "g[alt:x$) y]";
    let saved = gly::write(&doc);
    assert_eq!(saved, "\\m (g[alt:x$) y]) h\n\\l A -- men");
    assert_eq!(convert(&saved).scores, ["%%\nA(g[alt:x$) y])men(h)\n"]);
}
