//! Agrupamento lógico da notação quadrada, antes de escolher uma fonte.
//! Referência: Gregorio 6.2.0, gabc-glyphs-determination.c.
use super::{Event, Liquescence, Note, Onset, Orientation, Shape};
use std::cmp::Ordering::{Equal, Greater, Less};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlyphKind {
    Punctum,
    Podatus,
    Flexa,
    PesQuadratum,
    PesAscendensOriscus,
    PesDescendensOriscus,
    Salicus,
    SalicusFlexus,
    Ancus,
    TorculusLiquescens,
    Scandicus,
    Torculus,
    TorculusResupinus,
    TorculusResupinusFlexus,
    Porrectus,
    PorrectusFlexus,
    Virga,
    VirgaReversa,
    Bivirga,
    Trivirga,
    Stropha,
    Distropha,
    Tristropha,
    PunctumInclinatum,
    InclinataAscending,
    InclinataDescending,
    InclinataMixed,
    Alteration,
    Space,
}

/// Os eventos são uma fatia da partitura. Uma abreviação como gvv continua
/// sendo um único evento editável, mesmo quando a fonte usa duas figuras.
#[derive(Debug, PartialEq, Eq)]
pub struct Glyph<'a> {
    pub kind: GlyphKind,
    /// O início de uma fusão automática pode não ter um @ escrito.
    pub onset: Onset,
    pub tail: Option<Liquescence>,
    pub orientation: Option<Orientation>,
    pub events: &'a [Event],
}

impl<'a> Glyph<'a> {
    pub fn notes(&self) -> impl Iterator<Item = &'a Note> {
        self.events.iter().filter_map(Event::note)
    }

    pub(super) fn new(kind: GlyphKind, events: &'a [Event]) -> Self {
        let onset = events
            .first()
            .and_then(Event::note)
            .map_or(Onset::Normal, |n| n.onset);
        let tail = events
            .last()
            .and_then(Event::note)
            .and_then(Note::liquescence);
        let orientation = events
            .iter()
            .filter_map(Event::note)
            .find_map(Note::orientation);
        Self {
            kind,
            events,
            onset,
            tail,
            orientation,
        }
    }

    /// Algumas formas fecham no instante em que recebem sua última nota.
    /// Outras só terminam quando a nota seguinte inicia um novo glifo.
    pub(super) fn can_continue(&self) -> bool {
        use GlyphKind::*;
        self.tail.is_none()
            && matches!(
                self.kind,
                Punctum
                    | Podatus
                    | Flexa
                    | Torculus
                    | Porrectus
                    | TorculusResupinus
                    | Virga
                    | Bivirga
                    | Stropha
                    | Distropha
                    | PesAscendensOriscus
                    | PesDescendensOriscus
                    | Salicus
            )
    }

    pub(super) fn read(events: &'a [Event], previous_open: bool) -> Option<Self> {
        use GlyphKind::*;
        let mut kind = match events.first()? {
            Event::Space(space) if matches!(space.as_str(), "!" | "/0" | "/!") => Space,
            Event::Accidental { .. } => Alteration,
            Event::Note(note) => match note.shape {
                Shape::Virga => Virga,
                Shape::ReversedVirga => VirgaReversa,
                Shape::Bivirga => Bivirga,
                Shape::Trivirga => Trivirga,
                Shape::Stropha => Stropha,
                Shape::Distropha => Distropha,
                Shape::Tristropha => Tristropha,
                Shape::Inclinatum => PunctumInclinatum,
                _ => Punctum,
            },
            _ => return None,
        };
        let mut len = 1;
        if let Event::Note(first) = &events[0] {
            let mut previous = first;
            let mut forced = first.orientation();
            while let Some(Event::Note(next)) = events.get(len) {
                if next.shape == Shape::Inclinatum
                    && let Some(direction) = next.orientation()
                {
                    if forced.is_some_and(|orientation| orientation != direction) {
                        break;
                    }
                    forced = Some(direction);
                }
                // Em DET_END_OF_PREVIOUS, o Gregorio inicia os inclinata
                // diminutos consecutivos sem atualizar a altura anterior.
                let starts_diminished_pair = previous_open
                    && len == 1
                    && first.shape == Shape::Inclinatum
                    && first.liquescence().is_some()
                    && next.shape == Shape::Inclinatum
                    && next.liquescence() == Some(Liquescence::Deminutus);
                let combined = if starts_diminished_pair {
                    Some(InclinataAscending)
                } else {
                    kind.extend(first, previous, next, len)
                };
                let Some(combined) = combined else {
                    break;
                };
                kind = combined;
                previous = next;
                len += 1;
            }
        }
        Some(Self::new(kind, &events[..len]))
    }
}

