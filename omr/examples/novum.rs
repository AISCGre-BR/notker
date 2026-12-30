//! Regressão local nas cinco páginas do Graduale Novum e no recorte de Omnes.
#[path = "../tests/common/mod.rs"]
#[allow(dead_code)]
mod common;
use common::{errors, pitches};
use notker_omr::{Image, NabcHeights, NabcModel, Options, System, Tradition, recognize_with};
use std::{env, fs};

fn letters(text: &str) -> Vec<char> {
    text.to_lowercase()
        .replace('æ', "ae")
        .replace('œ', "oe")
        .replace('á', "a")
        .replace('é', "e")
        .replace('í', "i")
        .replace('ó', "o")
        .replace('ú', "u")
        .chars()
        .filter(char::is_ascii_lowercase)
        .collect()
}

// Primeira pauta de Dilexisti. Verifica o código e a borda esquerda da
// figura, sem exigir a identificação de outros sinais da mesma sílaba.
fn matches_on_47(staff: &System) -> usize {
    use Tradition::*;
    let labels: [(Tradition, &str, &[usize]); 5] = [
        (Gall, "ta", &[241, 268, 454, 483, 561, 593]),
        (Gall, "to", &[295, 621]),
        (Laon, "un", &[242, 263, 336, 454, 479, 556, 591, 743]),
        (Laon, "to", &[291, 621]),
        (Laon, "pu", &[667, 674]),
    ];
    labels
        .into_iter()
        .map(|(tradition, code, xs)| {
            xs.iter()
                .filter(|&&x| {
                    staff.ancient.iter().any(|a| {
                        a.group.is_some()
                            && a.tradition == tradition
                            && a.code == code
                            && a.region.left.abs_diff(x) <= 3
                    })
                })
                .count()
        })
        .sum()
}

// Comparação literal por sílaba. Conserve barras de espaço, fusões,
// acentos e modificadores. Não conte claves nem divisões sem texto.
fn compare_omnes(source: &str, reference: &str) -> [usize; 4] {
    let expected = notker::gabc::parse(reference).unwrap();
    let actual = notker::gabc::parse(source).unwrap();
    let mut hits = [0; 4];
    let mut total = 0;
    let mut read = actual.groups.iter().filter(|g| !g.lyric.is_empty());
    for g in expected.groups.iter().filter(|g| !g.lyric.is_empty()) {
        total += 1;
        let Some(other) = read.next() else {
            continue;
        };
        hits[0] += usize::from(g.lyric == other.lyric);
        for i in 0..3 {
            hits[i + 1] += usize::from(g.fields.get(i) == other.fields.get(i));
        }
    }
    println!(
        "Omnes · {total} sílabas · texto {}, quadrada {}, São Galo {}, Laon {}",
        hits[0], hits[1], hits[2], hits[3]
    );
    hits
}

fn main() -> Result<(), String> {
    let paths: Vec<_> = env::args_os().skip(1).collect();
    if paths.len() != 6 {
        return Err("Uso: novum 47.jpg 48.jpg 49.jpg 50.jpg 51.jpg omnes.jpg".into());
    }
    let reference = [
        "Dilexisti justitiam et odisti iniquitatem propterea unxit te Deus Deus tuus oleo laetitiae prae consortibus tuis Eructavit cor meum verbum bonum dico ego opera mea regi",
        "Benedictus Dominus Deus Israel qui facit mirabilia magna solus a saeculo Suscipiant montes pacem populo tuo et colles",
        "justitiam Dilexisti justitiam et odisti iniquitatem Propterea unxit te Deus Deus tuus oleo laetitiae",
        "Alleluia Inveni David servum meum oleo sancto meo unxi eum Benedictus qui venit in nomine Domini benediximus vos de domo",
        "Domini Deus Dominus et illuxit nobis alleluia alleluia Omnes qui in Christo baptizati estis Christum induistis alleluia",
        "Omnes qui in Christo baptizati estis Christum induistis alleluia",
    ];
    let model = NabcModel::decode(include_str!("../data/novum.model"))?;
    let mut total = 0;
    for (i, path) in paths.iter().enumerate() {
        let im = Image::from_bytes(&fs::read(path).map_err(|e| e.to_string())?)?;
        let opts = Options {
            export_nabc: true,
            nabc_heights: NabcHeights::Novum,
            ..Options::default()
        };
        let page = recognize_with(
            &im,
            Options {
                nabc_model: Some(&model),
                ..opts
            },
        )?;
        let keys = page
            .systems
            .iter()
            .map(|s| s.clef.as_deref().unwrap_or("?"))
            .collect::<String>();
        assert_eq!(
            keys,
            [
                "c4c4c4c4c4",
                "c3c3c3c3c3c3c3",
                "c3c4c4c4c4",
                "f3f3f3f3c4c4",
                "c4c4c4f3f3",
                "f3f3"
            ][i]
        );
        let lengths = page
            .pieces
            .iter()
            .map(|p| p.systems.len())
            .collect::<Vec<_>>();
        let expected: [&[usize]; 6] = [&[5], &[7], &[1, 4], &[4, 2], &[3, 2], &[2]];
        assert_eq!(lengths, expected[i]);
        let doc = notker::document::Format::Gabc.parse(&page.gabc)?;
        let text = doc
            .scores()
            .flat_map(|s| &s.groups)
            .filter_map(|g| g.lyric.as_deref())
            .collect::<String>();
        let target = letters(reference[i]);
        let diff = errors(&letters(&text), &target);
        println!(
            "{path:?} · {keys} · {lengths:?} · {diff}/{} edições de letra",
            target.len()
        );
        if i < 5 {
            total += diff;
        } else {
            assert_eq!(diff, 0);
        }
        if i == 0 {
            let plain = recognize_with(&im, opts)?;
            let (a, b) = (
                matches_on_47(&plain.systems[0]),
                matches_on_47(&page.systems[0]),
            );
            println!("20 sinais da primeira pauta · fontes {a} · com treino {b}");
            assert!(b >= 17 && b >= a);
            assert_eq!(pitches(&plain.gabc), pitches(&page.gabc));
        }
        if i == 1 {
            assert!(page.systems.iter().all(|s| {
                s.triplex
                    .as_ref()
                    .is_some_and(|t| t.laon.is_empty() && !t.gall.is_empty())
            }));
        }
        if i >= 4 {
            let source = &page.pieces.last().unwrap().gabc;
            let reference = include_str!("../../examples/omnes-qui-in-christo.gabc");
            assert_eq!(pitches(source), pitches(reference));
            let hits = compare_omnes(source, reference);
            if i == 5 {
                assert_eq!(hits[0], 22);
                assert!(hits[1] >= 21);
                assert!(hits[2] >= 9 && hits[3] >= 10);
            }
        }
    }
    println!("Cinco páginas · {total}/534 edições de letra");
    assert!(total <= 62);
    Ok(())
}
