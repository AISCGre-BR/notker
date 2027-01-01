use notker::gabc;

#[test]
fn preserves_layout_comments_and_notation_byte_for_byte() {
    for source in [
        "%%",
        include_str!("elisoes.gabc"),
        "\u{feff}% título\r\n# crédito\n  name :\tKýrie ; % nome\r\n\r\n%%%\r\n",
        "annotation:I;\nannotation: II;\nbook: vol. I; p. 4\n  e vol. II;; % fim\n%%\n",
        "name: ;\n%%\n  (c4)\tKý(gh)% guardar\nri(g/h)e(g!h) (:) A(g)men.(f.) (::)\n",
        "%%\n% início\r\nAl% nota\r\n% outra\nlé[Tradução com espaços](g) ( ) ()  % fim",
        "%%\nA$%_$(a$)(g[alt:x$|y]) <v>(V.)</v>() <sp>*</sp>(::)\n",
        "nabc-lines: 2;\n%%\n(f3) Al(f!gwh|ql||ef||pu)le(h|vi|) (:)\n",
    ] {
        let score = gabc::parse(source).unwrap();
        assert_eq!(gabc::write(&score), source);
    }
}

#[test]
fn writes_edited_headers_lyrics_music_and_nabc_from_the_parsed_score() {
    let source = "% fonte\nname: Kyrie; % título\nnabc-lines: 1;\n%%\n(c4) Ky(gh|pe)% manter\nri(g/h|vi)e(g!h) (::)";
    let mut score = gabc::parse(source).unwrap();
    score.headers[0].value = "Kýrie".into();
    score.groups[1].lyric = "Ký".into();
    score.groups[1].fields[0] = "gf";
    score.groups[1].fields[1] = "cl";

    let saved = gabc::write(&score);
    assert_eq!(
        saved,
        "% fonte\nname: Kýrie; % título\nnabc-lines: 1;\n%%\n(c4) Ký(gf|cl)% manter\nri(g/h|vi)e(g!h) (::)"
    );
    let reopened = gabc::parse(&saved).unwrap();
    assert_eq!(reopened.groups[1].fields, ["gf", "cl"]);
    assert!(!reopened.groups[2].starts_word);
    assert_eq!(gabc::write(&reopened), saved);
}

#[test]
fn updates_word_breaks_without_losing_comments() {
    let mut score = gabc::parse("%%\nA(g) % manter\n  men(h)Al(i)").unwrap();
    score.groups[1].starts_word = false;
    score.groups[2].starts_word = true;
    let saved = gabc::write(&score);
    assert_eq!(saved, "%%\nA(g)% manter\nmen(h) Al(i)");
    let reopened = gabc::parse(&saved).unwrap();
    assert!(!reopened.groups[1].starts_word);
    assert!(reopened.groups[2].starts_word);
}

#[test]
fn preserves_inline_comments_when_a_lyric_gets_shorter() {
    let mut score = gabc::parse("%%\nSan% um\nct% dois\nus(h)").unwrap();
    score.groups[0].lyric = "Ó".into();
    assert_eq!(gabc::write(&score), "%%\nÓ% um\n% dois\n(h)");
}

#[test]
fn positions_follow_real_notes_through_comments_fusions_escapes_and_nabc() {
    let source = "name: Á🎵;\r\nnabc-lines: 2;\r\n%%\r\n(c4) Ký$(a$)[tradução](ixg_0% h|i\r\n@h.|abc|vi|ivv|gh|f) (::) <v>(V.)</v>(@[ghg])";
    let groups = gabc::positions(source).unwrap();
    assert_eq!(groups.len(), 4);
    assert_eq!(&source[groups[1].lyric.clone()], "Ký$(a$)[tradução]");
    assert_eq!(&source[groups[3].lyric.clone()], "<v>(V.)</v>");
    let tokens: Vec<_> = groups
        .iter()
        .flat_map(|g| &g.notes)
        .map(|r| &source[r.clone()])
        .collect();
    assert_eq!(tokens, ["g_0", "@h.", "ivv", "g", "h", "g"]);
    assert_eq!(groups.last().unwrap().end, source.len());
}

#[test]
fn a_shape_after_a_capital_wins_and_keeps_the_spelling() {
    use notker::music::{Shape, parse_segments};
    for (source, shape) in [
        ("Fs", Shape::Stropha),
        ("Fss<", Shape::Distropha),
        ("Fv.", Shape::Virga),
        ("F1", Shape::Inclinatum),
        ("F", Shape::Inclinatum),
    ] {
        let segment = &parse_segments(source, 0)[0];
        assert_eq!(segment.events.len(), 1, "{source}");
        assert_eq!(segment.events[0].note().unwrap().shape, shape, "{source}");
        assert_eq!(segment.events[0].to_string(), source);
    }
}

#[test]
fn locations_agree_with_the_music_model_across_scores() {
    for source in [
        include_str!("visual/scores/132.gabc"),
        include_str!("../examples/glifos.gabc"),
        include_str!("../examples/edicao-02-nabc.gabc"),
        include_str!("../examples/edicao-03.gabc"),
        "%%\nA(g[alt:x$|y]h|abc) (z0) (c3) test(e% fora\n% outro\nf)",
    ] {
        let score = notker::conversion::from_gabc(&gabc::parse(source).unwrap());
        let map = gabc::positions(source).unwrap();
        assert_eq!(map.len(), score.groups.len());
        let events = map
            .iter()
            .flat_map(|g| &g.notes)
            .map(|r| {
                notker::music::parse_events(&source[r.clone()])[0]
                    .note()
                    .unwrap()
                    .clone()
            })
            .collect::<Vec<_>>();
        assert_eq!(events, score.notes().cloned().collect::<Vec<_>>());
    }
}

#[test]
fn syntax_errors_point_to_the_offending_character_or_unclosed_delimiter() {
    for (source, line, col) in [
        ("name: A;", 1, 9),
        ("%%\nKý🎵(g))", 2, 7),
        ("%%\nKý(gh", 2, 3),
        ("%%\nKý(g\n h(i)", 3, 3),
        ("%%\nA[texto", 2, 2),
        ("%%\nA(g\nh[alt:x)", 3, 2),
        ("name: Canto\n%%\n(c4)", 1, 12),
        ("%%\nA(g)$", 2, 5),
    ] {
        let err = gabc::parse(source).unwrap_err();
        assert_eq!((err.line, err.column), (line, Some(col)), "{source}");
    }
}
