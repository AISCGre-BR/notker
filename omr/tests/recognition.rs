mod common;
use base64::{Engine, engine::general_purpose::STANDARD};
use common::{CASES, errors, pitches};
use notker_omr::{Image, Lyrics, recognize, transcribe};
use std::{fs, path::Path, process::Command};

fn compare(dir: &Path, suffix: &str) -> (usize, usize) {
    let (mut total, mut distance) = (0, 0);
    for id in CASES {
        let png = fs::read(dir.join(format!("{id}-{suffix}.png"))).unwrap();
        let image = Image::from_png(&png).unwrap();
        let result = transcribe(&image, Lyrics::Skip).unwrap();
        if suffix == "notker" {
            assert_eq!(result.pieces.len(), 1, "{id}");
            assert!(result.systems.iter().all(|s| s.ancient.is_empty()), "{id}");
        }
        let reference = fs::read_to_string(format!("../tests/visual/scores/{id}.gabc")).unwrap();
        let expected = pitches(&reference);
        let actual = pitches(&result.gabc);
        let diff = errors(&expected, &actual);
        println!(
            "{id}: {} alturas de referência, {} lidas, {diff} edições.",
            expected.len(),
            actual.len()
        );
        if matches!(*id, "620" | "650") {
            assert_eq!(actual, expected);
        }
        distance += diff;
        total += expected.len();
    }
    println!(
        "Total: {distance} edições em {total} alturas ({:.2}%).",
        distance as f32 * 100. / total as f32
    );
    (distance, total)
}

#[test]
fn compares_seven_pages_with_their_sources() {
    let (distance, total) = compare(Path::new("../tests/visual/expected"), "notker");
    assert!(distance * 100 <= total * 5);
}

#[test]
#[ignore = "requer os PNGs gerados por npm run test:visual"]
fn compares_gregorio_pages() {
    let (distance, total) = compare(Path::new("../target/visual"), "gregorio-1");
    assert!(distance * 100 <= total * 7);
}

const ITE: &[u8] = include_bytes!("../../tests/visual/expected/620-notker.png");

#[test]
fn detects_text_and_accepts_syllabified_input() {
    let image = Image::from_png(ITE).unwrap();
    let page = recognize(&image).unwrap();
    assert_eq!(page.systems.len(), 1);
    assert_eq!(page.systems[0].clef.as_deref(), Some("f3"));
    let supplied = transcribe(
        &image,
        Lyrics::Supplied("I-te, mis-sa est. De-o grá-ti-as."),
    )
    .unwrap();
    assert_eq!(page.gabc, supplied.gabc);
    assert_eq!(
        supplied.gabc,
        "%%\n(f3) I(e)te,(fh) mis(hg)sa(f) est.(g.) (::) De(e)o(fh) grá(hg)ti(f)as.(g.) (::)\n"
    );
    assert!(transcribe(&image, Lyrics::Supplied("uma")).is_err());
    assert!(transcribe(&image, Lyrics::Supplied("a(g)")).is_err());
}

#[test]
fn reads_jpeg_and_embeds_the_file_as_it_is() {
    let png = Image::from_bytes(ITE).unwrap();
    let svg = recognize(&png).unwrap().overlay_svg(&png).unwrap();
    assert!(svg.contains(&STANDARD.encode(ITE)));

    let mut reader = png::Decoder::new(std::io::Cursor::new(ITE));
    reader.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = reader.read_info().unwrap();
    let mut data = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut data).unwrap();
    let rgb: Vec<u8> = data[..info.buffer_size()]
        .chunks_exact(info.color_type.samples())
        .flat_map(|p| {
            if p.len() < 3 {
                [p[0]; 3]
            } else {
                [p[0], p[1], p[2]]
            }
        })
        .collect();
    let mut jpeg = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 90)
        .encode(
            &rgb,
            info.width,
            info.height,
            image::ExtendedColorType::Rgb8,
        )
        .unwrap();
    let photo = Image::from_bytes(&jpeg).unwrap();
    let reading = recognize(&photo).unwrap();
    assert_eq!(reading.gabc, recognize(&png).unwrap().gabc);
    let svg = reading.overlay_svg(&photo).unwrap();
    assert!(svg.contains(&format!(
        "data:image/jpeg;base64,{}",
        STANDARD.encode(&jpeg)
    )));

    // Orientação 6: a câmera gravou a página deitada. A leitura e o fundo giram juntos.
    let mut exif =
        b"\xff\xe1\x00\x22Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0"
            .to_vec();
    let (w, h) = (info.width as usize, info.height as usize);
    let mut turned = Vec::with_capacity(rgb.len());
    for x in (0..w).rev() {
        for y in 0..h {
            turned.extend_from_slice(&rgb[(y * w + x) * 3..][..3]);
        }
    }
    let mut raw = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut raw, 90)
        .encode(
            &turned,
            info.height,
            info.width,
            image::ExtendedColorType::Rgb8,
        )
        .unwrap();
    exif.splice(0..0, raw[..2].iter().copied());
    exif.extend_from_slice(&raw[2..]);
    let photo = Image::from_bytes(&exif).unwrap();
    let reading = recognize(&photo).unwrap();
    assert_eq!(reading.gabc, recognize(&png).unwrap().gabc);
    let svg = reading.overlay_svg(&photo).unwrap();
    assert!(svg.contains("data:image/png;base64,"));
    assert!(svg.contains(&format!("viewBox=\"0 0 {w} {h}\"")));
}

