//! Letra, anotações e medida do texto. As larguras vêm de tabelas geradas
//! por `tools/text-metrics.py`, em milésimos de em.
use std::{collections::HashMap, sync::OnceLock};

#[derive(Default)]
struct Font {
    widths: HashMap<char, f64>,
    kerning: HashMap<(char, char), f64>,
}

fn fonts() -> &'static HashMap<&'static str, Font> {
    static FONTS: OnceLock<HashMap<&'static str, Font>> = OnceLock::new();
    FONTS.get_or_init(|| {
        let mut fonts = HashMap::new();
        let mut name = "";
        for line in include_str!("../data/text-metrics.txt").lines() {
            let fields: Vec<_> = line.split('\t').collect();
            match fields[..] {
                [head] => {
                    name = &head[1..];
                    fonts.insert(name, Font::default());
                }
                [width, chars] => {
                    let width = width.parse().expect("largura válida");
                    let font = fonts.get_mut(name).expect("fonte declarada");
                    font.widths.extend(chars.chars().map(|c| (c, width)));
                }
                [left, delta, right] => {
                    let delta = delta.parse().expect("ajuste válido");
                    let font = fonts.get_mut(name).expect("fonte declarada");
                    for a in left.chars() {
                        font.kerning.extend(right.chars().map(|b| ((a, b), delta)));
                    }
                }
                _ => unreachable!("linha inválida nas métricas"),
            }
        }
        fonts
    })
}

pub fn text_width(text: &str, size: f64, family: &str) -> f64 {
    let fonts = fonts();
    let font = fonts.get(family).unwrap_or(&fonts["*"]);
    let mut previous = None;
    let mut width = 0.0;
    for c in text.chars() {
        // Os acentos combinantes ficam sobre a letra anterior.
        if ('\u{300}'..='\u{36f}').contains(&c) {
            continue;
        }
        width += [font, &fonts["*"], &fonts["Junicode"]]
            .iter()
            .find_map(|f| f.widths.get(&c))
            .unwrap_or(&500.0);
        if let Some(before) = previous {
            width += font.kerning.get(&(before, c)).unwrap_or(&0.0);
        }
        previous = Some(c);
    }
    width * size / 1000.0
}

/// Indica se o texto tem sinais que só a Junicode oferece.
pub fn needs_junicode(text: &str, family: &str) -> bool {
    let fonts = fonts();
    text.chars().any(|c| {
        fonts["Junicode"].widths.contains_key(&c)
            && !fonts.get(family).is_some_and(|f| f.widths.contains_key(&c))
    })
}

#[derive(Default)]
pub struct Annotations {
    pub lyric: String,
    pub translation: String,
    pub translation_end: bool,
    pub above: String,
}

/// As anotações pertencem à sílaba GABC, mas não fazem parte da letra cantada.
/// Os escapes `$` protegem os delimitadores e o conteúdo literal não é interpretado.
pub fn annotations(source: &str) -> Annotations {
    let mut result = Annotations::default();
    let mut rest = source;
    while let Some(c) = rest.chars().next() {
        let mut taken = c.len_utf8();
        if c == '$' {
            taken += rest[1..].chars().next().map_or(0, char::len_utf8);
        } else if let Some(end) =
            [("<v>", "</v>"), ("<sp>", "</sp>")]
                .iter()
                .find_map(|(open, close)| {
                    let body = rest.strip_prefix(open)?;
                    Some(open.len() + body.find(close)? + close.len())
                })
        {
            taken = end;
        } else if let Some((text, after)) = rest
            .strip_prefix("<alt>")
            .and_then(|body| body.split_once("</alt>"))
        {
            result.above += text;
            rest = after;
            continue;
        } else if c == '['
            && let Some(end) = closing_bracket(rest)
        {
            match &rest[1..end] {
                "/" => result.translation_end = true,
                text => result.translation += text,
            }
            rest = &rest[end + 1..];
            continue;
        }
        result.lyric += &rest[..taken];
        rest = &rest[taken..];
    }
    result
}

