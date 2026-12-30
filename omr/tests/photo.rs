//! Exercícios sintéticos degradados por tests/omr/stress.py.
use notker_omr::{Image, Lyrics, transcribe};

#[test]
fn photo_conditions_preserve_structures_and_signs() {
    let cases: &[(&str, &str, &[u8])] = &[
        (
            "fgOhg",
            "Curvatura",
            include_bytes!("fixtures/photo/0008-curvatura.png"),
        ),
        (
            "jwlkj~",
            "Curvatura",
            include_bytes!("fixtures/photo/0011-perspectiva.png"),
        ),
        (
            "f'_",
            "Iluminação",
            include_bytes!("fixtures/photo/0066-sombra-desfoque.png"),
        ),
        (
            "g f2 h",
            "Inclinação",
            include_bytes!("fixtures/photo/0072-inclinacao-sombra.png"),
        ),
        (
            "deOf",
            "Iluminação",
            include_bytes!("fixtures/photo/0010-papel-cinza.png"),
        ),
        (
            "g f2 h",
            "Curvatura",
            include_bytes!("fixtures/photo/0072-curvatura.png"),
        ),
    ];
    for &(code, warning, pixels) in cases {
        let im = Image::from_png(pixels).unwrap();
        let result = transcribe(&im, Lyrics::Skip).unwrap();
        let parsed = notker::gabc::parse(&result.gabc).unwrap();
        let actual = parsed
            .groups
            .iter()
            .skip(1)
            .map(|g| g.fields[0])
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(actual, code);
        assert!(
            result.warnings.iter().any(|w| w.starts_with(warning)),
            "{code}: {:?}",
            result.warnings
        );
        let overlay = result.overlay_svg(&im).unwrap();
        let transparent = result.prediction_svg(&im);
        assert!(overlay.contains("data:image/png;base64,"));
        assert!(!transparent.contains("data:image/"));
        if warning == "Curvatura" {
            assert!(overlay.contains("data-geometry=\"vertical\""));
            assert!(transparent.contains("<clipPath"));
            assert!(transparent.contains("<use xlink:href="));
            let (x, y) = result.original_point(&im, 250., 100.);
            assert_eq!(x, 250.);
            assert!((y - 100.).abs() > 1.);
            assert_eq!(result.slope, 0.);
        }
    }
}
