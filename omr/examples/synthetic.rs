//! Mede as pautas geradas por tests/omr/synthetic.py. A leitura só recebe os pixels.
use notker::music::{Event, Mark, Note, parse_events};
use notker_omr::{Image, Lyrics, transcribe};
use std::{collections::BTreeMap, env, fs, io::Write, path::PathBuf};

fn notes(code: &str) -> Vec<Note> {
    parse_events(code).into_iter().filter_map(|e| match e {
        Event::Note(n) => Some(n),
        _ => None,
    }).collect()
}

fn rhythm(notes: &[Note]) -> Vec<(usize, &Mark)> {
    notes.iter().enumerate().flat_map(|(i,n)| n.marks.iter().filter_map(move |m| {
        matches!(m, Mark::Mora(_) | Mark::VerticalEpisema(_) | Mark::HorizontalEpisema(_)).then_some((i,m))
    })).collect()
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
        self.pitches += usize::from(a.iter().map(|n| n.position).eq(b.iter().map(|n| n.position)));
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(env::args_os().nth(1).unwrap_or_else(|| "target/omr/synthetic".into()));
    let table = fs::read_to_string(dir.join("samples.tsv"))?;
    let mut results = fs::File::create(dir.join("results.tsv"))?;
    let mut counts = BTreeMap::<String, Counts>::new();
    writeln!(results, "image\tfamily\tgabc\tfont\tgap\tcondition\tactual\terror")?;
    for line in table.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let &[name, family, code, font, gap, condition] = fields.as_slice() else {
            return Err(format!("Linha inválida: {line}").into());
        };
        let im = Image::from_png(&fs::read(dir.join(name))?)?;
        let (actual, error) = match transcribe(&im, Lyrics::Skip) {
            Ok(page) => (notker::gabc::parse(&page.gabc)?.groups.iter().skip(1)
                .map(|g| g.fields[0]).collect::<Vec<_>>().join(" "), String::new()),
            Err(e) => (String::new(), e.replace(['\n','\t'], " ")),
        };
        writeln!(results, "{line}\t{actual}\t{error}")?;
        for key in [family.to_string(), font.to_string(), format!("{gap}-{condition}"), "Total".into()] {
            counts.entry(key).or_default().count(code, &actual);
        }
    }
    if counts.is_empty() {
        return Err("Manifesto vazio".into());
    }
    println!("Conjunto\tAmostras\tAlturas\tFiguras\tRitmo\tRitmo extra\tLiteral\tSem leitura");
    for (key, c) in counts {
        println!("{key}\t{}\t{}\t{}\t{}/{}\t{}\t{}\t{}", c.samples,c.pitches,c.figures,c.signs,c.marked,c.extra,c.exact,c.failed);
    }
    Ok(())
}
