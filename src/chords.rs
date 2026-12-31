//! Cifras declarativas em ALT. Não é um interpretador de TeX.
use std::fmt;

pub const MACRO: &str = "\\NotkerCifra{";
pub const FONT: &str = "TeX Gyre Pagella";
const NOTES: [char; 7] = ['C', 'D', 'E', 'F', 'G', 'A', 'B'];

#[derive(Clone, Debug, PartialEq, Eq)]
struct Pitch {
    letter: usize,
    alter: i32,
}
impl Pitch {
    fn parse(source: &str) -> Option<(Self, &str)> {
        let mut chars = source.chars();
        let first = chars.next()?.to_ascii_uppercase();
        let letter = NOTES.iter().position(|c| *c == first)?;
        let mut alter = 0;
        let mut rest = chars.as_str();
        if let Some(c @ ('#' | '♯' | 'b' | '♭')) = rest.chars().next() {
            alter = if matches!(c, '#' | '♯') { 1 } else { -1 };
            rest = &rest[c.len_utf8()..];
        }
        Some((Self { letter, alter }, rest))
    }
    fn fifths(&self, steps: i32) -> Self {
        let place = [1, 3, 5, 0, 2, 4, 6][self.letter] + 7 * self.alter + steps;
        Self {
            letter: [3, 0, 4, 1, 5, 2, 6][place.rem_euclid(7) as usize],
            alter: place.div_euclid(7),
        }
    }
}
impl fmt::Display for Pitch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", NOTES[self.letter])?;
        for _ in 0..self.alter.abs() {
            write!(f, "{}", if self.alter < 0 { '♭' } else { '♯' })?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chord {
    root: Pitch,
    quality: String,
    bass: Option<Pitch>,
}

impl Chord {
    /// A–G, acidentes, qualidade e extensões, baixo de inversão.
    /// Apenas vocabulário declarativo, sem caracteres executáveis pelo TeX.
    pub fn parse(source: &str) -> Result<Self, String> {
        let invalid = || {
            "Cifra inválida. Use A–G, acidentes, extensões e baixo opcional (ex.: C#m7/G#)."
                .to_owned()
        };
        let text = source.trim();
        if text.is_empty() || text.chars().count() > 64 {
            return Err(invalid());
        }
        let (root, mut quality) = Pitch::parse(text).ok_or_else(invalid)?;
        let mut bass = None;
        if let Some((before, after)) = quality.rsplit_once('/') {
            if let Some((pitch, "")) = Pitch::parse(after) {
                quality = before;
                bass = Some(pitch);
            }
        }
        let mut rest = quality;
        let mut normalized = String::new();
        let mut depth = 0;
        while !rest.is_empty() {
            if let Some(token) = [
                "maj", "min", "dim", "aug", "sus", "add", "omit", "alt", "no", "m", "M",
            ]
            .iter()
            .find(|token| rest.starts_with(**token))
            {
                normalized.push_str(token);
                rest = &rest[token.len()..];
                continue;
            }
            let c = rest.chars().next().unwrap();
            rest = &rest[c.len_utf8()..];
            match c {
                '(' if depth == 0 => depth += 1,
                ')' if depth == 1 => depth -= 1,
                '#' | '♯' => {
                    normalized.push('♯');
                    continue;
                }
                'b' | '♭' => {
                    normalized.push('♭');
                    continue;
                }
                '0'..='9' | '+' | '-' | '°' | 'ø' | 'Δ' | ',' => (),
                '/' if rest.starts_with(|c: char| c.is_ascii_digit()) => (),
                _ => return Err(invalid()),
            }
            normalized.push(c);
        }
        if depth != 0 {
            return Err(invalid());
        }
        Ok(Self {
            root,
            quality: normalized,
            bass,
        })
    }
    /// Mesma escolha enarmônica da transposição da pauta moderna.
    pub fn transpose_fifths(&self, steps: i32) -> Self {
        Self {
            root: self.root.fifths(steps),
            quality: self.quality.clone(),
            bass: self.bass.as_ref().map(|pitch| pitch.fifths(steps)),
        }
    }
}
impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.root, self.quality)?;
        if let Some(bass) = &self.bass {
            write!(f, "/{bass}")?;
        }
        Ok(())
    }
}

/// Reconhece somente a macro no começo de um ALT; preserva a rubrica restante.
pub struct Annotation<'a> {
    pub chord: Chord,
    pub prefix: &'a str,
    pub rubric: &'a str,
}
pub fn annotation(above: &str) -> Option<Annotation<'_>> {
    let body = above.strip_prefix(MACRO)?;
    let (symbol, rest) = body.split_once('}')?;
    if rest.contains(MACRO) {
        return None;
    }
    let chord = Chord::parse(&symbol.replace("$(", "(").replace("$)", ")")).ok()?;
    let prefix = &above[..MACRO.len() + symbol.len() + 1];
    Some(Annotation {
        chord,
        prefix,
        rubric: rest.trim_start(),
    })
}

