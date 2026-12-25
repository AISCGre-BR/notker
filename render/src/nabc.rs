//! Notação adiastemática nas fontes de São Galo e Laon.
use crate::{Engraving, Page};
use std::{collections::HashMap, sync::OnceLock};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tradition {
    #[default]
    Gall,
    Laon,
}

impl Tradition {
    pub fn family(self) -> &'static str {
        match self {
            Self::Gall => "gregall",
            Self::Laon => "grelaon",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Gall => "São Galo",
            Self::Laon => "Laon",
        }
    }

    fn other(self) -> Self {
        match self {
            Self::Gall => Self::Laon,
            Self::Laon => Self::Gall,
        }
    }

    /// Tradição do primeiro campo. O GABC não a declara; no automático, vale a
    /// ordem que deixa menos campos sem desenho e o empate fica com São Galo.
    /// A mesma regra está em `ui/nabc.ts`.
    fn first(page: &Page, style: &Engraving) -> Self {
        match style.first_nabc {
            "gregall" => return Self::Gall,
            "grelaon" => return Self::Laon,
            _ => (),
        }
        let missing = |first: Self| {
            page.groups
                .iter()
                .flat_map(|g| &g.segments)
                .flat_map(|s| s.fields.iter().take(2).enumerate())
                .filter(|(layer, source)| {
                    !shape(source, first.for_layer(*layer), 1.0)
                        .unsupported
                        .is_empty()
                })
                .count()
        };
        if missing(Self::Laon) < missing(Self::Gall) {
            Self::Laon
        } else {
            Self::Gall
        }
    }

    /// Tradição de uma camada, a partir da tradição da primeira.
    pub fn for_layer(self, layer: usize) -> Self {
        if layer == 0 { self } else { self.other() }
    }

    pub fn color(self, style: &Engraving) -> &str {
        match self {
            Self::Gall => &style.gall_color,
            Self::Laon => &style.laon_color,
        }
    }

    pub fn aligns_body(self, style: &Engraving) -> bool {
        "neume"
            == match self {
                Self::Gall => style.gall_alignment,
                Self::Laon => style.laon_alignment,
            }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Placement {
    pub first: Tradition,
    pub above: Option<Tradition>,
    pub below: Option<Tradition>,
}

impl Placement {
    /// A disposição vale para a peça inteira. Um campo vazio em uma sílaba
    /// não desloca a outra tradição.
    pub fn new(page: &Page, style: &Engraving) -> Self {
        let first = Tradition::first(page, style);
        let fonts: Vec<_> = (0..2)
            .filter(|&i| {
                page.groups
                    .iter()
                    .flat_map(|g| &g.segments)
                    .any(|s| s.fields.get(i).is_some_and(|f| !f.trim().is_empty()))
            })
            .map(|i| first.for_layer(i))
            .collect();
        let find =
            |wanted: &dyn Fn(&str) -> bool| fonts.iter().copied().find(|f| wanted(f.family()));
        let single = || match style.nabc_single {
            "auto" => fonts.first().copied(),
            name => find(&|f| f == name),
        };
        let (above, below) = match style.nabc_mode {
            "hidden" => (None, None),
            "above" => (single(), None),
            "below" => (None, single()),
            "auto" if fonts.len() == 1 => (Some(fonts[0]), None),
            _ => (
                find(&|f| f == style.nabc_top),
                find(&|f| f != style.nabc_top),
            ),
        };
        Self {
            first,
            above,
            below,
        }
    }
}

/// Código, avanço e limites xMin, yMin, xMax, yMax em milésimos de em.
type Metric = [i32; 6];

#[derive(Default)]
struct Table {
    metrics: HashMap<&'static str, Metric>,
    /// Glifos com várias letras, sem distinguir a ordem das posições.
    compounds: HashMap<String, Metric>,
}

fn tables() -> &'static [Table; 2] {
    static TABLES: OnceLock<[Table; 2]> = OnceLock::new();
    TABLES.get_or_init(|| {
        // O arquivo gerado tem uma métrica por linha. Isso dispensa um leitor de JSON.
        let mut tables = <[Table; 2]>::default();
        let mut current = 0;
        for line in include_str!("../data/nabc-metrics.json").lines() {
            let Some((key, value)) = line.trim().split_once(": ") else {
                continue;
            };
            let key = key.trim_matches('"');
            if value == "{" {
                current = usize::from(key == "grelaon");
                continue;
            }
            let mut numbers = value
                .trim_matches(['[', ']', ','])
                .split(',')
                .map(|n| n.trim().parse().expect("métrica válida"));
            let metric = std::array::from_fn(|_| numbers.next().expect("seis métricas"));
            let table = &mut tables[current];
            table.metrics.insert(key, metric);
            if letters_at(key).is_some_and(|at| letters_at(&key[at + 2..]).is_some()) {
                table.compounds.insert(normalize_letters(key), metric);
            }
        }
        tables
    })
}