fn closing_bracket(text: &str) -> Option<usize> {
    let mut chars = text.char_indices().skip(1);
    while let Some((i, c)) = chars.next() {
        match c {
            ']' => return Some(i),
            '$' => drop(chars.next()),
            _ => (),
        }
    }
    None
}

/// Cor e tamanho próprios de um texto, em comandos comuns do TeX. A leitura é a de `ui/ink.ts`.
#[derive(Default, PartialEq, Debug)]
pub struct Ink {
    pub color: Option<String>,
    pub points: Option<f64>,
}

fn braced(text: &str) -> Option<(&str, &str)> {
    let (value, rest) = text.strip_prefix('{')?.split_once('}')?;
    (!value.contains('{')).then_some((value, rest))
}

fn hex(value: &str) -> Option<String> {
    let mut parts = value.strip_prefix("rgb,255:")?.split(';');
    let mut color = String::from("#");
    for name in ["red,", "green,", "blue,"] {
        let part: u8 = parts.next()?.strip_prefix(name)?.parse().ok()?;
        color += &format!("{part:02x}");
    }
    parts.next().is_none().then_some(color)
}

/// Separa a cor e o tamanho do texto a que se aplicam.
pub fn ink(source: &str) -> (Ink, &str) {
    let verbatim = source.strip_prefix("<v>");
    let mut rest = verbatim.unwrap_or(source);
    let mut ink = Ink::default();
    let mut any = false;
    loop {
        if let Some((value, after)) = rest.strip_prefix(r"\color").and_then(braced) {
            ink.color = hex(value).or(ink.color);
            rest = after;
        } else if let Some((points, after)) = rest
            .strip_prefix(r"\fontsize")
            .and_then(braced)
            .and_then(|(points, after)| {
                let after = braced(after)?.1.strip_prefix(r"\selectfont")?;
                Some((points, after.strip_prefix(' ').unwrap_or(after)))
            })
        {
            ink.points = points.parse().ok().filter(|p| *p > 0.0).or(ink.points);
            rest = after;
        } else {
            break;
        }
        any = true;
    }
    if verbatim.is_some() {
        match rest.strip_prefix("</v>") {
            Some(after) => rest = after,
            None => any = false,
        }
    }
    if any {
        (ink, rest)
    } else {
        (Ink::default(), source)
    }
}

/// Tamanho da marca no início do texto, com os sinais `<` e `>`.
fn tag_length(text: &str) -> Option<usize> {
    let end = text.strip_prefix('<')?.find('>')?;
    (end > 0).then_some(end + 2)
}

/// Remove as marcas e resolve os escapes.
pub fn annotation_text(source: &str) -> String {
    let mut result = String::new();
    let mut rest = ink(source).1;
    while let Some(c) = rest.chars().next() {
        if let Some(length) = tag_length(rest) {
            rest = &rest[length..];
            continue;
        }
        rest = &rest[c.len_utf8()..];
        match rest.chars().next() {
            Some(escaped) if c == '$' && escaped != '\n' => {
                result.push(escaped);
                rest = &rest[escaped.len_utf8()..];
            }
            _ => result.push(c),
        }
    }
    result
}

pub fn plain_text(source: &str) -> String {
    annotation_text(&annotations(source).lyric).replace(['{', '}'], "")
}

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Format {
    pub bold: bool,
    pub italic: bool,
    pub elision: bool,
    pub color: bool,
    pub underline: bool,
    pub small: bool,
}

pub struct Run {
    pub text: String,
    pub format: Format,
}

fn special(key: &str) -> &str {
    match key {
        "V/" => "℣",
        "R/" => "℟",
        "A/" => "Ⱥ",
        "'oe" => "œ́",
        "'ae" => "ǽ",
        key => key,
    }
}

fn replace_specials(source: &str) -> String {
    let mut result = String::new();
    let mut rest = source;
    while let Some(at) = rest.find("<sp>") {
        let body = &rest[at + 4..];
        match body.find('<') {
            Some(end) if end > 0 && body[end..].starts_with("</sp>") => {
                result += &rest[..at];
                result += special(&body[..end]);
                rest = &body[end + 5..];
            }
            _ => {
                result += &rest[..at + 4];
                rest = body;
            }
        }
    }
    result + rest
}

