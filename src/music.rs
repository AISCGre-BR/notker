//! Partitura editável compartilhada por GABC e GLY.
//! Os dados pertencem à partitura, sem empréstimos do arquivo de origem.

mod element;
mod event;
mod fusion;
mod glyph;
mod neume;
mod parser;

pub use element::Element;
pub use event::*;
pub use glyph::{Glyph, GlyphKind};
pub use neume::{Neume, NeumeKind};
pub(crate) use parser::{next_event, next_staff_event, split_fields};
pub use parser::{
    parse_events, parse_fields, parse_segments, parse_staff_fields, parse_staff_segments,
};

/// A linha registra a origem. O vínculo com a música é dado pelo objeto
/// que contém o comentário e independe da posição do objeto na página.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment {
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Document {
    pub comments: Vec<Comment>,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Header(Header),
    Markup { line: usize, text: String },
    Score(Score),
}

impl Document {
    pub fn scores(&self) -> impl Iterator<Item = &Score> {
        self.items.iter().filter_map(|item| match item {
            Item::Score(score) => Some(score),
            _ => None,
        })
    }

    pub fn scores_mut(&mut self) -> impl Iterator<Item = &mut Score> {
        self.items.iter_mut().filter_map(|item| match item {
            Item::Score(score) => Some(score),
            _ => None,
        })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Score {
    pub comments: Vec<Comment>,
    pub headers: Vec<Header>,
    pub groups: Vec<Group>,
    pub pending_lyrics: Vec<Syllable>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub line: usize,
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Syllable {
    pub line: usize,
    pub text: String,
    pub after: Boundary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Boundary {
    Continue,
    Word,
    Line,
}

/// Uma posição de alinhamento. Claves, barras e grupos vazios também ocupam posições.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub comments: Vec<Comment>,
    pub line: usize,
    pub before: Boundary,
    /// None indica ausência de letra. Some("") registra uma sílaba vazia explícita.
    pub lyric: Option<String>,
    pub segments: Vec<Segment>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Segment {
    pub events: Vec<Event>,
    /// Linhas adiastemáticas deste segmento, inclusive campos explicitamente vazios.
    pub nabc: Vec<String>,
}

impl Score {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .rev()
            .find(|h| h.name == name)
            .map(|h| h.value.as_str())
    }

    pub fn staff_lines(&self) -> u8 {
        self.header("staff-lines")
            .and_then(|s| s.parse().ok())
            .filter(|n| (2..=5).contains(n))
            .unwrap_or(4)
    }

    pub fn nabc_lines(&self) -> usize {
        self.header("nabc-lines")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0)
    }

    pub fn events(&self) -> impl Iterator<Item = &Event> {
        self.groups
            .iter()
            .flat_map(|group| &group.segments)
            .flat_map(|segment| &segment.events)
    }

    pub fn notes(&self) -> impl Iterator<Item = &Note> {
        self.events().filter_map(Event::note)
    }

    pub fn notes_mut(&mut self) -> impl Iterator<Item = &mut Note> {
        self.groups
            .iter_mut()
            .flat_map(|group| &mut group.segments)
            .flat_map(|segment| &mut segment.events)
            .filter_map(|event| match event {
                Event::Note(note) => Some(note),
                _ => None,
            })
    }

    /// A altura diatônica fica indeterminada até que apareça uma clave primária.
    pub fn notes_with_pitch(&self) -> impl Iterator<Item = (&Note, Option<PitchClass>)> {
        let mut clef = None;
        self.events().filter_map(move |event| match event {
            Event::Clef(key) if !key.secondary => {
                clef = Some(*key);
                None
            }
            Event::Note(note) => Some((note, clef.map(|key| key.pitch(note.position)))),
            _ => None,
        })
    }
}

impl Group {
    pub fn has_nabc(&self) -> bool {
        self.segments.iter().any(|segment| !segment.nabc.is_empty())
    }

    /// A grafia é calculada a partir dos eventos atuais, inclusive após edições.
    pub fn notation(&self) -> String {
        use std::fmt::Write;
        let mut text = String::new();
        for (index, segment) in self.segments.iter().enumerate() {
            if index > 0 {
                text.push('|');
            }
            for event in &segment.events {
                write!(text, "{event}").unwrap();
            }
            for field in &segment.nabc {
                text.push('|');
                text.push_str(field);
            }
        }
        text
    }
}