#[test]
fn rejects_invalid_or_blank_images() {
    assert!(Image::from_bytes(b"notker").is_err());
    assert!(Image::from_png(b"notker").is_err());
    assert!(Image::new(usize::MAX, 100, vec![]).is_err());
    assert!(Image::new(16, 16, vec![0; 15]).is_err());
    // Cinco linhas e notas aparentes não formam um tetragrama.
    let mut modern = vec![255; 400 * 200];
    for y in (50..=130).step_by(20) {
        modern[400 * y..400 * y + 400].fill(0);
    }
    for y in 85..95 {
        modern[400 * y + 150..400 * y + 160].fill(0);
    }
    assert!(recognize(&Image::new(400, 200, modern).unwrap()).is_err());
    for gray in [255, 0] {
        let blank = Image::new(640, 320, vec![gray; 640 * 320]).unwrap();
        assert!(recognize(&blank).is_err());
    }
}

#[test]
fn cli_emits_parseable_gabc_and_refuses_to_replace_a_file() {
    let png = fs::canonicalize("../tests/visual/expected/620-notker.png").unwrap();
    let dir = std::env::temp_dir().join(format!("omr-cli-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let cli = || {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_notker-omr"));
        cmd.current_dir(&dir).arg(&png).arg("--no-lyrics");
        cmd
    };
    let result = cli().output().unwrap();
    assert!(result.status.success());
    let source = String::from_utf8(result.stdout).unwrap();
    assert_eq!(pitches(&source).len(), 14);
    let path = dir.join("canto.gabc");
    fs::File::create_new(&path).unwrap();
    let status = cli().arg("-o").arg(&path).output().unwrap().status;
    assert!(!status.success());
    assert!(fs::read(&path).unwrap().is_empty());
    // A conferência sai sempre, ao lado do GABC ou na pasta atual, sem apagar a anterior.
    assert!(!dir.join("canto.svg").exists());
    assert!(cli().status().unwrap().success());
    assert!(
        cli()
            .args(["-o", "novo.gabc", "--split", "partes"])
            .status()
            .unwrap()
            .success()
    );
    assert_eq!(
        fs::read_to_string(dir.join("partes/01.gabc")).unwrap(),
        source
    );
    assert!(
        !cli()
            .args(["--split", "partes"])
            .output()
            .unwrap()
            .status
            .success()
    );
    for name in [
        "620-notker-leitura.svg",
        "620-notker-leitura-2.svg",
        "novo.svg",
    ] {
        let svg = fs::read_to_string(dir.join(name)).unwrap();
        assert!(svg.contains("class=\"original\"") && svg.contains("fill=\"#ef001c\""));
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn separates_an_indented_score_after_a_final_bar() {
    let (width, height) = (640, 410);
    let mut gray = vec![255; width * height];
    for (left, top) in [(20, 55), (80, 260)] {
        for row in 0..4 {
            for y in top + row * 20..top + row * 20 + 2 {
                gray[y * width + left..y * width + 600].fill(0);
            }
        }
        for y in top + 15..top + 27 {
            gray[y * width + 190..y * width + 202].fill(0);
        }
        for y in top..top + 62 {
            for x in [480, 490] {
                gray[y * width + x..y * width + x + 2].fill(0);
            }
        }
    }
    let im = Image::new(width, height, gray).unwrap();
    let page = transcribe(&im, Lyrics::Skip).unwrap();
    assert_eq!(page.pieces.len(), 2, "{}", page.gabc);
    for (i, piece) in page.pieces.iter().enumerate() {
        assert_eq!(piece.systems, i..i + 1);
        assert!(piece.gabc.starts_with("%%\n(c4)"));
        assert_eq!(pitches(&piece.gabc).len(), 1);
    }
}

#[test]
fn accepts_unseen_grayscale_input_and_corrects_skew() {
    // Figuras geométricas, sem fontes, nomes de arquivo nem metadados.
    for (gap, slant) in [(10, 0), (18, 0), (18, 2), (24, -3), (36, 1)] {
        let width = gap * 22;
        let height = gap * 9;
        let mut gray = vec![255; width * height];
        for x in gap..width - gap {
            let dy = ((x as i32 - width as i32 / 2) * slant / 100) as isize;
            let mut paint = |row: usize| {
                gray[(row.wrapping_add_signed(dy)) * width + x] = 15;
            };
            for i in 0..4 {
                paint((i + 2) * gap);
            }
            for (i, degree) in [5, 7, 6, 9, 4, 3, 10].iter().enumerate() {
                let left = (i * 2 + 4) * gap;
                if (left..left + gap / 2).contains(&x) {
                    let y = (13 - degree) * gap / 2;
                    for row in y - gap / 4..y + gap / 4 {
                        paint(row)
                    }
                }
            }
        }
        let image = Image::new(width, height, gray).unwrap();
        let output = transcribe(&image, Lyrics::Skip).unwrap();
        assert_eq!(
            pitches(&output.gabc),
            ['f', 'h', 'g', 'j', 'e', 'd', 'k'],
            "{gap}/{slant} {}",
            output.gabc
        );
        let svg = output.overlay_svg(&image).unwrap();
        assert_eq!(svg.matches("class=\"mark\"").count(), 7);
        assert!(svg.contains(&format!(
            "matrix(1 {} 0 1 0 {})",
            output.slope,
            -output.slope * width as f32 / 2.
        )));
        assert!((output.slope - slant as f32 / 100.).abs() < 0.005);
    }
}

#[test]
fn cli_overlay_shows_the_actual_hypotheses_and_keeps_stdout_clean() {
    let path = std::env::temp_dir().join(format!("notker-omr-{}-test.svg", std::process::id()));
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_notker-omr"))
            .args(["../tests/visual/expected/620-notker.png", "--overlay"])
            .arg(&path)
            .output()
            .unwrap()
    };
    let first = run();
    assert!(first.status.success());
    let svg = fs::read_to_string(&path).unwrap();
    assert!(!run().status.success());
    assert_eq!(fs::read_to_string(&path).unwrap(), svg);
    fs::remove_file(path).unwrap();
    let image = Image::from_png(ITE).unwrap();
    let reading = recognize(&image).unwrap();
    assert_eq!(first.stdout, reading.gabc.as_bytes());
    assert_eq!(svg, reading.overlay_svg(&image).unwrap());
    assert!(svg.contains("data:image/png;base64,"));
    assert!(svg.contains("fill=\"#ef001c\""));
    assert!(svg.contains("Clave · f3"));
    assert!(svg.contains("fh · PesTwoNothing"));
    assert!(svg.contains("OCR · á"));
    assert_eq!(svg.matches("<circle ").count(), 2);
    assert_eq!(svg.matches("Divisão · ::").count(), 2);
    let silent = transcribe(&image, Lyrics::Skip)
        .unwrap()
        .overlay_svg(&image)
        .unwrap();
    assert!(!silent.contains("OCR ·"));
    assert!(silent.contains("fh · PesTwoNothing"));
}

