use super::{
    Accidental, Clef, ClefKind, Custos, Division, Event, Mark, Note, Onset, Placement, Segment,
    Shape, StaffPosition,
};

/// O primeiro campo é música quadrada. Cada conjunto de N linhas NABC
/// é seguido por um novo segmento. Sem declaração, preservamos os demais
/// campos como anotações, sem adivinhar onde a música recomeça.
pub fn parse_segments(text: &str, nabc_lines: usize) -> Vec<Segment> {
    parse_fields(split_fields(text), nabc_lines)
}

/// Interpreta música de uma partitura, respeitando o número de linhas.
pub fn parse_staff_segments(text: &str, nabc_lines: usize, staff_lines: u8) -> Vec<Segment> {
    parse_staff_fields(split_fields(text), nabc_lines, staff_lines)
}

pub(crate) fn split_fields(text: &str) -> impl Iterator<Item = &str> {
    let mut escaped = false;
    text.split(move |ch| {
        if escaped {
            escaped = false;
            return false;
        }
        escaped = ch == '$';
        ch == '|'
    })
}

pub fn parse_fields<'a>(
    fields: impl IntoIterator<Item = &'a str>,
    nabc_lines: usize,
) -> Vec<Segment> {
    parse_staff_fields(fields, nabc_lines, 5)
}

pub fn parse_staff_fields<'a>(
    fields: impl IntoIterator<Item = &'a str>,
    nabc_lines: usize,
    staff_lines: u8,
) -> Vec<Segment> {
    let mut fields = fields.into_iter();
    let mut segments = Vec::new();
    let count = if nabc_lines == 0 {
        usize::MAX
    } else {
        nabc_lines
    };
    while let Some(notes) = fields.next() {
        let mut events = Vec::new();
        let mut rest = notes;
        while !rest.is_empty() {
            let (event, tail) = next_staff_event(rest, staff_lines);
            events.push(event);
            rest = tail;
        }
        let nabc = fields.by_ref().take(count).map(str::to_owned).collect();
        segments.push(Segment { events, nabc });
    }
    segments
}

fn unescaped(text: &str, delimiter: char) -> Option<usize> {
    let mut chars = text.char_indices();
    while let Some((i, ch)) = chars.next() {
        if ch == '$' {
            chars.next();
        } else if ch == delimiter {
            return Some(i);
        }
    }
    None
}

/// Interpreta a grafia de um segmento, sem os parênteses ou os campos NABC.
pub fn parse_events(mut text: &str) -> Vec<Event> {
    let mut events = Vec::new();
    while !text.is_empty() {
        let (event, rest) = next_event(text);
        events.push(event);
        text = rest;
    }
    events
}

/// Uma altura fora da pauta não é música executável. Mantém a grafia
/// integral (inclusive sufixos) para corrigir no código ou trocar a pauta.
pub(crate) fn next_staff_event(text: &str, staff_lines: u8) -> (Event, &str) {
    let (event, rest) = next_event(text);
    let position = match &event {
        Event::Note(note) => Some(note.position),
        Event::Accidental { position, .. } | Event::Custos(Custos::Manual(position)) => {
            Some(*position)
        }
        _ => None,
    };
    if position.is_some_and(|p| p.step(0, staff_lines).is_none())
        || matches!(&event, Event::Clef(clef) if !clef.valid_on_staff(staff_lines))
    {
        (Event::Opaque(text[..text.len() - rest.len()].into()), rest)
    } else {
        (event, rest)
    }
}

