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
        resolve_inclinata(&mut groups);
        groups
    }
}

impl Segment {
    /// Para trechos isolados, a última nota é o fim do contexto disponível.
    pub fn elements(&self) -> Vec<Element<'_>> {
        let mut groups = [self.group_events()];
        resolve_oriscus(groups.iter_mut().flatten().rev());
        resolve_inclinata(&mut groups);
        let [elements] = groups;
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

/// Sequência de inclinata que ainda espera a orientação automática.
struct Inclinata {
    orientation: Option<Orientation>,
    /// Subidas menos descidas, incluindo a chegada e a saída da sequência.
    running: i32,
    count: usize,
    unison: bool,
    /// Elemento e glifo de cada figura pendente na sílaba atual.
    pending: Vec<(usize, usize)>,
}

impl Inclinata {
    fn finish(&mut self, elements: &mut [Element<'_>]) {
        if !self.pending.is_empty() {
            let alone = self.count > 1 || self.count == 1 && self.running == 0;
            let orientation = *self.orientation.get_or_insert(if self.unison && alone {
                Orientation::Upright
            } else if self.running > 0 {
                Orientation::Ascending
            } else {
                Orientation::Descending
            });
            for (element, glyph) in self.pending.drain(..) {
                if let Element::Musical(glyphs) = &mut elements[element] {
                    glyphs[glyph].orientation.get_or_insert(orientation);
                }
            }
        }
        self.unison = true;
    }
}

/// Um inclinatum isolado ou em uníssono fica reto. Os demais seguem o movimento
/// da sequência e das notas vizinhas, conforme gabc-score-determination.c.
fn resolve_inclinata(groups: &mut [Vec<Element<'_>>]) {
    let mut state = Inclinata {
        orientation: None,
        running: 0,
        count: 0,
        unison: true,
        pending: vec![],
    };
    // Sílaba e altura da nota anterior.
    let mut previous: Option<(usize, StaffPosition)> = None;
    for (syllable, elements) in groups.iter_mut().enumerate() {
        for e in 0..elements.len() {
            let Element::Musical(glyphs) = &elements[e] else {
                continue;
            };
            let notes: Vec<_> = glyphs
                .iter()
                .enumerate()
                .flat_map(|(g, glyph)| glyph.notes().map(move |note| (g, note)))
                .collect();
            for (g, note) in notes {
                let near = previous.is_some_and(|(s, _)| s == syllable);
                let direction =
                    previous.map_or(0, |(_, position)| (note.position.cmp(&position)) as i32);
                let inclinatum = note.shape == Shape::Inclinatum;
                let fixed = note
                    .liquescence()
                    .map(|_| Orientation::Descending)
                    .or(note.orientation());
                if inclinatum && fixed.is_none() {
                    if state.orientation.is_none() && (near || !state.pending.is_empty()) {
                        state.running += direction;
                        if direction != 0 && state.count > 0 {
                            state.unison = false;
                        }
                    }
                    state.pending.push((e, g));
                    if state.orientation.is_some() {
                        state.finish(elements);
                    }
                    state.count += 1;
                } else {
                    if inclinatum {
                        state.orientation = fixed;
                        state.unison &= note.liquescence().is_none();
                    } else if !state.pending.is_empty() && (near || direction < 0) {
                        state.running += direction;
                    }
                    state.finish(elements);
                    if inclinatum {
                        state.count += 1;
                    } else {
                        state.running = 0;
                        state.count = 0;
                        state.orientation = None;
                    }
                }
                previous = Some((syllable, note.position));
            }
        }
        state.finish(elements);
        state.count = 0;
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