#[test]
fn reads_figures_drawn_unlike_the_font() {
    // Quadrados e hastes no estilo das edições de Solesmes, com 30 px por entrelinha.
    let (width, height) = (1100, 300);
    let mut gray = vec![255u8; width * height];
    let mut fill = |x: i32, y: i32, w: i32, h: i32, rise: i32| {
        for dx in 0..w {
            for dy in 0..h {
                let row = y + dy - dx * rise / w;
                gray[row as usize * width + (x + dx) as usize] = 20;
            }
        }
    };
    for line in 0..4 {
        fill(40, 79 + line * 30, 1020, 3, 0);
    }
    let y = |degree: i32| 80 + (9 - degree) * 15;
    let head = |x, degree| (x, y(degree) - 9, 18, 19, 0);
    // f, virga i, quilisma isolado g, f encostado em um pes com quilisma gh, e.
    for (x, y, w, h, rise) in [
        head(150, 5),
        head(250, 8),
        (264, y(8), 4, 34, 0),
        (350, y(6) - 7, 18, 19, 6),
        head(450, 5),
        (466, y(6) - 7, 18, 19, 6),
        (469, y(7) - 9, 15, 19, 0),
        head(560, 4),
    ] {
        fill(x, y, w, h, rise);
    }
    // Uma barra mínima entre parênteses.
    for x in [650, 662, 674] {
        fill(x, 66, 3, 30, 0);
    }
    // Uma irregularidade da linha, ao lado da última nota.
    fill(760, y(4) - 9, 18, 19, 0);
    fill(783, 166, 4, 7, 0);
    let image = Image::new(width, height, gray).unwrap();
    let output = transcribe(&image, Lyrics::Skip).unwrap();
    assert_eq!(
        output
            .gabc
            .split_whitespace()
            .skip(1)
            .collect::<Vec<_>>()
            .join(" "),
        "(c4) (f) (iv) (gw) (fgwh) (e) (,?) (e)"
    );
}