/// Uma única tag ALT, para que o Gregorio não sobrescreva uma indicação com a outra.
fn above_range(lyric: &str) -> Result<Option<(usize, usize)>, String> {
    let mut range = None;
    let mut rest = lyric;
    while let Some(c) = rest.chars().next() {
        let mut taken = c.len_utf8();
        if c == '$' {
            taken += rest[1..].chars().next().map_or(0, char::len_utf8);
        } else if let Some((open, close)) = [("<v>", "</v>"), ("<sp>", "</sp>")]
            .into_iter()
            .find(|(open, _)| rest.starts_with(open))
        {
            taken = open.len()
                + rest[open.len()..]
                    .find(close)
                    .ok_or("Marcação literal sem fechamento.")?
                + close.len();
        } else if let Some(body) = rest.strip_prefix("<alt>") {
            let end = body
                .find("</alt>")
                .ok_or("Texto acima da pauta inválido.")?;
            if range.is_some() {
                return Err("Edite os múltiplos textos acima da pauta em Código.".into());
            }
            let start = lyric.len() - rest.len() + 5;
            range = Some((start, start + end));
            taken = 5 + end + 6;
        } else if c == '[' {
            let mut chars = rest.char_indices().skip(1);
            while let Some((i, c)) = chars.next() {
                if c == '$' {
                    chars.next();
                } else if c == ']' {
                    taken = i + 1;
                    break;
                }
            }
        }
        rest = &rest[taken..];
    }
    Ok(range)
}

pub fn annotation_in_lyric(lyric: &str) -> Option<Annotation<'_>> {
    let (start, end) = above_range(lyric).ok()??;
    annotation(&lyric[start..end])
}

pub fn with_chord(lyric: &str, value: &str) -> Result<String, String> {
    let range = above_range(lyric)?;
    let source = range.map_or("", |(start, end)| &lyric[start..end]);
    let content = with_symbol(source, value, false)?;
    let tag = if content.is_empty() {
        String::new()
    } else {
        format!("<alt>{content}</alt>")
    };
    Ok(match range {
        Some((start, end)) => format!("{}{}{}", &lyric[..start - 5], tag, &lyric[end + 6..]),
        None if tag.is_empty() => lyric.into(),
        None => format!("{lyric}{tag}"),
    })
}

// Dentro da música, parênteses sem escape delimitam o fim da sílaba no Gregorio.
fn symbol_text(chord: &Chord, directive: bool) -> String {
    if directive {
        chord.to_string().replace('(', "$(").replace(')', "$)")
    } else {
        chord.to_string()
    }
}

pub fn with_symbol(body: &str, value: &str, directive: bool) -> Result<String, String> {
    let chord = if value.trim().is_empty() {
        None
    } else {
        Some(Chord::parse(value)?)
    };
    let rubric = if let Some(a) = annotation(body) {
        a.rubric
    } else if body.contains(MACRO) {
        return Err("Macro de cifra inválida; edite-a em Código.".into());
    } else {
        body
    };
    let Some(chord) = chord else {
        return Ok(rubric.into());
    };
    let symbol = symbol_text(&chord, directive);
    let space = if rubric.is_empty() { "" } else { " " };
    Ok(format!("{MACRO}{symbol}}}{space}{rubric}"))
}

pub fn directive_text(source: &str) -> Option<&str> {
    source.strip_prefix("[alt:")?.strip_suffix(']')
}

pub struct Directive<'a> {
    pub segment: usize,
    pub event: usize,
    pub text: &'a str,
}

/// No Gregorio, [alt:…] antecede a nota de destino. A projeção lê o texto
/// e o editor usa as mesmas posições para alterar somente a diretiva escolhida.
pub fn note_annotations(group: &crate::music::Group) -> impl Iterator<Item = Vec<Directive<'_>>> {
    use crate::music::Event;
    let mut pending = Vec::new();
    group
        .segments
        .iter()
        .enumerate()
        .flat_map(|(segment, s)| {
            s.events
                .iter()
                .enumerate()
                .map(move |(event, e)| (segment, event, e))
        })
        .filter_map(move |(segment, event, e)| {
            match e {
                Event::Directive(t) => {
                    if let Some(text) = directive_text(t) {
                        pending.push(Directive {
                            segment,
                            event,
                            text,
                        });
                    }
                }
                Event::Note(_) => return Some(std::mem::take(&mut pending)),
                _ => (),
            }
            None
        })
}

