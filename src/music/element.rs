//! Fronteiras entre elementos, conforme gabc-elements-determination.c.
//! O espaço de corte continua no documento mesmo quando já separa dois elementos.
use super::{
    Event, Glyph, GlyphKind, Mark, Onset, Orientation, Score, Segment, Shape, StaffPosition, fusion,
};

#[derive(Debug, PartialEq, Eq)]
pub enum Element<'a> {
    Musical(Vec<Glyph<'a>>),
    Event(&'a Event),
}

impl Score {
    /// Uma entrada por grupo, inclusive quando não há música. A orientação
    /// automática do oriscus pode depender da nota de outra sílaba.
    pub fn engraving(&self) -> Vec<Vec<Element<'_>>> {
        let mut groups: Vec<Vec<_>> = self
            .groups
            .iter()
            .map(|group| {
                group
                    .segments
                    .iter()
                    .flat_map(Segment::group_events)
                    .collect()
            })
            .collect();
        resolve_oriscus(groups.iter_mut().flatten().rev());
        groups
    }
}

impl Segment {
    /// Para trechos isolados, a última nota é o fim do contexto disponível.
    pub fn elements(&self) -> Vec<Element<'_>> {
        let mut elements = self.group_events();
        resolve_oriscus(elements.iter_mut().rev());
        elements
    }

    fn group_events(&self) -> Vec<Element<'_>> {
        let mut result = Vec::new();
        let mut rest = self.events.as_slice();
        let mut automatic = false;
        let mut continued = false;
        while let Some((event, tail)) = rest.split_first() {
            if automatic {
                let run = fusion::run(rest);
                if !run.is_empty() {
                    for glyph in fusion::split(run, continued) {
                        push_glyph(&mut result, glyph);
                    }
                    continued = true;
                    rest = &rest[run.len()..];
                    continue;
                }
            }
            let previous_open = matches!(result.last(), Some(Element::Musical(music))
                if music.last().is_some_and(Glyph::can_continue));
            if let Some(glyph) = Glyph::read(rest, previous_open) {
                rest = &rest[glyph.events.len()..];
                push_glyph(&mut result, glyph);
            } else {
                if let Event::Directive(marker) = event {
                    match marker.as_str() {
                        "@[" => {
                            automatic = true;
                            continued = false;
                        }
                        "]" => automatic = false,
                        _ => (),
                    }
                }
                result.push(Element::Event(event));
                rest = tail;
            }
        }
        result
    }
}

fn push_glyph<'a>(elements: &mut Vec<Element<'a>>, glyph: Glyph<'a>) {
    if let Some(Element::Musical(music)) = elements.last_mut()
        && music
            .last()
            .is_some_and(|previous| same_element(previous, &glyph))
    {
        music.push(glyph);
    } else {
        elements.push(Element::Musical(vec![glyph]));
    }
}

/// Percorrer de trás para a frente evita procurar a próxima altura distinta
/// para cada nota de uma sequência em uníssono.
fn resolve_oriscus<'a, 'b: 'a>(reversed: impl Iterator<Item = &'a mut Element<'b>>) {
    let mut next: Option<StaffPosition> = None;
    let mut direction = Orientation::Descending;
    for element in reversed {
        let Element::Musical(glyphs) = element else {
            continue;
        };
        for glyph in glyphs.iter_mut().rev() {
            for note in glyph.events.iter().rev().filter_map(Event::note) {
                if let Some(position) = next
                    && position != note.position
                {
                    direction = if position > note.position {
                        Orientation::Ascending
                    } else {
                        Orientation::Descending
                    };
                }
                if matches!(note.shape, Shape::Oriscus | Shape::OriscusScapus) {
                    let orientation = note.orientation().unwrap_or(direction);
                    glyph.orientation = Some(orientation);
                    if glyph.kind == GlyphKind::PesAscendensOriscus
                        && orientation == Orientation::Descending
                    {
                        glyph.kind = GlyphKind::PesDescendensOriscus;
                    }
                }
                next = Some(note.position);
            }
        }
    }
}

fn single(kind: GlyphKind) -> bool {
    use GlyphKind::*;
    matches!(
        kind,
        Punctum | Virga | VirgaReversa | Bivirga | Trivirga | Stropha | Distropha | Tristropha
    )
}

fn same_element(previous: &Glyph<'_>, next: &Glyph<'_>) -> bool {
    use GlyphKind::*;
    if previous.kind == Space || next.kind == Space {
        return true;
    }
    let Some(right) = next.notes().next() else {
        return false;
    };
    if next.onset == Onset::Fused || previous.kind == Alteration {
        return true;
    }
    let Some(left) = previous.events.last().and_then(Event::note) else {
        return false;
    };
    if left.marks.iter().any(|m| matches!(m, Mark::Mora(_))) {
        return false;
    }
    match next.kind {
        InclinataDescending | Stropha => return true,
        InclinataAscending | PunctumInclinatum => return false,
        _ => {}
    }
    if previous.tail.is_some() {
        return false;
    }
    let distance = left.position.index().abs_diff(right.position.index());
    match previous.kind {
        InclinataAscending | PunctumInclinatum => true,
        InclinataDescending => single(next.kind) && distance <= 1,
        Podatus => next.kind == Virga && right.position >= left.position,
        kind => single(kind) && distance == 0,
    }
}
