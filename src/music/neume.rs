use super::{Event, Note, Segment, Shape};

/// Classificação inicial de sequências simples. Não decide a gravura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NeumeKind {
    Punctum,
    Pes,
    Clivis,
    Torculus,
    Porrectus,
    Scandicus,
    Climacus,
    Other,
}

#[derive(Debug)]
pub struct Neume<'a> {
    pub kind: NeumeKind,
    events: &'a [Event],
}

impl Neume<'_> {
    pub fn notes(&self) -> impl Iterator<Item = &Note> {
        self.events.iter().filter_map(Event::note)
    }
}

impl Segment {
    /// A classificação é derivada, portanto muda junto com as posições editadas.
    pub fn neumes(&self) -> impl Iterator<Item = Neume<'_>> {
        self.events
            .split(|event| !matches!(event, Event::Note(_)))
            .filter(|events| !events.is_empty())
            .map(|events| Neume {
                kind: classify(events),
                events,
            })
    }
}

fn classify(events: &[Event]) -> NeumeKind {
    use Event::Note;
    use NeumeKind::*;
    if let [Note(a), Note(b), Note(c)] = events
        && a.shape == Shape::Virga
        && b.shape == Shape::Inclinatum
        && c.shape == Shape::Inclinatum
        && a.position > b.position
        && b.position > c.position
    {
        return Climacus;
    }
    if !events
        .iter()
        .all(|event| matches!(event, Note(n) if n.shape == Shape::Punctum))
    {
        return Other;
    }
    match events {
        [Note(_)] => Punctum,
        [Note(a), Note(b)] if a.position < b.position => Pes,
        [Note(a), Note(b)] if a.position > b.position => Clivis,
        [Note(a), Note(b), Note(c)] => {
            use std::cmp::Ordering::*;
            match (a.position.cmp(&b.position), b.position.cmp(&c.position)) {
                (Less, Greater) => Torculus,
                (Greater, Less) => Porrectus,
                (Less, Less) => Scandicus,
                _ => Other,
            }
        }
        _ => Other,
    }
}