fn table(font: Tradition) -> &'static Table {
    &tables()[usize::from(font == Tradition::Laon)]
}

/// Grafias equivalentes em São Galo. Prefira sempre a forma própria da fonte.
const ALIASES: &[(&str, &str)] = &[
    ("ci~", "cl>"),
    ("pe~", "ta>"),
    ("vs~", "ta>"),
    ("pf~", "po>"),
    ("sc~", "pe>2"),
    ("sa~", "pe>2"),
    ("suu1", "ta-"),
    ("ppu1", "ta-"),
    ("pfG", "sfM"),
    ("cl~", "vi>"),
    ("pr~", "vs>"),
    ("visu2", "ci"),
    ("vi-su2", "ci-"),
    ("visu3", "ci1"),
    ("visu1sux1", "ci>"),
    ("clSsut1", "ciG"),
    ("clSsu2", "ciG1"),
    ("visu1suw1", "ciM"),
    ("vi-su1suw1", "ciM-"),
    ("visu1sut1", "ciS"),
    ("visut2", "ciS1"),
    ("visu2lsc3", "cilsc3"),
    ("vipp2", "sc"),
    ("vi-ppt2", "sc-"),
    ("vipp3", "sc1"),
    ("vi>pp2", "sc>"),
    ("peppt1", "scG"),
    ("vippt2", "scS"),
    ("ta>ppt1", "sc~"),
    ("clpp2", "sf"),
    ("cl-ppt2", "sf-"),
    ("cl>pp2", "sf>"),
    ("toppt1", "sfG"),
    ("clMpp2", "sfM1"),
    ("clppt2", "sfS"),
    ("clpp2lsc2", "sflsc2"),
    ("ciSppt1", "vippt1su1sut1"),
    ("cippt1", "vippt1su2"),
    ("cippt1lsc3", "vippt1su2lsc3"),
    ("cippu1", "vippu1su2"),
    ("cippu1lsc3", "vippu1su2lsc3"),
    ("clppt1", "toG"),
    ("pf!cl~", "cl!po>"),
    ("pf!cl~ppt1", "cl!po>ppt1"),
];

fn letters_at(key: &str) -> Option<usize> {
    [key.find("ls"), key.find("lt")].into_iter().flatten().min()
}

/// Ordene as letras pela posição. A ordem das letras na mesma posição
/// continua significativa.
fn normalize_letters(key: &str) -> String {
    let Some(at) = letters_at(key) else {
        return key.into();
    };
    let mut letters = Vec::new();
    let mut rest = &key[at..];
    while !rest.is_empty() {
        let Some(length) = letter_length(rest) else {
            return key.into();
        };
        letters.push(&rest[..length]);
        rest = &rest[length..];
    }
    letters.sort_by_key(|l| l.as_bytes()[l.len() - 1]);
    key[..at].to_owned() + &letters.concat()
}

fn letter_length(text: &str) -> Option<usize> {
    let body = text
        .strip_prefix("ls")
        .or_else(|| text.strip_prefix("lt"))?;
    let end = body.find(|c: char| !(c.is_ascii_lowercase() || c == '+' || c == '-'))?;
    (end > 0 && matches!(body.as_bytes()[end], b'1'..=b'9')).then_some(end + 3)
}

fn metric(font: Tradition, key: &str) -> Option<Metric> {
    let table = table(font);
    let alias = || {
        let (_, name) = ALIASES.iter().find(|(from, _)| *from == key)?;
        table.metrics.get(name)
    };
    table
        .metrics
        .get(key)
        .or_else(|| (font == Tradition::Gall).then(alias).flatten())
        .or_else(|| table.compounds.get(&normalize_letters(key)))
        .copied()
}

