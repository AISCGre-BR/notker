//! Amostras de tests/omr/synthetic.py, rasterizadas pelo renderizador
//! em três fontes. O OMR recebe só os pixels, sem o GABC de referência.
use notker_omr::{Image, Lyrics, transcribe};

#[test]
fn reads_extended_square_notation() {
    let cases: &[(&str, &[u8])] = &[
        ("a", include_bytes!("fixtures/square/ledger-low.png")),
        ("m", include_bytes!("fixtures/square/ledger-high.png")),
        ("g..", include_bytes!("fixtures/square/mora-double.png")),
        (
            "gh..",
            include_bytes!("fixtures/square/pes-double-mora.png"),
        ),
        ("f'_", include_bytes!("fixtures/square/ictus-episema.png")),
        ("gh__", include_bytes!("fixtures/square/pes-episemata.png")),
        (
            "ghfh",
            include_bytes!("fixtures/square/torculus-resupinus.png"),
        ),
        (
            "hghf~",
            include_bytes!("fixtures/square/porrectus-flexus.png"),
        ),
        ("go", include_bytes!("fixtures/square/oriscus.png")),
        ("gs", include_bytes!("fixtures/square/stropha.png")),
        ("g~", include_bytes!("fixtures/square/liquescence.png")),
        ("fgFE", include_bytes!("fixtures/square/inclinata.png")),
    ];
    for (code, png) in cases {
        let image = Image::from_png(png).unwrap();
        let page = transcribe(&image, Lyrics::Skip).unwrap();
        assert_eq!(page.gabc.trim(), format!("%%\n(c4) ({code})"), "{code}");
        let svg = page.overlay_svg(&image).unwrap();
        assert_eq!(svg.matches("<circle ").count(), code.matches('.').count());
        assert_eq!(
            svg.matches("class=\"episema\"").count(),
            code.matches(['_', '\'']).count()
        );
        assert!(svg.contains("fill=\"#ef001c\""));
    }
}

#[test]
fn reads_compounds_and_structural_symbols() {
    let cases: &[(&str, &[u8])] = &[
        ("eod", include_bytes!("fixtures/square/oriscus-flexus.png")),
        (
            "eo1d",
            include_bytes!("fixtures/square/oriscus-flexus-asc.png"),
        ),
        (
            "eOd",
            include_bytes!("fixtures/square/oriscus-scapus-flexus.png"),
        ),
        (
            "dof~",
            include_bytes!("fixtures/square/pes-quassus-deminutus.png"),
        ),
        ("dqe", include_bytes!("fixtures/square/pes-quadratum.png")),
        (
            "dWe",
            include_bytes!("fixtures/square/quilisma-quadratum.png"),
        ),
        ("-de", include_bytes!("fixtures/square/initio-debilis.png")),
        (
            "-ded",
            include_bytes!("fixtures/square/torculus-initio-debilis.png"),
        ),
        (
            "-dede",
            include_bytes!("fixtures/square/resupinus-initio-debilis.png"),
        ),
        ("deOf", include_bytes!("fixtures/square/salicus.png")),
        (
            "deOfe",
            include_bytes!("fixtures/square/salicus-flexus.png"),
        ),
        ("fed~", include_bytes!("fixtures/square/ancus.png")),
        (
            "dfed~",
            include_bytes!("fixtures/square/torculus-liquescens.png"),
        ),
        (
            "dwfed~",
            include_bytes!("fixtures/square/torculus-liquescens-quilisma.png"),
        ),
        ("fvv", include_bytes!("fixtures/square/bivirga.png")),
        ("fvvv", include_bytes!("fixtures/square/trivirga.png")),
        (
            "g c2 h",
            include_bytes!("fixtures/square/internal-c-clef.png"),
        ),
        (
            "g f3 g",
            include_bytes!("fixtures/square/internal-f-clef.png"),
        ),
        (
            "g f2 h",
            include_bytes!("fixtures/square/internal-f-clef-2.png"),
        ),
        (
            "g ,? h",
            include_bytes!("fixtures/square/parenthesized-minima.png"),
        ),
        (
            "g ,? h ; i",
            include_bytes!("fixtures/square/parenthesized-minima-virgula.png"),
        ),
    ];
    for (expected, png) in cases {
        let page = transcribe(&Image::from_png(png).unwrap(), Lyrics::Skip).unwrap();
        let parsed = notker::gabc::parse(&page.gabc).unwrap();
        let actual = parsed
            .groups
            .iter()
            .skip(1)
            .map(|g| g.fields[0])
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(actual, *expected, "{expected}");
    }
}