pub(crate) fn next_event(text: &str) -> (Event, &str) {
    // Estes delimitadores abrangem música. Interpretá-los como diretivas
    // entre colchetes esconderia as notas que estão dentro deles.
    for marker in ["@[", "[[", "]]", "]", "<nlba>", "</nlba>"] {
        if let Some(rest) = text.strip_prefix(marker) {
            return (Event::Directive(marker.into()), rest);
        }
    }
    if let Some((clef, rest)) = clef(text) {
        return if clef.valid_on_staff(5) {
            (Event::Clef(clef), rest)
        } else {
            (Event::Opaque(text[..text.len() - rest.len()].into()), rest)
        };
    }
    if let Some((event, rest)) = pitched_event(text) {
        return (event, rest);
    }

    let first = text.chars().next().unwrap();
    let rest = &text[first.len_utf8()..];
    match first {
        '[' => {
            let len = unescaped(rest, ']').map_or(text.len(), |i| i + 2);
            let (raw, tail) = text.split_at(len);
            let event = if raw == "[nocustos]" {
                Event::Custos(Custos::Suppressed)
            } else {
                Event::Directive(raw.into())
            };
            (event, tail)
        }
        'z' if rest.starts_with('0') => (Event::Custos(Custos::Automatic), &rest[1..]),
        'z' | 'Z' => {
            let (custos, tail) = match rest.as_bytes().first() {
                Some(b'+') => (Some(true), &rest[1..]),
                Some(b'-') => (Some(false), &rest[1..]),
                _ => (None, rest),
            };
            (
                Event::Break {
                    ragged: first == 'Z',
                    custos,
                },
                tail,
            )
        }
        ':' | ';' | ',' | '^' | '`' => division(first, rest),
        '!' | '/' | ' ' => {
            let (space, tail) = space(text);
            (Event::Space(space.into()), tail)
        }
        '%' => {
            let (comment, tail) = text.split_at(text.find(['\r', '\n']).unwrap_or(text.len()));
            (Event::Opaque(comment.into()), tail)
        }
        '$' => {
            let len = 1 + rest.chars().next().map_or(0, char::len_utf8);
            (Event::Opaque(text[..len].into()), &text[len..])
        }
        _ => (Event::Opaque(first.to_string()), rest),
    }
}

fn clef(text: &str) -> Option<(Clef, &str)> {
    let secondary = text.starts_with('@');
    let raw = text.strip_prefix('@').unwrap_or(text);
    let kind = match raw.as_bytes().first()? {
        b'c' => ClefKind::C,
        b'f' => ClefKind::F,
        _ => return None,
    };
    let flat = raw[1..].starts_with('b');
    let index = if flat { 2 } else { 1 };
    let digit = *raw.as_bytes().get(index)?;
    if !digit.is_ascii_digit() {
        return None;
    }
    Some((
        Clef {
            kind,
            line: digit - b'0',
            flat,
            secondary,
        },
        &raw[index + 1..],
    ))
}

fn pitched_event(text: &str) -> Option<(Event, &str)> {
    let (onset, raw) = match text.as_bytes()[0] {
        b'-' => (Onset::InitioDebilis, &text[1..]),
        b'@' => (Onset::Fused, &text[1..]),
        _ => (Onset::Normal, text),
    };
    let letter = raw.chars().next()?;
    let position = StaffPosition::from_letter(letter)?;
    let mut rest = &raw[1..];
    if onset == Onset::Normal && letter.is_ascii_lowercase() {
        if let Some(tail) = rest.strip_prefix('+') {
            return Some((Event::Custos(Custos::Manual(position)), tail));
        }
        if let Some((kind, tail)) = accidental(rest) {
            return Some((Event::Accidental { position, kind }, tail));
        }
    }
    let (mut shape, tail) = shape(rest);
    rest = tail;
    // Sem sufixo de forma, a maiúscula é um inclinatum. Com ele, vale o sufixo.
    let capital = letter.is_ascii_uppercase() && shape != Shape::Punctum;
    if letter.is_ascii_uppercase() && !capital {
        shape = Shape::Inclinatum;
    }
    let mut marks = Vec::new();
    if matches!(
        shape,
        Shape::Inclinatum | Shape::Oriscus | Shape::OriscusScapus
    ) && let Some(digit @ b'0'..=b'2') = rest.bytes().next()
    {
        marks.push(Mark::Orientation(digit - b'0'));
        rest = &rest[1..];
    }
    while let Some((mark, tail)) = mark(rest) {
        marks.push(mark);
        rest = tail;
    }
    Some((
        Event::Note(Note {
            position,
            shape,
            capital,
            onset,
            marks,
        }),
        rest,
    ))
}

fn accidental(text: &str) -> Option<(Accidental, &str)> {
    use Accidental::*;
    let (kind, len) = match text.as_bytes() {
        [b'x', b'?', ..] => (ParenthesizedFlat, 2),
        [b'y', b'?', ..] => (ParenthesizedNatural, 2),
        [b'#', b'?', ..] => (ParenthesizedSharp, 2),
        [b'#', b'#', ..] => (ConditionalSharp, 2),
        [b'x', ..] => (Flat, 1),
        [b'y', ..] => (Natural, 1),
        [b'#', ..] => (Sharp, 1),
        [b'X', ..] => (ConditionalFlat, 1),
        [b'Y', ..] => (ConditionalNatural, 1),
        _ => return None,
    };
    Some((kind, &text[len..]))
}