fn plain_text(source: &str, directive: bool) -> Option<String> {
    let a = annotation(source)?;
    let symbol = symbol_text(&a.chord, directive);
    let space = if a.rubric.is_empty() { "" } else { " " };
    Some(format!("{symbol}{space}{}", a.rubric))
}

/// Cópia GABC nativa para leitores sem o pacote Notker: mantém a rubrica,
/// os comentários e a música; perde somente a semântica explícita da cifra.
pub fn plain_gabc(source: &str) -> Result<String, String> {
    let mut score = crate::gabc::parse(source).map_err(|err| err.to_string())?;
    let lines = score
        .headers
        .iter()
        .find(|h| h.name.eq_ignore_ascii_case("nabc-lines"))
        .and_then(|h| h.value.trim().parse::<usize>().ok())
        .unwrap_or(0);
    let stride = if lines == 0 {
        usize::MAX
    } else {
        lines.saturating_add(1)
    };
    let mut fields = Vec::new();
    for (g, group) in score.groups.iter_mut().enumerate() {
        if let Ok(Some((start, end))) = above_range(&group.lyric)
            && let Some(text) = plain_text(&group.lyric[start..end], false)
        {
            group.lyric.replace_range(start..end, &text);
        }
        // Só altere diretivas de música quadrada, mantendo os campos NABC literais.
        for (i, field) in group.fields.iter().enumerate().step_by(stride) {
            if !field.contains(MACRO) {
                continue;
            }
            let mut rest = *field;
            let mut output = String::new();
            while !rest.is_empty() {
                let (event, tail) = crate::music::next_event(rest);
                if let crate::music::Event::Directive(t) = event
                    && let Some(text) = directive_text(&t).and_then(|body| plain_text(body, true))
                {
                    output.push_str(&format!("[alt:{text}]"));
                } else {
                    output.push_str(&rest[..rest.len() - tail.len()]);
                }
                rest = tail;
            }
            fields.push((g, i, output));
        }
    }
    for (g, i, output) in &fields {
        score.groups[*g].fields[*i] = output;
    }
    Ok(crate::gabc::write(&score))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chord_syntax_and_safe_transposition() {
        for (input, expected) in [
            ("C#m7/G#", "C♯m7/G♯"),
            ("Bbmaj7", "B♭maj7"),
            ("G7(b9,#11)", "G7(♭9,♯11)"),
            ("C6/9", "C6/9"),
            ("Fø7", "Fø7"),
        ] {
            assert_eq!(Chord::parse(input).unwrap().to_string(), expected);
        }
        for invalid in [
            "C\\input{x}",
            "C%a",
            "C{a}",
            "D7(#9",
            "H7",
            "C/foo",
            "C text",
        ] {
            assert!(Chord::parse(invalid).is_err(), "{invalid}");
        }
        assert_eq!(
            Chord::parse("C#m7/G#")
                .unwrap()
                .transpose_fifths(2)
                .to_string(),
            "D♯m7/A♯"
        );
        assert_eq!(
            Chord::parse("Bb/F")
                .unwrap()
                .transpose_fifths(2)
                .to_string(),
            "C/G"
        );
    }
    #[test]
    fn native_copy_keeps_music_headers_and_comments() {
        let input = "name: Exercise;\nnabc-lines: 1;\n%%\n(c4) A<alt>\\NotkerCifra{B♭m7} Solo</alt>(g|vi) % comment\nmen<alt>A</alt>(h) (::)\n";
        let expected = input.replace(r"\NotkerCifra{B♭m7}", "B♭m7");
        assert_eq!(plain_gabc(input).unwrap(), expected);
    }

    #[test]
    fn plain_copy_replaces_directives_only_in_square_music() {
        let source =
            "nabc-lines: 1;\n%%\n(c4) A(g|vi|h[alt:\\NotkerCifra{F♯m7$(♭9$)} Solo]/i|ta) (::)\n";
        assert_eq!(
            plain_gabc(source).unwrap(),
            source.replace(r"\NotkerCifra{F♯m7$(♭9$)}", "F♯m7$(♭9$)")
        );
    }

    #[test]
    fn inserts_replaces_and_removes_only_the_chord() {
        let source = "Ky<alt>Solo</alt>[Senhor]";
        let marked = with_chord(source, "Bbm7").unwrap();
        assert_eq!(marked, "Ky<alt>\\NotkerCifra{B♭m7} Solo</alt>[Senhor]");
        assert_eq!(
            with_chord(&marked, "G7(b9)").unwrap(),
            "Ky<alt>\\NotkerCifra{G7(♭9)} Solo</alt>[Senhor]"
        );
        assert_eq!(with_chord(&marked, "").unwrap(), source);
        assert!(with_chord("A<alt>Solo</alt><alt>Todos</alt>", "C").is_err());
    }
}