/// Separa ℣, ℟ e Ⱥ, com o ponto que os acompanha, do restante da letra.
pub fn split_symbols(text: &str) -> impl Iterator<Item = (&str, bool)> {
    const SYMBOLS: [char; 3] = ['℣', '℟', 'Ⱥ'];
    let mut rest = text;
    std::iter::from_fn(move || {
        let first = rest.chars().next()?;
        let symbol = SYMBOLS.contains(&first);
        let end = if symbol {
            let tail = &rest[first.len_utf8()..];
            let tail = tail.strip_prefix('.').unwrap_or(tail);
            // O espaço seguinte vai com o texto. Sozinho, alguns leitores de SVG o ignoram.
            let next = tail.trim_start_matches(' ');
            let alone = next.is_empty() || next.starts_with(SYMBOLS);
            rest.len() - if alone { next.len() } else { tail.len() }
        } else {
            rest.find(SYMBOLS).unwrap_or(rest.len())
        };
        let (part, tail) = rest.split_at(end);
        rest = tail;
        Some((part, symbol))
    })
}

/// As marcas de texto podem começar em uma sílaba e terminar em outra.
pub fn lyric_runs(raw: &str, active: &mut Format) -> Vec<Run> {
    let text = replace_specials(ink(&annotations(raw).lyric).1)
        .replace(['{', '}'], "")
        .replace('+', "†")
        .replace('*', "∗");
    let mut runs = Vec::new();
    let mut rest = text.as_str();
    while !rest.is_empty() {
        if let Some(length) = tag_length(rest) {
            let name = &rest[1..length - 1];
            let (name, on) = match name.strip_prefix('/') {
                Some(name) => (name, false),
                None => (name, true),
            };
            match name {
                "b" => active.bold = on,
                "i" => active.italic = on,
                "e" => active.elision = on,
                "c" => active.color = on,
                "ul" => active.underline = on,
                "sc" => active.small = on,
                _ => (),
            }
            rest = &rest[length..];
            continue;
        }
        let end = rest
            .char_indices()
            .find(|(i, _)| tag_length(&rest[*i..]).is_some())
            .map_or(rest.len(), |(i, _)| i);
        let part = &rest[..end];
        rest = &rest[end..];
        if part.starts_with('<') {
            continue;
        }
        if !active.small {
            runs.push(Run {
                text: part.into(),
                format: *active,
            });
            continue;
        }
        // No versalete, só as minúsculas ficam reduzidas.
        for piece in part
            .chars()
            .collect::<Vec<_>>()
            .chunk_by(|a, b| a.is_lowercase() == b.is_lowercase())
        {
            let small = piece[0].is_lowercase();
            let text: String = piece.iter().collect();
            runs.push(Run {
                text: if small { text.to_uppercase() } else { text },
                format: Format { small, ..*active },
            });
        }
    }
    runs
}

/// Distância do início do texto ao ponto que fica sob a nota.
pub fn lyric_center(text: &str, source: &str, size: f64, family: &str, mode: &str) -> f64 {
    let width = |s: &str| text_width(s, size, family);
    let chars: Vec<char> = text.chars().collect();
    let slice = |from: usize, to: usize| chars[from..to].iter().collect::<String>();
    if mode == "firstletter" {
        return width(&slice(0, chars.len().min(1))) / 2.0;
    }
    if mode == "vowel" {
        let vowel = |c: &char| {
            c.to_lowercase()
                .all(|c| "aeiouyæœáéíóúýǽàèìòùâêîôûãõäëïöü".contains(c))
        };
        let mut start = chars.iter().position(vowel).unwrap_or(0);
        let mut end = start + chars[start..].iter().take_while(|c| vowel(c)).count();
        let marked = explicit_center(source).and_then(|(prefix, marked)| {
            let marked: Vec<char> = plain_text(marked).chars().collect();
            let prefix = plain_text(prefix).chars().count();
            // A inicial destacada não aparece mais no texto da sílaba.
            let removed = plain_text(source).chars().count() as isize - chars.len() as isize;
            let at = (prefix as isize - removed).max(0) as usize;
            let at = if prefix == 0 { 0 } else { at };
            (!marked.is_empty() && chars.get(at..)?.starts_with(&marked))
                .then_some((at, at + marked.len()))
        });
        if let Some(range) = marked {
            (start, end) = range;
        } else {
            // No latim, i e u antes de outra vogal podem ser consonantais.
            while end - start > 1 && matches!(chars[start], 'i' | 'u' | 'I' | 'U') {
                start += 1;
            }
        }
        if end > start {
            return width(&slice(0, start)) + width(&slice(start, end)) / 2.0;
        }
    }
    width(text) / 2.0
}

