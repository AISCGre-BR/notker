//! Alturas NABC em exercícios originais renderizados, incluindo faixa invertida.
use notker_omr::{Image, Lyrics, NabcHeights, Options, recognize_with};
const HEIGHTS: [&str; 8] = ["", "hd", "", "hh", "", "he", "", "hg"];
const PITCHES: [&str; 8] = ["f", "g", "h", "f", "g", "e", "f", "h"];

fn read(
    png: &[u8],
    inverted: bool,
    mode: NabcHeights,
    gall: [&str; 8],
    laon: [&str; 8],
    control: bool,
) {
    let im = Image::from_png(png).unwrap();
    let page = recognize_with(
        &im,
        Options {
            lyrics: Lyrics::Skip,
            export_nabc: true,
            laon_below: inverted,
            nabc_heights: mode,
            ..Options::default()
        },
    )
    .unwrap();
    let gabc = notker::gabc::parse(&page.gabc).unwrap();
    let notes = &gabc.groups[1..];
    assert_eq!(notes.len(), 8, "{}", page.gabc);
    for (i, g) in notes.iter().enumerate() {
        let suffix = if mode == NabcHeights::Off || control {
            ""
        } else {
            HEIGHTS[i]
        };
        let raised = |code: &str| {
            code.split('!')
                .map(|base| format!("{base}{suffix}"))
                .collect::<Vec<_>>()
                .join("!")
        };
        assert_eq!(g.fields[0], PITCHES[i], "{}", page.gabc);
        assert_eq!(g.fields[1], raised(gall[i]).as_str(), "{}", page.gabc);
        assert_eq!(g.fields[2], raised(laon[i]).as_str(), "{}", page.gabc);
    }
    let changed = mode != NabcHeights::Off && !control;
    assert_eq!(
        page.systems
            .iter()
            .flat_map(|s| s.ancient.iter())
            .filter(|s| s.height.is_some_and(|h| h != 'f'))
            .count(),
        if changed { 8 } else { 0 }
    );
    let svg = page.overlay_svg(&im).unwrap();
    assert_eq!(svg.contains("altura hd, aderência"), changed);
}

#[test]
fn automatic_geometry_in_both_traditions_and_layer_orders() {
    for (image, inverted) in [
        (
            include_bytes!("fixtures/nabc/heights-low-resolution.png").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/nabc/heights-normal.png").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/nabc/heights-inverted.png").as_slice(),
            true,
        ),
    ] {
        for mode in [NabcHeights::Auto, NabcHeights::Off] {
            read(image, inverted, mode, ["vi"; 8], ["un"; 8], false);
        }
    }
}

#[test]
fn heights_preserve_relative_compounds_and_unshifted_control() {
    read(
        include_bytes!("fixtures/nabc/heights-compounds.png"),
        false,
        NabcHeights::Auto,
        ["cl!po", "cl!po", "vi", "cl!po", "vi", "vi", "cl!po", "vi"],
        ["ql!po", "ql!po", "un", "ql!po", "un", "un", "ql!po", "un"],
        false,
    );
    read(
        include_bytes!("fixtures/nabc/heights-control.png"),
        false,
        NabcHeights::Auto,
        ["vi", "cl", "ta", "pe", "to", "vi", "cl", "to"],
        ["un", "cl", "pu", "pe", "to", "un", "cl", "to"],
        true,
    );
}

#[test]
fn isolated_letter_uses_repeated_neume_alternative() {
    let image =
        Image::from_png(include_bytes!("fixtures/nabc/heights-low-resolution.png")).unwrap();
    let page = recognize_with(
        &image,
        Options {
            export_nabc: true,
            lyrics: Lyrics::Skip,
            ..Options::default()
        },
    )
    .unwrap();
    let recovered = page
        .systems
        .iter()
        .flat_map(|s| s.ancient.iter())
        .filter(|s| s.contextual)
        .collect::<Vec<_>>();
    assert_eq!(recovered.len(), 1);
    assert_eq!(recovered[0].export_code(), "unhh");
    assert!(
        page.overlay_svg(&image)
            .unwrap()
            .contains("contexto da faixa")
    );
}