impl GlyphKind {
    /// Cada transição consome uma nota. Sem transição, a nota inicia outro glifo.
    fn extend(self, first: &Note, previous: &Note, next: &Note, len: usize) -> Option<Self> {
        use GlyphKind::*;
        const MAX_INTERVAL: u8 = 5;
        if previous.position.index().abs_diff(next.position.index()) > MAX_INTERVAL
            || next.onset != Onset::Normal
        {
            return None;
        }
        let diminished = next.liquescence() == Some(Liquescence::Deminutus);
        let continues_inclinata =
            previous.shape == Shape::Inclinatum && next.shape == Shape::Inclinatum && diminished;
        if previous.liquescence().is_some() && !continues_inclinata {
            return None;
        }

        let direction = next.position.cmp(&previous.position);
        if next.shape == Shape::Inclinatum {
            return match (self, direction) {
                (_, Equal) => None,
                (PunctumInclinatum, Greater) => Some(InclinataAscending),
                (PunctumInclinatum, Less) => Some(InclinataDescending),
                (InclinataAscending, Greater) | (InclinataDescending, Less) if len < 5 => {
                    Some(self)
                }
                (InclinataAscending | InclinataDescending | InclinataMixed, _) => {
                    Some(InclinataMixed)
                }
                _ => None,
            };
        }
        if direction == Equal {
            return match (self, next.shape) {
                (Virga, Shape::Virga) => Some(Bivirga),
                (Bivirga, Shape::Virga) | (Virga, Shape::Bivirga) => Some(Trivirga),
                (Stropha, Shape::Stropha) => Some(Distropha),
                (Distropha, Shape::Stropha) | (Stropha, Shape::Distropha) => Some(Tristropha),
                _ => None,
            };
        }
        if next.shape == Shape::OriscusScapus && self == Punctum && direction == Greater {
            return Some(if next.orientation() == Some(Orientation::Descending) {
                PesDescendensOriscus
            } else {
                PesAscendensOriscus
            });
        }
        if next.shape != Shape::Punctum {
            return None;
        }
        let up = direction == Greater;
        let plain = first.shape == Shape::Punctum && first.onset != Onset::InitioDebilis;
        Some(match (self, up) {
            (Punctum, _) if matches!(first.shape, Shape::Linea | Shape::LineaPunctum) => {
                return None;
            }
            (Punctum, true)
                if matches!(first.shape, Shape::Quadratum | Shape::QuilismaQuadratum) =>
            {
                PesQuadratum
            }
            (Punctum, true) => Podatus,
            (Punctum, false) if first.shape == Shape::QuilismaQuadratum => return None,
            (Punctum, false) => Flexa,
            (PesAscendensOriscus | PesDescendensOriscus, true) => Salicus,
            (Salicus, false) => SalicusFlexus,
            (Flexa, false) if diminished => Ancus,
            (Torculus, false) if diminished => TorculusLiquescens,
            (Podatus, true) if plain => Scandicus,
            (Podatus, false) => Torculus,
            (Flexa, true) if plain => Porrectus,
            (Porrectus, false) => PorrectusFlexus,
            (Torculus, true) => TorculusResupinus,
            (TorculusResupinus, false) => TorculusResupinusFlexus,
            _ => return None,
        })
    }
}