/// Separa o texto anterior e o conteúdo do primeiro par de chaves.
fn explicit_center(source: &str) -> Option<(&str, &str)> {
    source.match_indices('{').find_map(|(at, _)| {
        let body = &source[at + 1..];
        let end = body.find(['{', '}'])?;
        (end > 0 && body[end..].starts_with('}')).then_some((&source[..at], &body[..end]))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ink_is_read_from_tex_and_left_out_of_the_text() {
        let tex = r"\color{rgb,255:red,236;green,0;blue,140}\fontsize{12}{14.4}\selectfont ";
        let expected = Ink {
            color: Some("#ec008c".into()),
            points: Some(12.0),
        };
        assert_eq!(ink(&format!("{tex}La schola:")), (expected, "La schola:"));
        let source = format!("<v>{tex}</v>K{{y}}<alt>{tex}Todos</alt>[<v>{tex}</v>Se-]");
        assert_eq!(plain_text(&source), "Ky");
        assert_eq!(annotation_text(&annotations(&source).above), "Todos");
        assert_eq!(annotation_text(&annotations(&source).translation), "Se-");
        // Outros comandos não são do Notker e ficam como estão.
        for other in [r"<v>\textbf{a}</v>b", r"\color{red", "Ky"] {
            assert_eq!(ink(other), (Ink::default(), other));
        }
    }

    #[test]
    fn width_uses_kerning_and_a_fallback_font() {
        let width = |s| text_width(s, 1000.0, "Latin Modern Roman");
        assert_eq!(width("A"), 750.0);
        assert_eq!(width("AV"), 1389.0);
        assert_eq!(width("œ\u{301}"), width("œ"));
        assert!(width("Ж") > 0.0);
    }

    #[test]
    fn annotations_do_not_join_the_lyric() {
        let a = annotations("a$[<alt>em <i>cima</i></alt>b[tra$]du][/]<v>[x]</v>");
        assert_eq!(a.lyric, "a$[b<v>[x]</v>");
        assert_eq!(a.above, "em <i>cima</i>");
        assert_eq!(annotation_text(&a.translation), "tra]du");
        assert!(a.translation_end);
        assert_eq!(annotations("a[b$").lyric, "a[b$");
        assert_eq!(plain_text("<b>{A}</b>-<é"), "A-<é");
    }

    #[test]
    fn formatting_crosses_syllables() {
        let mut active = Format::default();
        let runs = lyric_runs("<sc>Dómi", &mut active);
        assert_eq!(runs[0].text, "D");
        assert_eq!(runs[1].text, "ÓMI");
        assert!(!runs[0].format.small && runs[1].format.small);
        let runs = lyric_runs("ne</sc> <sp>V/</sp>*", &mut active);
        assert_eq!(runs[1].text, " ℣∗");
        assert!(active == Format::default());
    }

    #[test]
    fn lyric_center_finds_the_sung_vowel() {
        let center =
            |text, source| lyric_center(text, source, 1000.0, "Latin Modern Roman", "vowel");
        let width = |s| text_width(s, 1000.0, "Latin Modern Roman");
        assert_eq!(center("iam", "iam"), width("i") + width("a") / 2.0);
        assert_eq!(center("lli", "l{l}i"), width("l") + width("l") / 2.0);
        assert_eq!(center("", ""), 0.0);
    }
}