/// O renderizador pode dividir uma sílaba em mais de um segmento GABC.
/// Compara o conteúdo por sílaba e tradição, preservando os modificadores.
fn syllables(source: &str) -> Vec<(String, bool, [String; 2])> {
    use notker::{document::Format, music::Boundary};
    let doc = Format::Gabc.parse(source).unwrap();
    let score = doc.scores().next().unwrap();
    score
        .groups
        .iter()
        .filter_map(|g| {
            let text = g.lyric.clone()?;
            let fields = std::array::from_fn(|i| {
                g.segments
                    .iter()
                    .filter_map(|s| s.nabc.get(i))
                    .map(String::as_str)
                    .collect::<Vec<_>>()
                    .join("/")
            });
            Some((text, g.before == Boundary::Continue, fields))
        })
        .collect()
}

#[test]
#[ignore = "requer os PDFs de npm run test:triplex e pdftoppm"]
fn reads_rendered_triplex_pages() {
    use notker_omr::{Options, recognize_with};
    let reference = include_str!("../../examples/edicao-09-nabc.gabc");
    let expected = syllables(reference);
    let dir = Path::new("../target/omr/triplex");
    fs::create_dir_all(dir).unwrap();
    for (layout, dpi) in [
        ("triplex", 150),
        ("triplex", 200),
        ("triplex", 240),
        ("triplex", 300),
        ("invertido", 300),
    ] {
        let name = format!("{layout}-{dpi}");
        let raster = Command::new("pdftoppm")
            .args([
                "-singlefile",
                "-png",
                "-r",
                &dpi.to_string(),
                &format!("../target/test-triplex/{layout}/notker.pdf"),
            ])
            .output()
            .unwrap();
        assert!(
            raster.status.success(),
            "{}",
            String::from_utf8_lossy(&raster.stderr)
        );
        let image = Image::from_png(&raster.stdout).unwrap();
        let result = recognize_with(
            &image,
            Options {
                export_nabc: true,
                laon_below: layout == "invertido",
                ..Options::default()
            },
        )
        .unwrap();
        fs::write(dir.join(format!("{name}.png")), raster.stdout).unwrap();
        fs::write(
            dir.join(format!("{name}.svg")),
            result.overlay_svg(&image).unwrap(),
        )
        .unwrap();
        fs::write(dir.join(format!("{name}.gabc")), &result.gabc).unwrap();
        assert_eq!(result.systems.len(), 2);
        assert!(
            result
                .systems
                .iter()
                .all(|s| s.triplex.is_some() && s.clef.as_deref() == Some("c4"))
        );
        assert_eq!(pitches(&result.gabc), pitches(reference), "{name}");
        let actual = syllables(&result.gabc);
        assert_eq!(actual.len(), expected.len(), "{name}");
        let mut hits = [0; 2];
        for ((lyric, joined, fields), (text, cont, wanted)) in actual.iter().zip(&expected) {
            assert_eq!((lyric, joined), (text, cont), "{name}");
            for i in 0..2 {
                hits[i] += usize::from(fields[i] == wanted[i]);
            }
        }
        println!(
            "{name} · {} alturas · {} sílabas · campos iguais por sílaba: São Galo {}, Laon {}",
            pitches(reference).len(),
            actual.len(),
            hits[0],
            hits[1]
        );
        if dpi == 300 {
            assert!(hits[0] >= 6 && hits[1] >= 6, "{name}: {hits:?}");
            assert!(result.gabc.contains("|cl!pilsc1lst3|cl!pelst2)"));
        }
    }
}
