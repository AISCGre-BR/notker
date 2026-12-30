//! Mede as pautas geradas por tests/omr/synthetic.py. A leitura só recebe os pixels.
use notker::music::{Event, Mark, Note, parse_events};
use notker_omr::{Image, Lyrics, transcribe};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::Write,
    path::PathBuf,
};

fn notes(code: &str) -> Vec<Note> {
    parse_events(code)
        .into_iter()
        .filter_map(|e| match e {
            Event::Note(n) => Some(n),
            _ => None,
        })
        .collect()
}

fn rhythm(notes: &[Note]) -> Vec<(usize, &Mark)> {
    notes
        .iter()
        .enumerate()
        .flat_map(|(i, n)| {
            n.marks.iter().filter_map(move |m| {
                matches!(
                    m,
                    Mark::Mora(_) | Mark::VerticalEpisema(_) | Mark::HorizontalEpisema(_)
                )
                .then_some((i, m))
            })
        })
        .collect()
}

#[derive(Default)]
struct Counts {
    samples: usize,
    pitches: usize,
    figures: usize,
    signs: usize,
    marked: usize,
    extra: usize,
    exact: usize,
    failed: usize,
}

impl Counts {
    fn count(&mut self, expected: &str, actual: &str) {
        let a = notes(expected);
        let b = notes(actual);
        self.samples += 1;
        self.failed += usize::from(actual.is_empty());
        self.pitches += usize::from(
            a.iter()
                .map(|n| n.position)
                .eq(b.iter().map(|n| n.position)),
        );
        let shape = |n: &Note| (n.shape, n.orientation(), n.liquescence(), n.onset);
        self.figures += usize::from(a.iter().map(shape).eq(b.iter().map(shape)));
        let signs = rhythm(&a);
        if !signs.is_empty() {
            self.marked += 1;
            self.signs += usize::from(signs == rhythm(&b));
        } else if !rhythm(&b).is_empty() {
            self.extra += 1;
        }
        self.exact += usize::from(expected == actual);
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(
        env::args_os()
            .nth(1)
            .unwrap_or_else(|| "target/omr/synthetic".into()),
    );
    let table = fs::read_to_string(dir.join("samples.tsv"))?;
    let mut results = fs::File::create(dir.join("results.tsv"))?;
    let mut counts = BTreeMap::<String, Counts>::new();
    let mut examples = BTreeSet::new();
    let mut gallery = fs::File::create(dir.join("gallery.html"))?;
    writeln!(
        gallery,
        r#"<!doctype html><html lang="pt-BR"><meta charset="utf-8">
<title>Notker · notação quadrada</title><style>
body{{font:16px system-ui,sans-serif;max-width:1100px;margin:2rem auto;padding:0 1rem;background:#f6f4f0;color:#222}}
main{{display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:1rem}}
article{{background:white;border:1px solid #ddd;border-radius:8px;padding:1rem}}
h2{{font-size:1rem}} p{{margin:.3rem 0}} img{{width:100%;display:block}}
svg{{width:100%;height:auto;display:block}} code{{overflow-wrap:anywhere}}
.ok{{color:#24612d}} .wrong{{color:#9f2434}}
</style><h1>Notker · reconhecimento da notação quadrada</h1>
<p>Primeiro acerto e primeira divergência literal de cada família (corpus comum) ou condição (ensaio fotográfico), em imagens de 24 px por entrelinha. A camada vermelha representa a leitura automática. Passe o ponteiro sobre as figuras para ver as hipóteses.</p>
<label><input type="checkbox" checked onchange="document.body.classList.toggle('hide', !this.checked)"> Mostrar hipóteses</label>
<style>.hide .prediction{{display:none}}</style>
<main>"#
    )?;
    writeln!(
        results,
        "image\tfamily\tgabc\tfont\tgap\tcondition\tactual\terror"
    )?;
    for line in table.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let &[name, family, code, font, gap, condition] = fields.as_slice() else {
            return Err(format!("Linha inválida: {line}").into());
        };
        let category = if matches!(condition, "clean" | "blur") {
            family
        } else {
            condition
        };
        let im = Image::from_png(&fs::read(dir.join(name))?)?;
        let (actual, error) = match transcribe(&im, Lyrics::Skip) {
            Ok(page) => {
                let value = notker::gabc::parse(&page.gabc)?
                    .groups
                    .iter()
                    .skip(1)
                    .map(|g| g.fields[0])
                    .collect::<Vec<_>>()
                    .join(" ");
                if gap == "24" && examples.insert((category.to_string(), value == code)) {
                    let status = if value == code { "ok" } else { "wrong" };
                    writeln!(
                        gallery,
                        "<article><h2>{} · {} · {}</h2><p>Referência <code>{}</code></p><p class=\"{status}\">Leitura <code>{}</code></p>{}</article>",
                        escape(family),
                        escape(font),
                        escape(condition),
                        escape(code),
                        escape(&value),
                        page.overlay_svg(&im)?
                    )?;
                }
                (value, String::new())
            }
            Err(e) => {
                if gap == "24" && examples.insert((category.to_string(), false)) {
                    writeln!(
                        gallery,
                        "<article><h2>{} · {} · {}</h2><p>Referência <code>{}</code></p><p class=\"wrong\">Sem leitura: {}</p><img src=\"{}\" alt=\"Imagem original\"></article>",
                        escape(family),
                        escape(font),
                        escape(condition),
                        escape(code),
                        escape(&e),
                        escape(name)
                    )?;
                }
                (String::new(), e.replace(['\n', '\t'], " "))
            }
        };
        writeln!(results, "{line}\t{actual}\t{error}")?;
        for key in [
            family.to_string(),
            font.to_string(),
            format!("{gap}-{condition}"),
            "Total".into(),
        ] {
            counts.entry(key).or_default().count(code, &actual);
        }
    }
    writeln!(gallery, "</main></html>")?;
    if counts.is_empty() {
        return Err("Manifesto vazio".into());
    }
    println!("Conjunto\tAmostras\tAlturas\tFiguras\tRitmo\tRitmo extra\tLiteral\tSem leitura");
    for (key, c) in counts {
        println!(
            "{key}\t{}\t{}\t{}\t{}/{}\t{}\t{}\t{}",
            c.samples, c.pitches, c.figures, c.signs, c.marked, c.extra, c.exact, c.failed
        );
    }
    Ok(())
}
