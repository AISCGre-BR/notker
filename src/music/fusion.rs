//! Os colchetes de @[...] pedem fusão automática. O texto de origem
//! permanece intacto mesmo quando um único trecho gera vários glifos.
use super::{Event, Glyph, GlyphKind, Note, Onset, Shape};

/// Seleciona a sequência que pode ser ligada de uma só vez. Uma forma
/// especial pode abrir a sequência e uma liquescência pode encerrá-la.
pub(super) fn run(events: &[Event]) -> &[Event] {
    let Some(Event::Note(first)) = events.first() else {
        return &[];
    };
    if !matches!(
        first.shape,
        Shape::Punctum
            | Shape::Oriscus
            | Shape::OriscusScapus
            | Shape::Quilisma
            | Shape::Quadratum
            | Shape::QuilismaQuadratum
            | Shape::Virga
    ) {
        return &[];
    }
    let mut len = 1;
    let mut previous = first;
    while let Some(Event::Note(note)) = events.get(len) {
        if previous.liquescence().is_some()
            || note.onset != Onset::Normal
            || note.shape != Shape::Punctum
        {
            break;
        }
        previous = note;
        len += 1;
    }
    &events[..len]
}

/// Uma descida seguida de subida pode formar uma flexa interna ou
/// um porrectus no fim. Duas notas finais distintas formam pes ou flexa.
fn part(events: &[Event], falling: bool) -> (GlyphKind, usize) {
    use GlyphKind::*;
    match events {
        [Event::Note(a), Event::Note(b)] if a.position < b.position => (Podatus, 2),
        [Event::Note(a), Event::Note(b)] if a.position > b.position => (Flexa, 2),
        [Event::Note(a), Event::Note(b), Event::Note(c), ..]
            if !falling && a.position > b.position && b.position < c.position =>
        {
            if events.len() == 3 {
                (Porrectus, 3)
            } else {
                (Flexa, 2)
            }
        }
        [
            Event::Note(Note {
                shape: Shape::Virga,
                ..
            }),
            ..,
        ] => (Virga, 1),
        _ => (Punctum, 1),
    }
}

pub(super) fn split(mut events: &[Event], mut continued: bool) -> Vec<Glyph<'_>> {
    let multiple = events.len() > 1;
    let mut result = Vec::new();
    let mut falling = false;
    while !events.is_empty() {
        let (kind, len) = part(events, falling);
        let (head, rest) = events.split_at(len);
        let mut glyph = Glyph::new(kind, head);
        if continued && glyph.onset == Onset::Normal {
            glyph.onset = Onset::Fused;
        }
        // Após um uníssono final, o Gregorio conserva a marca na nota,
        // mas não a propaga ao último punctum da fusão.
        if multiple && events.len() == 1 {
            glyph.tail = None;
        }
        result.push(glyph);
        falling = matches!((head.last(), rest.first()),
            (Some(Event::Note(a)), Some(Event::Note(b))) if a.position > b.position);
        continued = true;
        events = rest;
    }
    result
}