struct Unit {
    /// Fim da unidade, em bytes do campo.
    end: usize,
    /// Nome do glifo, vazio quando a sintaxe não é reconhecida.
    key: String,
    /// Altura da primeira base, de `a` a `p`.
    level: i32,
    additions: Vec<String>,
}

const HEIGHTS: &str = "abcdefghijklmnp";

fn read_unit(source: &str, start: usize) -> Unit {
    let mut end = start;
    let mut key = String::new();
    let mut first = None;
    loop {
        let Some((length, name, level)) = read_base(&source[end..]) else {
            key.clear();
            end += source[end..].chars().next().map_or(0, char::len_utf8);
            break;
        };
        end += length;
        let level = level.unwrap_or(5);
        let relative = 5 + level - first.unwrap_or(level);
        if first.is_some() {
            key.push('!');
        }
        key += &name;
        if relative != 5 {
            key.push('h');
            let height = usize::try_from(relative)
                .ok()
                .and_then(|i| HEIGHTS.chars().nth(i));
            key.push(height.unwrap_or('?'));
        }
        first.get_or_insert(level);
        if !source[end..].starts_with('!') {
            break;
        }
        end += 1;
    }
    let mut additions = Vec::new();
    while !key.is_empty()
        && let Some(length) = addition_length(&source[end..])
    {
        additions.push(source[end..end + length].to_owned());
        end += length;
    }
    Unit {
        end,
        key,
        level: first.unwrap_or(5),
        additions,
    }
}

/// Lê duas letras, modificadores, variante e altura explícita.
fn read_base(text: &str) -> Option<(usize, String, Option<i32>)> {
    let bytes = text.as_bytes();
    if !bytes.get(..2)?.iter().all(u8::is_ascii_lowercase) {
        return None;
    }
    let modifiers = bytes[2..]
        .iter()
        .take_while(|b| b"MSG><~-".contains(b))
        .count();
    let mut end = 2 + modifiers;
    let mut name = text[..2].to_owned();
    name.extend("MSG-><~".chars().filter(|m| text[2..end].contains(*m)));
    if let Some(digit @ b'1'..=b'9') = bytes.get(end) {
        name.push(char::from(*digit));
        end += 1;
    }
    let mut level = None;
    if bytes.get(end) == Some(&b'h')
        && let Some(height @ (b'a'..=b'n' | b'p')) = bytes.get(end + 1)
    {
        level = HEIGHTS.find(char::from(*height)).map(|i| i as i32);
        end += 2;
    }
    Some((end, name, level))
}

fn addition_length(text: &str) -> Option<usize> {
    if !(text.starts_with("pp") || text.starts_with("su")) {
        return letter_length(text);
    }
    let bytes = text.as_bytes();
    let at = 2 + usize::from(bytes.get(2).is_some_and(|b| b"tuvwxyqnz".contains(b)));
    matches!(bytes.get(at), Some(b'1'..=b'9')).then_some(at + 1)
}

pub struct Sign {
    pub char: char,
    pub x: f64,
    pub y: f64,
    pub missing: bool,
}

/// Sinais posicionados a partir da origem, com o eixo vertical para baixo.
pub struct Run {
    pub signs: Vec<Sign>,
    pub unsupported: Vec<String>,
    /// O avanço define a âncora. Os limites de tinta evitam colisões.
    pub center: f64,
    pub body_center: f64,
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

struct Shaper {
    font: Tradition,
    scale: f64,
    run: Run,
    x: f64,
    first_margin: f64,
    last_margin: f64,
    units: usize,
}

struct Candidate {
    main: Metric,
    pre: Option<Metric>,
    post: Option<Metric>,
    full: bool,
    rank: (usize, bool, bool),
}

impl Shaper {
    fn draw(&mut self, m: Metric, at: f64, y: f64, missing: bool) {
        let [code, _, x_min, y_min, x_max, y_max] = m;
        let run = &mut self.run;
        run.signs.push(Sign {
            char: char::from_u32(code as u32).expect("código da fonte"),
            x: at * self.scale,
            y: y * self.scale,
            missing,
        });
        run.left = run.left.min(at + f64::from(x_min));
        run.right = run.right.max(at + f64::from(x_max));
        run.top = run.top.min(y - f64::from(y_max));
        run.bottom = run.bottom.max(y - f64::from(y_min));
    }