#[test]
fn reads_thin_signs_and_native_resolution_figures() {
    let cases: &[(&str, &[u8])] = &[
        (
            "F0",
            include_bytes!("fixtures/square/inclinatum-descending-native.png"),
        ),
        (
            "F1",
            include_bytes!("fixtures/square/inclinatum-ascending-native.png"),
        ),
        (
            "f_",
            include_bytes!("fixtures/square/episema-low-resolution.png"),
        ),
        (
            "g'_",
            include_bytes!("fixtures/square/ictus-and-episema-low-resolution.png"),
        ),
        ("g'h", include_bytes!("fixtures/square/pes-ictus-first.png")),
        (
            "hg'",
            include_bytes!("fixtures/square/clivis-ictus-last.png"),
        ),
        (
            "ghg___",
            include_bytes!("fixtures/square/torculus-episema-span.png"),
        ),
        (
            "gh__",
            include_bytes!("fixtures/square/pes-episemata-low-resolution.png"),
        ),
        (
            "fs",
            include_bytes!("fixtures/square/stropha-low-resolution.png"),
        ),
        (
            "gss",
            include_bytes!("fixtures/square/distropha-native.png"),
        ),
        (
            "gsss",
            include_bytes!("fixtures/square/tristropha-native.png"),
        ),
        (
            "gV",
            include_bytes!("fixtures/square/reversed-virga-native.png"),
        ),
        (
            "fO",
            include_bytes!("fixtures/square/oriscus-scapus-native.png"),
        ),
        (
            "f<",
            include_bytes!("fixtures/square/liquescence-aucta-ascending.png"),
        ),
        (
            "g>",
            include_bytes!("fixtures/square/liquescence-aucta-descending.png"),
        ),
        (
            "F~",
            include_bytes!("fixtures/square/inclinatum-deminutum-native.png"),
        ),
    ];
    for (expected, png) in cases {
        let image = Image::from_png(png).unwrap();
        let page = transcribe(&image, Lyrics::Skip).unwrap();
        assert_eq!(
            page.gabc.trim(),
            format!("%%\n(c4) ({expected})"),
            "{expected}"
        );
        if expected.contains(['_', '\'']) {
            assert!(
                page.overlay_svg(&image)
                    .unwrap()
                    .contains("class=\"episema\"")
            );
        }
    }
}

#[test]
fn reads_structural_ligatures_and_recovers_partition_errors() {
    let cases: &[(&str, &[u8])] = &[
        (
            "fwgf",
            include_bytes!("fixtures/square/structural-quilisma-torculus.png"),
        ),
        (
            "hwid~",
            include_bytes!("fixtures/square/structural-quilisma-deminutus.png"),
        ),
        (
            "ewhg~",
            include_bytes!("fixtures/square/structural-quilisma-deminutus-high.png"),
        ),
        (
            "ewhe>",
            include_bytes!("fixtures/square/structural-quilisma-auctus.png"),
        ),
        (
            "dwig<",
            include_bytes!("fixtures/square/structural-quilisma-auctus-long.png"),
        ),
        (
            "fh>",
            include_bytes!("fixtures/square/structural-pes-auctus.png"),
        ),
        (
            "ei~",
            include_bytes!("fixtures/square/structural-pes-deminutus.png"),
        ),
        (
            "gfg<",
            include_bytes!("fixtures/square/structural-porrectus-auctus.png"),
        ),
        (
            "feh>",
            include_bytes!("fixtures/square/structural-porrectus-rejoined.png"),
        ),
        (
            "edi<",
            include_bytes!("fixtures/square/structural-porrectus-wide.png"),
        ),
        (
            "iei<",
            include_bytes!("fixtures/square/structural-porrectus-recovered.png"),
        ),
        (
            "dgj~",
            include_bytes!("fixtures/square/structural-scandicus-deminutus.png"),
        ),
        (
            "cfj~",
            include_bytes!("fixtures/square/structural-scandicus-recovered.png"),
        ),
        (
            "cgk~",
            include_bytes!("fixtures/square/structural-scandicus-wide.png"),
        ),
    ];
    for (expected, png) in cases {
        let image = Image::from_png(png).unwrap();
        let page = transcribe(&image, Lyrics::Skip).unwrap();
        assert_eq!(
            page.gabc.trim(),
            format!("%%\n(c4) ({expected})"),
            "{expected}"
        );
        assert!(page.overlay_svg(&image).unwrap().contains(&format!(
            "<title>{}",
            expected.replace('<', "&lt;").replace('>', "&gt;")
        )));
    }
}