fn shape(text: &str) -> (Shape, &str) {
    for (suffix, shape) in [
        ("vvv", Shape::Trivirga),
        ("vv", Shape::Bivirga),
        ("sss", Shape::Tristropha),
        ("ss", Shape::Distropha),
    ] {
        if let Some(rest) = text.strip_prefix(suffix) {
            return (shape, rest);
        }
    }
    let shape = match text.as_bytes().first() {
        Some(b'v') => Shape::Virga,
        Some(b'V') => Shape::ReversedVirga,
        Some(b's') => Shape::Stropha,
        Some(b'o') => Shape::Oriscus,
        Some(b'O') => Shape::OriscusScapus,
        Some(b'w') => Shape::Quilisma,
        Some(b'q') => Shape::Quadratum,
        Some(b'W') => Shape::QuilismaQuadratum,
        Some(b'=') => Shape::Linea,
        Some(b'R') => Shape::LineaPunctum,
        _ => return (Shape::Punctum, text),
    };
    (shape, &text[1..])
}

fn mark(text: &str) -> Option<(Mark, &str)> {
    // Uma letra significativa não interrompe o glifo nem esconde o ~ seguinte.
    if let Some(rest) = text.strip_prefix("[cs:") {
        let end = unescaped(rest, ']')?;
        return Some((Mark::ChoralSign(rest[..end].into()), &rest[end + 1..]));
    }
    if let Some(rest) = text.strip_prefix("[cn:") {
        let end = unescaped(rest, ']')?;
        return Some((Mark::NabcChoralSign(rest[..end].into()), &rest[end + 1..]));
    }
    let first = text.bytes().next()?;
    let (mark, len) = match first {
        b'.' | b'\'' => {
            let (placement, len) = match text.as_bytes().get(1) {
                Some(b'0') => (Placement::Below, 2),
                Some(b'1') => (Placement::Above, 2),
                _ => (Placement::Auto, 1),
            };
            let mark = if first == b'.' {
                Mark::Mora(placement)
            } else {
                Mark::VerticalEpisema(placement)
            };
            (mark, len)
        }
        b'_' => {
            let len = 1 + text[1..]
                .bytes()
                .take_while(|c| matches!(c, b'0'..=b'5'))
                .count();
            (Mark::HorizontalEpisema(text[1..len].into()), len)
        }
        b'r' => match text.as_bytes().get(1) {
            Some(n @ b'0'..=b'8') => (Mark::Special(n - b'0'), 2),
            _ => (Mark::Cavum, 1),
        },
        b'~' => (Mark::Deminutus, 1),
        b'<' if text.starts_with("<nlba>") || text.starts_with("</nlba>") => return None,
        b'<' => (Mark::AuctusAscending, 1),
        b'>' => (Mark::AuctusDescending, 1),
        _ => return None,
    };
    Some((mark, &text[len..]))
}

fn division(first: char, rest: &str) -> (Event, &str) {
    let (bar, tail) = match first {
        ':' if rest.starts_with(':') => (Division::Finalis, &rest[1..]),
        ':' if rest.starts_with('?') => (Division::DottedMaior, &rest[1..]),
        ':' => (Division::Maior, rest),
        ';' if matches!(rest.as_bytes().first(), Some(b'1'..=b'8')) => {
            (Division::Dominican(rest.as_bytes()[0] - b'0'), &rest[1..])
        }
        ';' => (Division::Minor, rest),
        ',' if rest.starts_with('?') => (Division::ParenthesizedMinima, &rest[1..]),
        ',' => (Division::Minima, rest),
        '^' => (Division::Minimis, rest),
        _ => (Division::Virgula, rest),
    };
    (Event::Division(bar), tail)
}

fn space(text: &str) -> (&str, &str) {
    let raw = text.strip_prefix('!').unwrap_or(text);
    let prefix = text.len() - raw.len();
    let len = if raw.starts_with("/[") {
        raw.find(']').map_or(1, |i| i + 1)
    } else if raw.starts_with("//") || raw.starts_with("/0") || raw.starts_with("/!") {
        2
    } else if raw.starts_with(['/', ' ']) {
        1
    } else {
        0
    };
    text.split_at(prefix + len)
}