    /// Entre os desenhos disponíveis, prefira o que incorpora mais sinais,
    /// como no GregorioTeX.
    fn choose(&self, unit: &Unit, outside: &[&str]) -> Option<Candidate> {
        let joined = |wanted: &dyn Fn(&str) -> bool| -> String {
            unit.additions
                .iter()
                .map(String::as_str)
                .filter(|c| wanted(c))
                .collect()
        };
        let pp = joined(&|c| c.starts_with("pp"));
        let su = joined(&|c| c.starts_with("su"));
        let center = joined(&|c| c.starts_with('l') && c.ends_with('5'));
        let mut best: Option<Candidate> = None;
        for with_prefix in [true, false] {
            for with_suffix in [true, false] {
                if with_prefix && pp.is_empty() || with_suffix && su.is_empty() {
                    continue;
                }
                let pre = (!with_prefix).then(|| metric(self.font, &pp)).flatten();
                let post = (!with_suffix).then(|| metric(self.font, &su)).flatten();
                if !with_prefix && !pp.is_empty() && pre.is_none()
                    || !with_suffix && !su.is_empty() && post.is_none()
                {
                    continue;
                }
                let mut stem = unit.key.clone();
                if with_prefix {
                    stem += &pp;
                }
                if with_suffix {
                    stem += &su;
                }
                stem += &center;
                let full = (!outside.is_empty())
                    .then(|| metric(self.font, &(stem.clone() + &outside.concat())))
                    .flatten();
                let Some(main) = full.or_else(|| metric(self.font, &stem)) else {
                    continue;
                };
                let letters = if full.is_some() { outside.len() } else { 0 };
                let weight = usize::from(with_prefix) + usize::from(with_suffix) + letters;
                let rank = (weight, with_suffix, full.is_some());
                if best.as_ref().is_none_or(|b| rank > b.rank) {
                    best = Some(Candidate {
                        main,
                        pre,
                        post,
                        full: full.is_some(),
                        rank,
                    });
                }
            }
        }
        best
    }

