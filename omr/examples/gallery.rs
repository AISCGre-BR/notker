//! Gera um relatório local dos testes de imagem. As páginas do GregorioTeX
//! são opcionais e entram quando já foram geradas por npm run test:visual.
#[path = "../tests/common/mod.rs"]
mod common;
use common::{CASES, errors, pitches};
use notker_omr::{Image, recognize};
use std::{fmt::Write, fs, path::Path};

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let dir = root.join("target/omr");
    fs::create_dir_all(&dir)?;
    let mut body = String::new();
    for id in CASES {
        let reference = fs::read_to_string(root.join(format!("tests/visual/scores/{id}.gabc")))?;
        let name = reference
            .lines()
            .next()
            .unwrap()
            .trim_start_matches("name: ")
            .trim_end_matches(';');
        let expected = pitches(&reference);
        write!(body, "<article><h2>{}</h2>", escape(name))?;
        for (engine, file) in [
            ("Notker", format!("tests/visual/expected/{id}-notker.png")),
            ("GregorioTeX", format!("target/visual/{id}-gregorio-1.png")),
        ] {
            let path = root.join(file);
            if engine == "GregorioTeX" && !path.exists() {
                continue;
            }
            let im = Image::from_png(&fs::read(&path)?)?;
            let result = recognize(&im)?;
            let actual = pitches(&result.gabc);
            let distance = errors(&expected, &actual);
            let svg = result.overlay_svg(&im)?;
            fs::write(dir.join(format!("{id}-{engine}.svg")), &svg)?;
            let first = &result.systems.first().unwrap().staff;
            let last = &result.systems.last().unwrap().staff;
            let top = (first.top - first.gap * 2.).max(0.);
            let height = last.top + 6. * last.gap - top;
            // Só a área de exibição muda. O SVG avulso mantém a página inteira.
            let view = svg.replacen(
                "viewBox=\"0 0 920 1302\"",
                &format!("viewBox=\"0 {top} 920 {height}\""),
                1,
            );
            let count = expected.len();
            let label = match distance {
                0 => "Sequência exata".into(),
                1 => "1 correção".into(),
                n => format!("{n} correções"),
            };
            write!(
                body,
                r#"<section data-engine="{engine}" data-count="{count}" data-distance="{distance}">
              <div class="stats">{count} posições de referência · {} lidas <b>{label}</b></div>
              <div class="paper"><div style="aspect-ratio:920/{height}">{view}</div></div>
              <details><summary>Conferir o GABC</summary><h3>Leitura automática</h3><pre>{}</pre><h3>Referência</h3><pre>{}</pre></details>
              </section>"#,
                actual.len(),
                escape(&result.gabc),
                escape(&reference)
            )?;
        }
        body.push_str("</article>");
    }
    let html = include_str!("gallery.html").replace("<!-- scores -->", &body);
    let path = dir.join("Notker-OMR.html");
    fs::write(&path, html)?;
    println!("{}", path.display());
    Ok(())
}
