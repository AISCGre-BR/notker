use notker::document::{Format, Revision};
use notker::music::{Boundary, Comment, StaffPosition};

fn texts(comments: &[Comment]) -> Vec<&str> {
    comments.iter().map(|c| c.text.as_str()).collect()
}

#[test]
fn gabc_owns_comments_and_ignores_literal_percent_signs() {
    let document = {
        let source = String::from(
            "\u{feff}# fonte\r\nname: Ave; % título\r\n%%\r\n% clave\r\n(c4) \
             A$%<v>%</v>(g[alt:50%])\r\n% próxima\r\nv% sílaba\r\ne(h)\r\n% fim",
        );
        Format::Gabc.parse(&source).unwrap()
    };
    let score = document.scores().next().unwrap();
    assert_eq!(texts(&score.comments), ["fonte", "título"]);
    assert_eq!(score.comments[1].line, 2);
    assert_eq!(texts(&score.groups[0].comments), ["clave"]);
    assert!(score.groups[1].comments.is_empty());
    assert_eq!(score.groups[2].lyric.as_deref(), Some("ve"));
    assert_eq!(
        texts(&score.groups[2].comments),
        ["próxima", "sílaba", "fim"]
    );
}

#[test]
fn comments_inside_music_do_not_add_notes_or_nabc_fields() {
    let source = "%%\n(c4) A(g% nota (abc) | extra\r\nh% fim\nj)men(i)";
    let mut revision = Revision::parse(Format::Gabc, source).unwrap();
    let score = revision.document.scores_mut().next().unwrap();
    let group = &score.groups[1];
    assert_eq!(group.notation(), "ghj");
    assert!(!group.has_nabc());
    assert_eq!(texts(&group.comments), ["nota (abc) | extra", "fim"]);
    assert_eq!(group.comments[1].line, 3);
    score.notes_mut().next().unwrap().position = StaffPosition::from_letter('f').unwrap();
    let gabc = revision.write(Format::Gabc).unwrap();
    assert_eq!(gabc.files, [source.replace("(g%", "(f%")]);
    let gly = revision.write(Format::Gly).unwrap();
    assert!(gly.warnings.is_empty());
    let saved = Format::Gly.parse(&gly.files[0]).unwrap();
    let group = &saved.scores().next().unwrap().groups[1];
    assert_eq!(group.notation(), "fhj");
    assert_eq!(texts(&group.comments), ["nota (abc) | extra", "fim"]);
}

#[test]
fn comments_follow_edits_without_splitting_a_word() {
    let mut revision = Revision::parse(
        Format::Gabc,
        "% ensaio\n%%\n(c4) Ky(gh)% leve\n% depois\nri(g)e(h) (::)",
    )
    .unwrap();
    let score = revision.document.scores_mut().next().unwrap();
    score.groups[1].lyric = Some("Ký".into());
    score.groups[1].comments[0].text = "suave".into();
    for target in [Format::Gabc, Format::Gly] {
        let result = revision.write(target).unwrap();
        let saved = Revision::parse(target, &result.files[0]).unwrap();
        let gabc = saved.write(Format::Gabc).unwrap();
        let reopened = Format::Gabc.parse(&gabc.files[0]).unwrap();
        let score = reopened.scores().next().unwrap();
        assert_eq!(texts(&score.comments), ["ensaio"]);
        assert_eq!(score.groups[1].lyric.as_deref(), Some("Ký"));
        assert_eq!(texts(&score.groups[1].comments), ["suave", "depois"]);
        assert_eq!(score.groups[2].before, Boundary::Continue);
        assert!(score.groups[2].comments.is_empty());
    }
}

#[test]
fn gly_anchors_lyrics_after_alignment_and_keeps_pieces_separate() {
    let source = "% livro\n\\score\n% primeira\n\\l A -- men % letra\n\\m c4 g , h :: % barra\n\
                  \\score\n% segunda\n\\m c3\n% início\n\\m j i\n\\l A -- ve\n";
    let revision = Revision::parse(Format::Gly, source).unwrap();
    assert_eq!(revision.write(Format::Gly).unwrap().files, [source]);
    assert_eq!(texts(&revision.document.comments), ["livro"]);
    let out = revision.write(Format::Gabc).unwrap();
    assert_eq!(out.files.len(), 2);
    let first = Format::Gabc.parse(&out.files[0]).unwrap();
    let score = first.scores().next().unwrap();
    assert_eq!(texts(&score.comments), ["livro", "primeira"]);
    assert_eq!(texts(&score.groups[3].comments), ["letra"]);
    assert_eq!(texts(&score.groups[4].comments), ["barra"]);
    let second = Format::Gabc.parse(&out.files[1]).unwrap();
    let score = second.scores().next().unwrap();
    assert_eq!(texts(&score.comments), ["segunda"]);
    assert_eq!(texts(&score.groups[1].comments), ["início"]);
}

#[test]
fn gregorio_needs_the_word_space_before_the_comment() {
    let source = "\\score\n\\m c4 g % palavra\n\\m h % sílaba\n\\m i\n\\l O A -- men";
    let revision = Revision::parse(Format::Gly, source).unwrap();
    let output = revision.write(Format::Gabc).unwrap();
    assert_eq!(
        output.files,
        ["%%\n(c4) O(g) % palavra\nA(h)% sílaba\nmen(i)\n"]
    );
}