    fn compose(&mut self, unit: &Unit) -> Option<()> {
        if unit.key.is_empty()
            || ["pp", "su", "ls", "lt"]
                .iter()
                .any(|p| unit.key.starts_with(p))
        {
            return None;
        }
        let height = f64::from(table(self.font).metrics["cl"][5]);
        let y = f64::from(5 - unit.level) * height / 4.0;
        let outside: Vec<&str> = unit
            .additions
            .iter()
            .map(String::as_str)
            .filter(|c| c.starts_with('l') && !c.ends_with('5'))
            .collect();
        let chosen = self.choose(unit, &outside)?;
        let mut extra: Vec<(usize, Metric)> = Vec::new();
        if !chosen.full {
            for code in outside {
                let (name, position) = code.split_at(code.len() - 1);
                let position = usize::from(position.as_bytes()[0] - b'1');
                extra.push((position, metric(self.font, name)?));
            }
        }
        let mut widths = [0.0f64; 9];
        for (position, m) in &extra {
            widths[*position] += f64::from(m[1]);
        }
        let parts: Vec<Metric> = [chosen.pre, Some(chosen.main), chosen.post]
            .into_iter()
            .flatten()
            .collect();
        let w: f64 = parts.iter().map(|m| f64::from(m[1])).sum();
        let high = f64::from(parts.iter().map(|m| m[5]).max()?);
        let low = f64::from(parts.iter().map(|m| m[3]).min()?);
        let overhang = ((widths[1].max(widths[7]) - w) / 2.0).max(0.0);
        let margin = widths[0].max(widths[3]).max(widths[6]);
        if self.units == 1 {
            self.first_margin = margin + overhang;
        }
        self.last_margin = widths[2].max(widths[5]).max(widths[8]) + overhang;
        let start = self.x + margin + overhang;
        // Desenhe na ordem de leitura da caixa TeX, mantendo juntas as letras
        // de uma mesma posição e reservando as laterais das letras largas.
        let mut used = [0.0; 9];
        for column in 0..3 {
            for (p, m) in extra.iter().filter(|(p, _)| p % 3 == column) {
                let row = p / 3;
                let at = used[*p]
                    + match column {
                        0 => start - overhang - widths[*p],
                        1 => start + (w - widths[*p]) / 2.0,
                        _ => start + w + overhang,
                    };
                let (y_min, y_max) = (f64::from(m[3]), f64::from(m[5]));
                let py = match (column, row) {
                    (1, 0) => y - high + y_min - 30.0,
                    (1, _) => y - low + y_max + 30.0,
                    _ => y - [high, (high + low) / 2.0, low][row] + (y_max + y_min) / 2.0,
                };
                self.draw(*m, at, py, false);
                used[*p] += f64::from(m[1]);
            }
            if column == 0 {
                self.x = start;
                for part in &parts {
                    self.draw(*part, self.x, y, false);
                    self.x += f64::from(part[1]);
                }
            }
        }
        self.x += self.last_margin;
        Some(())
    }
}

pub fn shape(source: &str, font: Tradition, size: f64) -> Run {
    let scale = size / 1000.0;
    let mut shaper = Shaper {
        font,
        scale,
        run: Run {
            signs: Vec::new(),
            unsupported: Vec::new(),
            center: 0.0,
            body_center: 0.0,
            left: 0.0,
            right: 0.0,
            top: -500.0,
            bottom: 0.0,
        },
        x: 0.0,
        first_margin: 0.0,
        last_margin: 0.0,
        units: 0,
    };
    let mut i = 0;
    while let Some(c) = source[i..].chars().next() {
        if matches!(c, '/' | '`' | ' ') {
            shaper.x += if c == '`' { -260.0 } else { 260.0 };
            i += 1;
            continue;
        }
        let unit = read_unit(source, i);
        shaper.units += 1;
        if shaper.compose(&unit).is_none() {
            shaper.last_margin = 0.0;
            shaper.run.unsupported.push(source[i..unit.end].to_owned());
            shaper.draw([63, 530, 0, 0, 530, 750], shaper.x, 0.0, true);
            shaper.x += 590.0;
        }
        i = unit.end;
    }
    let Shaper {
        mut run,
        x,
        first_margin,
        last_margin,
        ..
    } = shaper;
    run.center = x * scale / 2.0;
    run.body_center = (x + first_margin - last_margin) * scale / 2.0;
    run.left = x.min(run.left) * scale;
    run.right = x.max(run.right) * scale;
    run.top *= scale;
    run.bottom *= scale;
    run
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(source: &str, font: Tradition) -> Vec<char> {
        shape(source, font, 32.0)
            .signs
            .iter()
            .map(|s| s.char)
            .collect()
    }

    #[test]
    fn every_neume_of_the_fonts_has_a_glyph() {
        for font in [Tradition::Gall, Tradition::Laon] {
            let neumes = table(font)
                .metrics
                .keys()
                .filter(|k| !["pp", "su", "ls", "lt"].iter().any(|p| k.starts_with(p)));
            for key in neumes {
                let run = shape(key, font, 32.0);
                assert!(run.unsupported.is_empty(), "{key}");
                assert_eq!(
                    run.signs[0].char as i32,
                    table(font).metrics[key][0],
                    "{key}"
                );
            }
        }
    }

    #[test]
    fn equivalent_spellings_share_the_glyph() {
        use Tradition::{Gall, Laon};
        for (font, code, equivalent) in [
            (Laon, "trsun1lsa5lsa3", "trsun1lsa3lsa5"),
            (Gall, "cl!pilst3lsc1", "cl!pilsc1lst3"),
            (Gall, "tohg!ciGhi", "to!ciGhh"),
            (Laon, "tohg!pohe", "to!pohd"),
        ] {
            assert_eq!(codes(code, font), codes(equivalent, font), "{code}");
            assert_eq!(codes(code, font).len(), 1, "{code}");
        }
    }

    #[test]
    fn invalid_text_becomes_a_question_mark() {
        for source in ["é", "vi!", "vi!é", "VI", "viha!clhp!clha"] {
            let run = shape(source, Tradition::Gall, 32.0);
            assert!(run.unsupported.iter().all(|u| !u.is_empty()), "{source}");
            assert!(run.signs.iter().any(|s| s.missing), "{source}");
        }
    }
}
