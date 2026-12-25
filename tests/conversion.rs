use notker::{conversion, gabc};

fn convert(source: &str) -> conversion::Export {
    conversion::to_gly(&conversion::from_gabc(&gabc::parse(source).unwrap()))
}

#[test]
fn converts_a_score_with_repeated_headers_and_utf8() {
    let result = convert(
        "\u{feff}# comentário\r\nname: Kyrie; % título\r\nannotation: I;\r\nannotation: II;\r\n%%\r\n(c4) Ký(g)ri(h)e.(i) (::)",
    );
    assert_eq!(
        result.text,
        "\\score\n% comentário\n% título\nname: Kyrie\nannotation: I\nannotation: II\n\\m c4 g h i ::\n\\l Ký -- ri -- e. !\n"
    );
    assert!(result.warnings.is_empty());
}

#[test]
fn accepts_header_only_and_preserves_internal_punctuation() {
    let result = convert("name: ;\nbook: Vol. I: p. 20; Vol. II: p. 5;\n%%\n");
    assert_eq!(
        result.text,
        "\\score\nname: \nbook: Vol. I: p. 20; Vol. II: p. 5\n"
    );
}

#[test]
fn warns_about_flattened_and_unofficial_headers() {
    let result = convert("commentary: texto\nem duas linhas;;\nlanguage: latin;\n%%\n");
    assert!(
        result
            .text
            .contains("commentary: texto em duas linhas\nlanguage: latin\n")
    );
    assert_eq!(
        result.warnings.iter().map(|w| w.line).collect::<Vec<_>>(),
        [1, 3]
    );
}

#[test]
fn preserves_melismas_multiple_nabc_lines_and_empty_fields() {
    let input = "nabc-lines: 2;\n%%\n(f3) Al(f!gwh|ql||ef||pu)le(h|vi|) (:)";
    let score = gabc::parse(input).unwrap();
    assert_eq!(score.groups[1].fields, ["f!gwh", "ql", "", "ef", "", "pu"]);
    let result = conversion::to_gly(&conversion::from_gabc(&score));
    assert!(
        result
            .text
            .contains("\\m f3 f!gwh|ql||ef||pu h|vi| :\n\\l Al -- le !")
    );
    assert_eq!(result.warnings.len(), 1);
    assert!(result.warnings[0].message.contains("NABC"));
}

#[test]
fn distinguishes_a_literal_pipe_from_undeclared_nabc() {
    let result = convert("%%\nA(g[alt:a$|b])men(h|vi)");
    assert_eq!(result.warnings.len(), 1);
    assert!(result.warnings[0].message.contains("sem 'nabc-lines'"));
    assert!(result.text.contains("g[alt:a$|b] h|vi"));
    assert!(convert("%%\nA(g[alt:a$|b])").warnings.is_empty());
}

#[test]
fn distinguishes_comments_from_word_boundaries() {
    let result =
        convert("%%\n% (ignorar)\nA(g)% sem espaço\nmen(h) % fim\nAl% outra\nle(f)lú(h)ia(i)% fim");
    assert_eq!(
        result.text,
        "\\score\n\\m g % (ignorar)\n% sem espaço\n\\m h % fim\n\\l A -- men\n\\m f % outra\n\\m h i % fim\n\\l Alle -- lú -- ia\n"
    );
}

#[test]
fn preserves_positions_across_clefs_controls_and_empty_groups() {
    let result = convert("%%\n(cb4) A(g)(,)(z+)(:?)(f3)men.(h) V.(::) (c5) *() ( )");
    assert_eq!(
        result.text,
        "\\score\n\\m cb4 g , z+ :? f3 h :: c5 () ( )\n\\l A -- ! -- ! -- ! -- men. !V. ! * !\n"
    );
}

#[test]
fn keeps_embedded_clefs_markup_translations_and_internal_spaces() {
    let result =
        convert("%%\n<i>Pó</i>[Teu povo](c3eh/hi)pu(h[alt:duas palavras])lus(h) <v>(V.)</v>()");
    assert_eq!(
        result.text,
        "\\score\n\\m c3eh/hi (h[alt:duas palavras]) h ()\n\\l <i>Pó</i>[Teu_povo] -- pu -- lus <v>(V.)</v>\n"
    );
    assert!(result.warnings.is_empty());
}

#[test]
fn protects_reserved_tokens_and_gabc_escapes() {
    let result = convert("%%\n!Sal(g) --(h) $(a$)(i) <sp>V/</sp>(z0::c4)");
    assert!(result.text.contains("\\l !!Sal !-- $(a$) !<sp>V/</sp>"));
    assert!(result.warnings.is_empty());
}

#[test]
fn warns_before_lossy_substitutions_and_keeps_alignment() {
    let result = convert("%%\nA$%_B(g)men(h) C(c4) D(i)");
    assert_eq!(result.warnings.len(), 3);
    assert!(result.text.contains("% C(c4)\n"));
    assert!(result.text.contains("\\l A$％＿B -- men D"));
}

#[test]
fn keeps_escaped_delimiters_and_counts_lines_inside_music() {
    let score = gabc::parse("%%\nA(g[alt:x$)y]\nh)\nmen(i)").unwrap();
    assert_eq!(score.groups[0].fields, ["g[alt:x$)y]\nh"]);
    assert_eq!(score.groups[1].line, 4);
    let result = conversion::to_gly(&conversion::from_gabc(&score));
    assert!(result.text.contains("(g[alt:x$）y] h)"));
    assert_eq!(result.warnings.len(), 2);
}

#[test]
fn rejects_structural_errors_at_the_source_line() {
    for (input, line) in [
        ("name: A;\n", 2),
        ("name: A\n%%\n(g)", 1),
        ("%%\n(c4)\nA(g", 3),
        ("%%\nA(g(h)", 2),
        ("%%\nA(g[alt:sem fim)", 2),
        ("%%\nA(g)\nmen.", 3),
        ("%%\nA(g))", 2),
        ("%%\n<v>sem fim(g)", 2),
        ("%%\nA[sem fim(g)", 2),
    ] {
        assert_eq!(gabc::parse(input).unwrap_err().line, line, "{input:?}");
    }
}
