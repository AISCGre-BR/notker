//! Distribuição da música e da letra em pautas, em unidades do viewBox.
use crate::greciliae::{
    LINE_GAP, NOTE_WIDTH, REPEAT_STEP, clef_width, compound, note_y, staff_index,
};
use crate::nabc::{self, Placement, Tradition};
use crate::signs::{
    Bracket, Brackets, Stroke, choral_sign, fixed_ledgers, nabc_choral, place_signs,
};
use crate::text::{self, Format, Run, annotation_text, annotations, plain_text, text_width};
use crate::{Column as Group, Engraving, NoteView, Page, Symbol};
use std::collections::HashSet;

pub const PAPER_WIDTH: f64 = 920.0;

pub struct Glyph<'a> {
    pub symbol: &'a Symbol,
    pub x: f64,
    pub y: f64,
    pub orientation: Option<&'a str>,
    /// Altura da nota anterior, quando uma haste une as duas.
    pub join: Option<f64>,
    /// Um cavum esvazia o glifo inteiro, como no Gregorio.
    pub hollow: bool,
    pub figure: Figure,
    pub custos: Option<f64>,
    pub strokes: Vec<Stroke>,
    pub dots: Vec<f64>,
    pub vertical: Option<f64>,
}

/// Um neuma composto usa um só caractere, desenhado com a primeira nota.
/// Quando há um ataque unido a ele, os dois ficam na altura da segunda nota.
pub enum Figure {
    Single,
    Compound {
        lead: Option<char>,
        sign: char,
        offset: f64,
        rise: f64,
    },
    Continued,
}

impl<'a> Glyph<'a> {
    fn new(symbol: &'a Symbol, x: f64, y: f64) -> Self {
        Self {
            symbol,
            x,
            y,
            orientation: None,
            join: None,
            hollow: false,
            figure: Figure::Single,
            custos: None,
            strokes: Vec::new(),
            dots: Vec::new(),
            vertical: None,
        }
    }

    fn note(&self) -> Option<&'a NoteView> {
        match self.symbol {
            Symbol::Note(note) => Some(note),
            _ => None,
        }
    }
}

pub struct Transcription<'a> {
    pub font: Tradition,
    pub source: &'a str,
    pub size: f64,
    pub x: f64,
    pub y: f64,
    pub run: nabc::Run,
}

/// Texto acima da pauta. A cor só vem quando ele tem uma própria.
pub struct Above {
    pub chord: bool,
    pub text: String,
    pub x: f64,
    pub size: f64,
    pub color: Option<String>,
}

pub struct Column<'a> {
    pub index: usize,
    pub runs: Vec<Transcription<'a>>,
    pub glyphs: Vec<Glyph<'a>>,
    pub x: f64,
    music_left: f64,
    music_right: f64,
    pub text_left: f64,
    text_right: f64,
    bar: bool,
    shrink: f64,
    pub hyphen: Option<f64>,
    pub lyric: String,
    pub size: f64,
    pub color: Option<String>,
    pub formatted: Option<Vec<Run>>,
    /// Tamanho em bytes da rubrica no início da letra.
    pub rubric: usize,
    /// Textos acima da pauta e onde começam, como no GregorioTeX.
    pub above: Vec<Above>,
    /// Onde termina o mais longo deles.
    above_right: f64,
    pub above_y: f64,
    pub translation: String,
    pub translation_size: f64,
    pub translation_color: Option<String>,
    pub translation_x: f64,
    pub translation_y: f64,
    joined: bool,
    clear: bool,
}

impl Column<'_> {
    fn right(&self) -> f64 {
        self.music_right.max(self.text_right)
    }
}

#[derive(Clone, Copy)]
pub struct Clef {
    pub key: char,
    pub line: u8,
    pub flat: bool,
}

impl Clef {
    pub fn from_symbol(symbol: &Symbol) -> Option<Self> {
        match *symbol {
            Symbol::Clef { key, line, flat } => Some(Self { key, line, flat }),
            _ => None,
        }
    }

    /// Posição do si bemol indicada pelo Gregorio, relativa à linha da clave.
    pub(crate) fn flat_offset(self) -> f64 {
        LINE_GAP * if self.key == 'c' { 0.5 } else if self.line <= 2 { -1.5 } else { 2.0 }
    }

    fn degree(self) -> i32 {
        2 * i32::from(self.line) - if self.key == 'f' { 4 } else { 1 }
    }
}

pub struct System<'a> {
    pub left: f64,
    pub right: f64,
    pub y: f64,
    pub arcs: Vec<Bracket>,
    pub lyric_y: f64,
    /// Altura ocupada abaixo da letra.
    pub below: f64,
    pub stretch: f64,
    pub clef: Clef,
    end_clef: Clef,
    pub columns: Vec<Column<'a>>,
    pub custos: Option<f64>,
    forced: Option<&'a Symbol>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Role {
    Title,
    Subtitle,
    Commentary,
}

pub struct Heading {
    pub role: Role,
    pub text: String,
    /// Linha de base, a partir da margem superior.
    pub y: f64,
    pub size: f64,
}

/// Título ao centro, parte litúrgica e ocasião abaixo dele e a referência à
/// direita. Cada linha encolhe se não couber na largura.
pub fn headings(page: &Page, style: &Engraving, width: f64) -> (Vec<Heading>, f64) {
    let mut lines: Vec<Heading> = Vec::new();
    if !style.title {
        return (lines, 0.0);
    }
    let header = |name: &str| {
        let found = page.headers.iter().rev().find(|(key, _)| key == name);
        found.map_or("", |(_, value)| value.as_str())
    };
    let subtitle = [page.office.as_str(), header("occasion")]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    // O nome provisório de uma peça nova não é um título.
    let title = if page.title == "Sem título" {
        String::new()
    } else {
        plain_text(&page.title)
    };
    let mut y = 0.0;
    for (role, text, nominal, lead) in [
        (Role::Title, title, 2.0, 1.0),
        (Role::Subtitle, subtitle, 1.2, 1.5),
        (Role::Commentary, header("commentary").into(), 1.0, 1.5),
    ] {
        if text.is_empty() {
            continue;
        }
        let (font, scale) = match role {
            Role::Title => (style.title_font, style.title_size),
            Role::Subtitle => (style.subtitle_font, style.subtitle_size),
            Role::Commentary => (style.commentary_font, style.commentary_size),
        };
        let unit = LINE_GAP * scale / 100.0;
        let size = (unit * nominal).min(width / text_width(&text, 1.0, font).max(1.0));
        y += size * if lines.is_empty() { 1.0 } else { lead };
        lines.push(Heading {
            role,
            text,
            y,
            size,
        });
    }
    let height = if lines.is_empty() { 0.0 } else { y + LINE_GAP };
    (lines, height)
}

pub struct Layout<'a> {
    pub systems: Vec<System<'a>>,
    pub initial: String,
    pub initial_size: f64,
    pub initial_x: f64,
    pub initial_y: f64,
    pub headings: Vec<Heading>,
    pub mode_size: f64,
    pub mode: String,
    pub mode_y: f64,
    pub margin: f64,
    pub width: f64,
    pub height: f64,
    pub bottom: f64,
    pub text_size: f64,
    /// Um milímetro do papel A4, em unidades do viewBox.
    pub mm: f64,
}

fn space_width(sign: &str, space: f64) -> f64 {
    let raw = sign.strip_prefix('!').unwrap_or(sign);
    match raw {
        "" => return 0.0,
        "/0" | "/!" => return space / 2.0,
        "//" => return space * 2.0,
        _ => (),
    }
    let factor = raw
        .strip_prefix("/[")
        .and_then(|r| r.strip_suffix(']'))
        .filter(|r| {
            r.bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'-'))
        })
        .and_then(|r| r.parse::<f64>().ok());
    // Mantenha a métrica histórica dos espaços simples; o fator usa o espaço grande.
    factor.map_or(space, |f| space * 3.0 * f.clamp(-10.0, 10.0))
}

struct Music<'a> {
    glyphs: Vec<Glyph<'a>>,
    left: f64,
    right: f64,
}

fn arrange_music<'a>(symbols: &'a [Symbol], lines: u8, style: &Engraving) -> Music<'a> {
    let space = LINE_GAP / 4.0 * style.neume_gap / 100.0;
    let mut glyphs: Vec<Glyph> = Vec::new();
    let mut cursor = 0.0;
    // Altura da última nota do mesmo elemento.
    let mut previous: Option<f64> = None;
    let mut orientation = None;
    let mut i = 0;
    while i < symbols.len() {
        let symbol = &symbols[i];
        i += 1;
        let mut width = NOTE_WIDTH;
        let mut y = 0.0;
        let mut air = 0.0;
        match symbol {
            Symbol::Break { .. } => continue,
            Symbol::Custos { suppressed, pitch }
                if *suppressed || pitch.is_none() && !style.custos =>
            {
                continue;
            }
            Symbol::Custos { .. } => (),
            Symbol::Clef { .. } if !style.clef => continue,
            Symbol::Clef { key, .. } => width = clef_width(*key) + LINE_GAP,
            Symbol::Space { sign } => {
                cursor += space_width(sign, space);
                previous = None;
                continue;
            }
            Symbol::Division { sign } => {
                if !matches!(sign.as_str(), "::" | "`" | ",?") {
                    width = LINE_GAP / 16.0;
                }
                // Dentro da sílaba, a barra precisa de respiro próprio dos dois
                // lados. Sozinha no grupo, o espaço vem de `advance`.
                air = LINE_GAP * style.bar_gap / 300.0;
                if !glyphs.is_empty() {
                    cursor += air;
                }
            }
            Symbol::Accidental { position, .. } => {
                y = note_y(*position, lines);
                width += space;
            }
            Symbol::Note(note) => {
                y = note_y(note.position, lines);
                if let Some(start) = &note.glyph {
                    let fused = start.onset == "Fused" && !start.new_element;
                    if !fused {
                        if previous.is_some() {
                            cursor += if start.new_element {
                                space
                            } else {
                                space * 3.0 / 4.0
                            };
                        }
                        previous = None;
                    }
                    orientation = start.orientation.as_deref();
                    let end = (i - 1 + start.count).min(symbols.len());
                    if start.count > 1
                        && let Some((notes, advance)) = place_compound(&symbols[i - 1..end], lines)
                    {
                        let first = glyphs.len();
                        glyphs.extend(notes);
                        for glyph in &mut glyphs[first..] {
                            glyph.x += cursor;
                        }
                        glyphs[first].join = previous.map(|p| p - y).filter(|d| *d != 0.0);
                        let tail = &glyphs[glyphs.len() - 1];
                        previous = Some(tail.y);
                        let mora = tail.note().is_some_and(|n| n.mora > 0);
                        let mut width = advance + if mora { NOTE_WIDTH } else { 0.0 };
                        // Em g.h!iwj, a nota seguinte sobe o bastante para o ponto
                        // do pes ficar embaixo dela.
                        let next = match symbols.get(end..end + 2) {
                            Some([Symbol::Space { sign }, Symbol::Note(next)])
                                if start.kind == "Podatus" && sign == "!" =>
                            {
                                Some(note_y(next.position, lines))
                            }
                            _ => None,
                        };
                        // O ponto de uma nota interna também precisa caber.
                        for glyph in &glyphs[first..glyphs.len() - 1] {
                            let under = next.is_some_and(|y| y <= glyph.y - LINE_GAP);
                            if !under && glyph.note().is_some_and(|n| n.mora > 0) {
                                width = width.max(glyph.x - cursor + NOTE_WIDTH * 1.5);
                            }
                        }
                        cursor += width;
                        i = end;
                        continue;
                    }
                }
                if note.shape == "Inclinatum" {
                    width = LINE_GAP * 3.0 / 5.0;
                } else if note.linea || note.shape == "LineaPunctum" {
                    width = NOTE_WIDTH * 266.0 / 166.0;
                }
            }
        }
        let mut glyph = Glyph::new(symbol, cursor + width / 2.0, y);
        if air != 0.0 && symbols[i..].iter().any(|s| matches!(s, Symbol::Note(_))) {
            width += air;
        }
        let mut overlay = false;
        if let Symbol::Note(note) = symbol {
            glyph.orientation = orientation;
            if note.shape != "Inclinatum" {
                glyph.join = previous.map(|p| p - y).filter(|d| *d != 0.0);
            }
            width += REPEAT_STEP * (repetitions(&note.shape) - 1) as f64;
            if note.mora > 0 {
                width += NOTE_WIDTH;
            }
            overlay = note.overlay;
            previous = (!overlay).then_some(y);
        } else {
            previous = None;
        }
        glyphs.push(glyph);
        if !overlay {
            cursor += width;
        }
    }
    for i in 0..glyphs.len() {
        let Some(start) = glyphs[i].note().and_then(|n| n.glyph.as_ref()) else {
            continue;
        };
        let end = (i + start.count).min(glyphs.len());
        let whole = &mut glyphs[i..end];
        if whole.iter().any(|g| g.note().is_some_and(|n| n.cavum)) {
            whole.iter_mut().for_each(|g| g.hollow = true);
        }
    }
    // A primeira nota ancora o núcleo da sílaba. Pares usam o centro do glifo.
    let left = match glyphs.iter().position(|g| g.note().is_some()) {
        Some(first) => {
            let head = &glyphs[first];
            let pair = head
                .note()
                .and_then(|n| n.glyph.as_ref())
                .is_some_and(|g| g.count == 2);
            match glyphs.get(first + 1) {
                Some(second) if pair => (head.x + second.x) / 2.0,
                _ => head.x,
            }
        }
        None => cursor / 2.0,
    };
    for glyph in &mut glyphs {
        glyph.x -= left;
    }
    Music {
        glyphs,
        left,
        right: cursor - left,
    }
}

pub fn repetitions(shape: &str) -> usize {
    if shape.starts_with("Tri") {
        3
    } else if shape.starts_with("Bi") || shape.starts_with("Di") {
        2
    } else {
        1
    }
}

fn place_compound(symbols: &[Symbol], lines: u8) -> Option<(Vec<Glyph<'_>>, f64)> {
    let notes: Vec<&NoteView> = symbols
        .iter()
        .map(|s| match s {
            Symbol::Note(note) => Some(note),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let compound = compound(&notes)?;
    let glyphs = symbols
        .iter()
        .zip(&notes)
        .zip(&compound.centers)
        .enumerate()
        .map(|(i, ((symbol, note), center))| {
            let mut glyph = Glyph::new(symbol, *center, note_y(note.position, lines));
            glyph.figure = if i == 0 {
                Figure::Compound {
                    lead: compound.lead,
                    sign: compound.sign,
                    offset: *center,
                    rise: compound.lead.map_or(0.0, |_| {
                        note_y(notes[1].position, lines) - note_y(note.position, lines)
                    }),
                }
            } else {
                Figure::Continued
            };
            glyph
        })
        .collect();
    Some((glyphs, compound.width))
}

/// A posição vem das notas do segmento, mesmo quando várias transcrições
/// ocupam a mesma sílaba. Desloque o segmento inteiro se os sinais se tocam.
fn align_nabc<'a>(
    group: &'a Group,
    glyphs: &mut [Glyph],
    style: &Engraving,
    placement: Placement,
) -> (Vec<Transcription<'a>>, f64) {
    let mut runs = Vec::new();
    let mut extra = 0.0;
    if !group.nabc {
        return (runs, extra);
    }
    let size = LINE_GAP * style.nabc_size / 100.0;
    let mut ends = [f64::NEG_INFINITY; 2];
    let notes: Vec<usize> = (0..glyphs.len())
        .filter(|&i| glyphs[i].note().is_some())
        .collect();
    let mut offset = 0;
    for segment in &group.segments {
        let first = notes.get(offset).copied();
        let last = (offset + segment.count)
            .checked_sub(1)
            .and_then(|i| notes.get(i))
            .copied();
        let x = |i: Option<usize>| i.map(|i| glyphs[i].x);
        let center = match (x(first), x(last)) {
            (Some(a), Some(b)) if segment.count > 0 => (a + b) / 2.0,
            (a, b) => a.or(b).unwrap_or(0.0),
        };
        offset += segment.count;
        let mut shift: f64 = 0.0;
        let mut current = Vec::new();
        for (layer, source) in segment.fields.iter().take(2).enumerate() {
            let font = placement.first.for_layer(layer);
            let visible = [placement.above, placement.below].contains(&Some(font));
            if source.trim().is_empty() || !visible {
                continue;
            }
            let run = nabc::shape(source, font, size);
            let anchor = if font.aligns_body(style) {
                run.body_center
            } else {
                run.center
            };
            let x = center - anchor;
            shift = shift.max(ends[layer] + size * 0.15 - x - run.left);
            current.push((
                layer,
                Transcription {
                    font,
                    source,
                    size,
                    x,
                    y: 0.0,
                    run,
                },
            ));
        }
        if let Some(first) = first {
            for glyph in &mut glyphs[first..] {
                glyph.x += shift;
            }
            extra += shift;
        }
        for (layer, mut item) in current {
            item.x += shift;
            ends[layer] = item.x + item.run.right;
            runs.push(item);
        }
    }
    (runs, extra)
}

/// Reserva a altura de uma faixa de neumas antigos junto da borda informada.
fn band(columns: &mut [Column], font: Option<Tradition>, edge: f64, above: bool) -> f64 {
    let mut items: Vec<_> = columns
        .iter_mut()
        .flat_map(|c| &mut c.runs)
        .filter(|r| Some(r.font) == font)
        .collect();
    if items.is_empty() {
        return 0.0;
    }
    let top = items
        .iter()
        .map(|r| r.run.top)
        .fold(f64::INFINITY, f64::min);
    let bottom = items
        .iter()
        .map(|r| r.run.bottom)
        .fold(f64::NEG_INFINITY, f64::max);
    let gap = LINE_GAP * 0.35;
    let y = if above {
        edge - gap - bottom
    } else {
        edge + gap - top
    };
    for item in &mut items {
        item.y = y;
    }
    bottom - top + gap
}

fn rubric_length(lyric: &str) -> usize {
    let marks = lyric.len() - lyric.trim_start_matches(['*', '∗', '†']).len();
    if marks > 0 {
        marks
    } else if lyric.starts_with("Ps.") {
        3
    } else {
        0
    }
}

/// As duas faixas compartilham a âncora, mas só disputam espaço na própria faixa.
/// As colunas anteriores vêm da mais próxima para a mais distante.
fn advance<'c, 'a: 'c>(
    mut before: impl Iterator<Item = &'c Column<'a>> + Clone,
    col: &mut Column,
    style: &Engraving,
) {
    let anchor = before.clone().find(|c| !c.lyric.is_empty());
    let mut spoken = before.clone();
    let Some(prev) = before.next() else {
        return;
    };
    let word = LINE_GAP * style.word_gap / 100.0;
    let syllable = LINE_GAP * style.syllable_gap / 100.0;
    let spacing = if prev.bar || col.bar {
        LINE_GAP * style.bar_gap / 150.0
    } else if col.joined {
        syllable * 4.0 / 5.0
    } else {
        word
    };
    let notes = prev.x + prev.music_right + col.music_left;
    // Uma barra sem texto pode ficar sobre a letra anterior ou seguinte.
    // Divisões ou melismas sem texto não anulam o limite da última letra.
    let lyrics = match anchor {
        Some(anchor) if !col.lyric.is_empty() => anchor.x + anchor.text_right + col.text_left,
        _ => 0.0,
    };
    let blank = if col.joined { 0.0 } else { word * 3.0 / 5.0 };
    let cleared = if col.clear {
        prev.x + prev.music_right + col.text_left + spacing
    } else {
        0.0
    };
    // Só dois textos acima da pauta que se cobririam afastam as sílabas.
    let said = col.above.first().and_then(|first| {
        let said = spoken.find(|c| !c.above.is_empty())?;
        Some((
            said.x + said.above_right + word * 3.0 / 5.0 - first.x,
            said.shrink,
        ))
    });
    let (texts, said_shrink) = said.unwrap_or((0.0, prev.shrink));
    col.x = (notes + spacing)
        .max(lyrics + blank)
        .max(cleared)
        .max(texts);
    // A justificação pode ceder parte do branco, preservando os glifos e as letras.
    let tight = (notes + spacing * 5.0 / 6.0)
        .max(cleared)
        .max(texts + prev.shrink - said_shrink)
        .max(lyrics + blank * 4.0 / 5.0 + prev.shrink - anchor.map_or(prev.shrink, |a| a.shrink));
    col.shrink = prev.shrink + (col.x - tight).max(0.0);
}

struct Builder<'a, 's> {
    page: &'a Page,
    style: &'s Engraving,
    placement: Placement,
    margin: f64,
    right: f64,
    bottom: f64,
    mm: f64,
    text_size: f64,
    dash: f64,
    initial_lines: usize,
    initial_width: f64,
    initial_index: Option<usize>,
    y: f64,
    systems: Vec<System<'a>>,
    columns: Vec<Column<'a>>,
    brackets: Brackets,
    clef: Clef,
    start_clef: Clef,
}

impl<'a> Builder<'a, '_> {
    fn left(&self) -> f64 {
        let indented = self.systems.len() < self.initial_lines.max(1);
        self.margin + if indented { self.initial_width } else { 0.0 }
    }

    fn start(&self) -> f64 {
        let clef = self.start_clef;
        let mut key = 0.0;
        if self.style.clef {
            key = clef_width(clef.key) + if clef.flat { LINE_GAP } else { 0.0 };
        }
        self.left() + key + LINE_GAP * 3.0 / 4.0
    }

    fn text_width(&self, text: &str, factor: f64) -> f64 {
        text_width(text, self.text_size * factor, self.style.text_font)
    }

    fn column(
        &self,
        index: usize,
        symbols: &'a [Symbol],
        lyric: String,
        formatted: &[Run],
    ) -> Column<'a> {
        let group = &self.page.groups[index];
        let style = self.style;
        let Music {
            mut glyphs,
            left,
            right,
        } = arrange_music(symbols, self.page.lines, style);
        let (runs, extra) = align_nabc(group, &mut glyphs, style, self.placement);
        place_signs(&mut glyphs);
        let notes = annotations(&group.lyric);
        let inked = |source: &str, usual: f64| {
            let ink = text::ink(source).0;
            let size = ink.points.map(|p| p * 25.4 / 72.27 * self.mm);
            (size.unwrap_or(usual), ink.color)
        };
        let (size, color) = inked(&notes.lyric, self.text_size);
        let place = |source: &str, x: f64| {
            let usual = self.text_size * 0.85 * style.above_size / 100.0;
            let (size, color) = inked(source, usual);
            Above {
                chord: false,
                text: annotation_text(source),
                x,
                size,
                color,
            }
        };
        let mut above = Vec::new();
        let mut edge = f64::NEG_INFINITY;
        let mut annotate = |mut x: f64, chord: Option<&crate::ChordView>, source: &str| {
            // Indicações consecutivas no mesmo melisma compartilham a faixa.
            x = x.max(edge);
            if style.chords && let Some(chord) = chord {
                let size = self.text_size * 0.85 * style.chord_size / 100.0;
                above.push(Above {
                    chord: true,
                    text: chord.text.clone(),
                    x,
                    size,
                    color: Some(style.chord_color.clone()),
                });
                x += text_width(&chord.text, size, notker::chords::FONT) + size * 0.45;
                edge = x;
            }
            let rubric = chord.map_or(source, |c| &c.rubric);
            if !rubric.is_empty() {
                let a = place(rubric, x);
                edge = x + text_width(&a.text, a.size, style.above_font) + a.size * 0.45;
                above.push(a);
            }
        };
        annotate(-left, group.chord.as_ref(), &notes.above);
        for g in &glyphs {
            let Some(note) = g.note() else { continue };
            for text in note.extras.iter().filter_map(|e| notker::chords::directive_text(e)) {
                annotate(g.x - NOTE_WIDTH / 2.0, note.chord.as_ref(), text);
            }
        }
        let translation = annotation_text(&notes.translation);
        let (translation_size, translation_color) = inked(&notes.translation, self.text_size * 0.8);
        let half = text_width(&translation, translation_size, style.text_font) / 2.0;
        let mut music_left = left.max(half);
        let mut music_right = (right + extra).max(half);
        let mut reserve = |from: f64, to: f64| {
            music_left = music_left.max(-from);
            music_right = music_right.max(to);
        };
        for r in &runs {
            reserve(r.x + r.run.left, r.x + r.run.right);
        }
        for g in &glyphs {
            let Some(note) = g.note() else {
                continue;
            };
            let choral = choral_sign(note);
            if !choral.is_empty() {
                let half = self.text_width(choral, 0.65) / 2.0;
                reserve(g.x - half, g.x + half);
            }
            if let Some(run) = nabc_choral(note) {
                reserve(g.x + run.left, g.x + run.right);
            }
            for ledger in fixed_ledgers(note, self.mm, self.bottom, g.y) {
                reserve(g.x + ledger.x1, g.x + ledger.x2);
            }
        }
        let text_left = text::lyric_center(
            &lyric,
            text::ink(&notes.lyric).1,
            formatted,
            size,
            style.text_font,
            style.centering,
        );
        Column {
            index,
            runs,
            x: 0.0,
            music_left,
            music_right,
            text_left,
            text_right: if formatted.iter().any(|r| r.format.elision || r.tie.is_some()) {
                text::formatted_width(formatted, size, style.text_font)
            } else {
                text_width(&lyric, size, style.text_font)
            } - text_left,
            bar: matches!(
                glyphs[..],
                [Glyph {
                    symbol: Symbol::Division { .. },
                    ..
                }]
            ),
            shrink: 0.0,
            hyphen: None,
            rubric: rubric_length(&lyric),
            lyric,
            size,
            color,
            formatted: None,
            // Como no GregorioTeX, o texto acima da pauta não afasta as notas.
            above_right: above
                .iter()
                .map(|a| a.x + text_width(&a.text, a.size, if a.chord { notker::chords::FONT } else { style.above_font }))
                .fold(f64::NEG_INFINITY, f64::max),
            above,
            above_y: 0.0,
            translation,
            translation_size,
            translation_color,
            translation_x: 0.0,
            translation_y: 0.0,
            joined: group.joined,
            clear: group.lyric.contains("<clear>") || group.lyric.contains("<clear/>"),
            glyphs,
        }
    }

    /// Coluna de um grupo seguinte, medida só para decidir a quebra.
    fn lookahead(&self, index: usize) -> Column<'a> {
        let group = &self.page.groups[index];
        let runs = text::lyric_runs(&group.lyric, &mut Format::default());
        if runs.iter().any(|r| r.format.elision || r.tie.is_some()) {
            let lyric = runs.iter().map(|r| r.text.as_str()).collect();
            self.column(index, &group.symbols, lyric, &runs)
        } else {
            self.column(index, &group.symbols, plain_text(&group.lyric), &[])
        }
    }

    /// Uma clave no começo da pauta ocupa o lugar da clave repetida.
    fn take_clef(&mut self, symbols: &mut &'a [Symbol]) {
        if self.columns.is_empty()
            && let Some((first, rest)) = symbols.split_first()
            && let Some(clef) = Clef::from_symbol(first)
        {
            self.clef = clef;
            self.start_clef = clef;
            *symbols = rest;
        }
    }

    /// Espaço que precisa sobrar depois do grupo para ele ficar nesta pauta.
    fn reserve(&self, index: usize, col: &Column<'a>, protected: &HashSet<usize>) -> f64 {
        let groups = &self.page.groups;
        let next = groups.get(index + 1);
        let mut reserve = 0.0;
        if let Some(next) = next {
            let after = groups.get(index + 2);
            if next.joined {
                reserve = self.dash;
            }
            // Evite abrir uma frase com uma única sílaba no fim da pauta e
            // deixar a última sílaba da peça sozinha em outra.
            let last = match after {
                None => true,
                Some(after) => {
                    index + 3 == groups.len()
                        && matches!(after.symbols.first(), Some(Symbol::Division { .. }))
                }
            };
            let opens = self.columns.last().is_some_and(|prev| {
                prev.bar
                    && matches!(prev.glyphs[0].symbol, Symbol::Division { sign } if sign == "::")
            });
            if next.joined && (opens || last && !col.joined && !next.lyric.is_empty()) {
                let mut second = self.lookahead(index + 1);
                advance(std::iter::once(col), &mut second, self.style);
                reserve = second.x - col.x + second.right() - col.right();
            }
            // Uma divisão interna pode separar dois trechos da mesma sílaba.
            if matches!(next.symbols.first(), Some(Symbol::Division { .. })) {
                reserve = LINE_GAP * (self.style.bar_gap / 100.0 + 0.5);
                if let Some(after) = after
                    && next.joined
                    && after.joined
                    && after.lyric.is_empty()
                {
                    let tail = self.column(index + 2, &after.symbols, String::new(), &[]);
                    reserve += tail.music_left + tail.music_right;
                }
            }
        }
        reserve.max(self.protected_extent(index, col, protected))
    }

    /// Largura restante da área sem quebra que começa neste grupo.
    fn protected_extent(&self, index: usize, col: &Column<'a>, protected: &HashSet<usize>) -> f64 {
        let starts = protected.contains(&index)
            && !index.checked_sub(1).is_some_and(|i| protected.contains(&i));
        if !starts {
            return f64::NEG_INFINITY;
        }
        let mut future: Vec<Column> = Vec::new();
        for j in index + 1..self.page.groups.len() {
            if !protected.contains(&(j - 1)) {
                break;
            }
            let mut following = self.lookahead(j);
            let before = future.iter().rev().chain(std::iter::once(col));
            advance(before, &mut following, self.style);
            future.push(following);
        }
        future
            .last()
            .map_or(0.0, |tail| tail.x - col.x + tail.right() - col.right())
    }

    fn flush(&mut self, last: bool, continued: bool, forced: Option<&'a Symbol>) {
        let mut columns = std::mem::take(&mut self.columns);
        let Some(end) = columns.last() else {
            return;
        };
        let style = self.style;
        let (ragged, manual_custos) = match forced {
            Some(Symbol::Break { ragged, custos }) => (*ragged, *custos),
            _ => (false, None),
        };
        let has_custos = !last && manual_custos.unwrap_or(style.custos);
        let limit = self.right - if has_custos { LINE_GAP } else { 0.0 };
        // Uma sílaba longa pode avançar sob a barra final.
        let extent = |shrink: f64| {
            columns.iter().enumerate().fold(0.0, |edge: f64, (i, col)| {
                let hyphen = if continued && i + 1 == columns.len() {
                    self.dash
                } else {
                    0.0
                };
                edge.max(col.x - col.shrink * shrink + col.music_right.max(col.text_right + hyphen))
            })
        };
        let used = extent(0.0);
        let slack = limit - used;
        let justify = !ragged && (!last || style.last_line == "justify");
        let extra = if justify && columns.len() > 1 {
            slack.max(0.0) / (columns.len() - 1) as f64
        } else {
            0.0
        };
        // Só comprima se um grupo indivisível sozinho ultrapassar a largura disponível.
        let shrink = if end.shrink > 0.0 {
            ((-slack).max(0.0) / end.shrink).min(1.0)
        } else {
            0.0
        };
        let origin = self.start();
        // Uma capitular ou margem exagerada pode não deixar lugar para a música.
        let room = (limit - origin).max(LINE_GAP);
        let stretch = (room / (extent(shrink) - origin).max(1.0)).min(1.0);
        let (mut high, mut low) = (0.0f64, self.bottom);
        let reserve_flat = |clef: Clef, high: &mut f64, low: &mut f64| {
            if style.clef && clef.flat {
                let y = f64::from(i16::from(self.page.lines) - i16::from(clef.line)) * LINE_GAP
                    + clef.flat_offset();
                *high = high.min(y - LINE_GAP / 2.0);
                *low = low.max(y + LINE_GAP / 2.0);
            }
        };
        reserve_flat(self.start_clef, &mut high, &mut low);
        for (i, col) in columns.iter_mut().enumerate() {
            col.x = (col.x - origin + i as f64 * extra - col.shrink * shrink) * stretch + origin;
            for g in &col.glyphs {
                if let Some(clef) = Clef::from_symbol(g.symbol) {
                    reserve_flat(clef, &mut high, &mut low);
                }
                let Some(note) = g.note() else {
                    continue;
                };
                let choral = !choral_sign(note).is_empty();
                let choral_y = (g.y - LINE_GAP * 0.85).min(-LINE_GAP * 0.2);
                if choral {
                    high = high.min(choral_y - LINE_GAP * 0.6);
                }
                if let Some(run) = nabc_choral(note) {
                    let lift = if choral { LINE_GAP * 0.75 } else { 0.0 };
                    high = high.min(choral_y - lift - run.bottom + run.top);
                }
                for ledger in fixed_ledgers(note, self.mm, self.bottom, g.y) {
                    high = high.min(g.y + ledger.y - LINE_GAP / 4.0);
                    low = low.max(g.y + ledger.y + LINE_GAP / 4.0);
                }
                if note.special.is_some() {
                    high = high.min(g.y.min(0.0) - LINE_GAP * 1.3);
                }
                let above = if note.horizontal { 0.75 } else { 0.375 };
                let below = if note.vertical { 1.0 } else { 0.5 };
                high = high.min(g.y - LINE_GAP * above);
                low = low.max(g.y + LINE_GAP * below);
            }
        }
        self.place_hyphens(&mut columns, stretch, continued);
        // Na primeira pauta, reserve somente a altura acima da linha superior
        // usada pela clave ou pelas notas. Entre pautas, mantenha o ritmo vertical.
        let top_clef = style.clef && self.start_clef.line == self.page.lines;
        let rhythm = if !self.systems.is_empty() || top_clef {
            7.0
        } else {
            1.0
        };
        let mut clearance = (LINE_GAP * rhythm / 8.0).max(-high);
        let points: Vec<(&str, f64)> = columns
            .iter()
            .flat_map(|c| {
                c.glyphs.iter().filter_map(move |g| {
                    let code = g.note()?.bracket.as_deref()?;
                    Some((code, c.x + g.x * stretch))
                })
            })
            .collect();
        let arc_y = -(-high).max(LINE_GAP * 0.55);
        let arcs = self.brackets.place(&points, origin, self.right, arc_y);
        if !arcs.is_empty() {
            let accent = arcs.iter().any(|a| a.kind == "ocba");
            clearance += LINE_GAP * if accent { 1.5 } else { 0.9 };
        }
        let mut ascent = clearance + band(&mut columns, self.placement.above, -clearance, true);
        if columns.iter().any(|c| !c.above.is_empty()) {
            for col in &mut columns {
                col.above_y = -ascent - self.text_size * 0.3;
            }
            self.fit_above(&mut columns, stretch);
            let sizes = columns.iter().flat_map(|c| &c.above).map(|a| a.size);
            ascent += sizes.fold(0.0, f64::max) * 1.2 / 0.85;
        }
        self.y += ascent;
        // Uma sílaba maior que as outras afasta a letra da pauta inteira.
        let sizes = columns.iter().filter(|c| !c.lyric.is_empty());
        let tall = sizes.map(|c| c.size).fold(self.text_size, f64::max);
        let raise = tall - self.text_size;
        // A faixa inferior fica entre a pauta e a letra, que desce para dar lugar a ela.
        let lower = band(&mut columns, self.placement.below, low, false);
        let upper_tie = columns
            .iter()
            .filter_map(|c| c.formatted.as_ref())
            .flatten()
            .any(|r| {
                matches!(r.tie, Some("overtie" | "doubletie"))
                    || (r.tie == Some("auto") && style.lyric_tie != "undertie")
            });
        let clear = if lower > 0.0 || upper_tie { 0.9 } else { 2.0 / 3.0 };
        let lyric_y = lower
            + (self.bottom + self.text_size * 1.5 * style.text_gap / 100.0 + raise * 0.7)
                .max(low + tall * clear);
        let mut below = 0.0;
        if columns.iter().any(|c| !c.translation.is_empty()) {
            let usual = self.text_size * 0.8;
            let sizes = columns.iter().filter(|c| !c.translation.is_empty());
            let largest = sizes.map(|c| c.translation_size).fold(usual, f64::max);
            let grown = largest - usual + raise * 0.3;
            self.place_translations(&mut columns, lyric_y + below + grown, stretch);
            below += self.text_size * 1.3 + grown * 1.3;
        }
        let short = last && style.last_line == "short";
        let system = System {
            left: self.left(),
            right: if short {
                self.right.min(used)
            } else {
                self.right
            },
            y: self.y,
            arcs,
            lyric_y,
            below,
            stretch,
            clef: self.start_clef,
            end_clef: self.clef,
            columns,
            custos: None,
            forced,
        };
        self.systems.push(system);
        self.y += lyric_y
            + below
            + (LINE_GAP * 3.0 / 4.0 + self.text_size / 4.0) * style.system_gap / 100.0;
        self.start_clef = self.clef;
    }

    /// Um texto que passaria da margem recua até caber ou até encostar no anterior.
    fn fit_above(&self, columns: &mut [Column], stretch: f64) {
        let mut edge = self.left();
        for col in columns {
            let origin = col.x;
            for a in &mut col.above {
                let width = text_width(&a.text, a.size, if a.chord { notker::chords::FONT } else { self.style.above_font }) * stretch;
                let start = origin + a.x * stretch;
                let over = start + width - self.right;
                if over > 0.0 {
                    a.x -= over.min(start - edge).max(0.0) / stretch;
                }
                edge = origin + a.x * stretch + width;
            }
        }
    }

    /// O hífen fica junto do texto, mesmo quando um melisma continua sem letra.
    fn place_hyphens(&self, columns: &mut [Column], stretch: f64, continued: bool) {
        let mut prev: Option<usize> = None;
        for i in 0..columns.len() {
            let col = &columns[i];
            if col.bar || col.lyric.is_empty() && Some(col.index) != self.initial_index {
                continue;
            }
            if let Some(p) = prev
                && col.joined
            {
                let before = &columns[p];
                let gap = (col.x - before.x) / stretch - col.text_left - before.text_right;
                if gap >= self.dash * self.style.hyphen_threshold / 150.0 {
                    let at = before.text_right + (self.dash * 3.0 / 4.0).min(gap / 2.0);
                    columns[p].hyphen = Some(at);
                }
            }
            prev = Some(i);
        }
        if let Some(p) = prev
            && continued
        {
            columns[p].hyphen = Some(columns[p].text_right + self.dash / 2.0);
        }
    }

    fn place_translations(&self, columns: &mut [Column], base: f64, stretch: f64) {
        let mut start: Option<usize> = None;
        for i in 0..columns.len() {
            columns[i].translation_y = base + self.text_size * 1.15;
            if !columns[i].translation.is_empty() {
                start = Some(i);
            }
            let lyric = &self.page.groups[columns[i].index].lyric;
            if let Some(s) = start
                && annotations(lyric).translation_end
            {
                columns[s].translation_x = (columns[i].x - columns[s].x) / (2.0 * stretch);
                start = None;
            }
        }
    }
}

/// A área `<nlba>` e as traduções longas bloqueiam quebras automáticas
/// internas. Uma quebra explícita continua tendo precedência.
fn protected_groups(page: &Page) -> HashSet<usize> {
    let mut protected = HashSet::new();
    let mut no_break = false;
    let mut translation = None;
    for (i, group) in page.groups.iter().enumerate() {
        let open = group.lyric.rfind("<nlba>");
        let close = group.lyric.rfind("</nlba>");
        if open.is_some() || close.is_some() {
            no_break = open > close;
        }
        if let Some(marker) = group.layout_controls.last() {
            no_break = marker == "<nlba>";
        }
        let notes = annotations(&group.lyric);
        if !notes.translation.is_empty() {
            translation = Some(i);
        }
        if notes.translation_end
            && let Some(start) = translation.take()
        {
            protected.extend(start..i);
        }
        if group
            .symbols
            .iter()
            .any(|s| matches!(s, Symbol::Break { .. }))
        {
            translation = None;
            protected.remove(&i);
        } else if no_break {
            protected.insert(i);
        }
    }
    protected
}

/// O modo como aparece na folha, em algarismos romanos.
pub fn mode_label(page: &Page, style: &Engraving) -> String {
    let roman = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII"];
    let mode = page
        .mode
        .trim()
        .parse::<usize>()
        .ok()
        .and_then(|n| roman.get(n.checked_sub(1)?))
        .map_or(page.mode.as_str(), |s| s);
    match style.mode {
        "hidden" => String::new(),
        "lower" => mode.to_lowercase(),
        _ => mode.into(),
    }
}

pub fn layout<'a>(page: &'a Page, style: &Engraving) -> Layout<'a> {
    // Mudar a escala redistribui a música em um papel A4 mais largo ou estreito.
    let width = 74.0 * LINE_GAP * 100.0 / style.scale;
    let margin = width * (20.0 / 210.0) * style.margin / 100.0;
    let right = width - margin;
    let bottom = (f64::from(page.lines) - 1.0) * LINE_GAP;
    let text_size = LINE_GAP * 5.0 / 4.0 * style.text_size / 100.0;
    let initial_lines: usize = style.initial_lines.parse().unwrap_or(1);
    let initial_size =
        (bottom + 2.0 * LINE_GAP) * style.initial_size / 100.0 * initial_lines.max(1) as f64;
    let mode = mode_label(page, style);
    let mode_size = LINE_GAP * 5.0 / 4.0 * style.mode_size / 100.0;
    let (headings, header) = headings(page, style, right - margin);
    let clef = Clef {
        key: 'c',
        line: page.lines,
        flat: false,
    };
    let mut b = Builder {
        page,
        style,
        placement: Placement::new(page, style),
        margin,
        right,
        bottom,
        mm: width / 210.0,
        text_size,
        dash: text_width("-", text_size, style.text_font),
        initial_lines,
        initial_width: 0.0,
        initial_index: None,
        y: margin + header,
        systems: Vec::new(),
        columns: Vec::new(),
        brackets: Brackets {
            mm: width / 210.0,
            pending: None,
        },
        clef,
        start_clef: clef,
    };
    let protected = protected_groups(page);
    let mut initial = String::new();
    let mut tags = Format::default();
    for (index, group) in page.groups.iter().enumerate() {
        let mut formatted = text::lyric_runs(&group.lyric, &mut tags);
        let mut lyric: String = formatted.iter().map(|r| r.text.as_str()).collect();
        let letter = lyric.chars().next().filter(|c| c.is_alphabetic());
        if let Some(letter) = letter
            && b.initial_index.is_none()
            && b.columns.is_empty()
            && b.systems.is_empty()
        {
            b.initial_index = Some(index);
            if initial_lines > 0 {
                initial = letter.to_uppercase().collect();
                lyric.drain(..letter.len_utf8());
                formatted[0].text.drain(..letter.len_utf8());
            }
            let block = text_width(&initial, initial_size, style.initial_font).max(text_width(
                &mode,
                mode_size,
                style.mode_font,
            ));
            if block > 0.0 {
                b.initial_width = block + LINE_GAP;
            }
        }
        let mut formatted = formatted
            .iter()
            .any(|r| r.format != Format::default() || r.tie.is_some())
            .then_some(formatted);
        let mut symbols = group.symbols.as_slice();
        b.take_clef(&mut symbols);
        let mut col = b.column(index, symbols, lyric, formatted.as_deref().unwrap_or(&[]));
        let visible = !(col.glyphs.is_empty()
            && col.runs.is_empty()
            && col.above.is_empty()
            && col.translation.is_empty()
            && col.lyric.is_empty());
        if visible {
            if !b.columns.is_empty() {
                advance(b.columns.iter().rev(), &mut col, style);
                let reserve = b.reserve(index, &col, &protected);
                let has_next = index + 1 < page.groups.len();
                let limit = right
                    - if has_next && style.custos {
                        LINE_GAP
                    } else {
                        0.0
                    };
                let glued = index.checked_sub(1).is_some_and(|i| protected.contains(&i));
                if !glued && !col.bar && col.x - col.shrink + col.right() + reserve > limit {
                    b.flush(false, col.joined, None);
                    // A clave escrita no início da nova pauta substitui a repetição automática.
                    if matches!(symbols.first(), Some(Symbol::Clef { .. })) {
                        b.take_clef(&mut symbols);
                        col = b.column(
                            index,
                            symbols,
                            std::mem::take(&mut col.lyric),
                            formatted.as_deref().unwrap_or(&[]),
                        );
                        if symbols.is_empty() && group.lyric.is_empty() && col.runs.is_empty() {
                            continue;
                        }
                    }
                }
            }
            if b.columns.is_empty() {
                col.x = b.start() + col.music_left.max(col.text_left - LINE_GAP / 2.0);
                col.shrink = 0.0;
            }
            if let Some(clef) = symbols.iter().rev().find_map(Clef::from_symbol) {
                b.clef = clef;
            }
            col.formatted = formatted.take();
            b.columns.push(col);
        }
        let forced = symbols.iter().find(|s| matches!(s, Symbol::Break { .. }));
        if let Some(next) = page.groups.get(index + 1)
            && forced.is_some()
        {
            b.flush(false, next.joined, forced);
        }
    }
    b.flush(true, false, None);
    let mut systems = b.systems;
    place_custodes(&mut systems, page, style);

    let rows = systems.len();
    let anchor = systems.get(initial_lines.min(rows).max(1) - 1);
    let initial_y = anchor.map_or(0.0, |row| row.y + row.lyric_y);
    // Se a peça for curta ou a inicial for grande, mova o modo acima dela.
    let visible_size = if rows < initial_lines {
        initial_size / initial_lines as f64
    } else {
        initial_size
    };
    let cap_top = initial_y - visible_size * 4.0 / 5.0;
    let mode_y = systems
        .first()
        .map_or(0.0, |row| (row.y + LINE_GAP / 2.0).min(cap_top));
    let top = if mode.is_empty() {
        cap_top
    } else {
        mode_y - mode_size * 2.0 / 3.0
    };
    let offset = if initial.is_empty() {
        0.0
    } else {
        (margin + header - top).max(0.0)
    };
    for row in &mut systems {
        row.y += offset;
    }
    // Sem uma sílaba inicial, o modo não tem onde ficar.
    let mode = if b.initial_index.is_some() {
        mode
    } else {
        String::new()
    };
    let ratio = (297.0f64 / 210.0).max((b.y + offset + margin) / width);
    Layout {
        systems,
        initial,
        initial_size: visible_size,
        initial_x: margin + b.initial_width / 2.0,
        initial_y: initial_y + offset,
        headings,
        mode_size,
        mode,
        mode_y: mode_y + offset,
        margin,
        width,
        height: (PAPER_WIDTH * ratio).ceil(),
        bottom,
        text_size,
        mm: width / 210.0,
    }
}

/// O custos antecipa a nota seguinte na clave que o músico ainda está lendo.
/// Atravessar uma mudança de clave pode exigir um deslocamento de oitava.
fn place_custodes(rows: &mut [System], page: &Page, style: &Engraving) {
    // Os símbolos são identificados pelo endereço, estável durante o layout.
    let mut suppressed: HashSet<*const Symbol> = HashSet::new();
    let mut no_automatic: HashSet<*const Symbol> = HashSet::new();
    let mut prior: Option<&Symbol> = None;
    let mut written = false;
    for symbol in page.groups.iter().flat_map(|g| &g.symbols) {
        match symbol {
            Symbol::Note(_) => written = false,
            Symbol::Custos { .. } => {
                written = true;
                no_automatic.extend(prior.map(std::ptr::from_ref));
            }
            _ => (),
        }
        if !matches!(symbol, Symbol::Space { .. } | Symbol::Break { .. }) {
            prior = Some(symbol);
        }
        if written && matches!(symbol, Symbol::Clef { .. } | Symbol::Break { .. }) {
            suppressed.insert(symbol);
        }
    }
    let lines = i32::from(page.lines);
    let anticipate = |next: Option<i32>, clef: Clef| {
        let mut degree = next? + clef.degree();
        while degree < 0 {
            degree += 7;
        }
        while degree > 2 * lines + 4 {
            degree -= 7;
        }
        Some(f64::from(2 * lines + 1 - degree) * LINE_GAP / 2.0)
    };
    let mut next = None;
    for row in rows.iter_mut().rev() {
        let mut glyphs: Vec<&mut Glyph> =
            row.columns.iter_mut().flat_map(|c| &mut c.glyphs).collect();
        let last = glyphs.last().map(|g| g.symbol);
        let wanted = match row.forced {
            Some(Symbol::Break {
                custos: Some(custos),
                ..
            }) => *custos,
            _ => style.custos,
        };
        let blocked = matches!(last, Some(Symbol::Custos { .. }))
            || last.is_some_and(|s| no_automatic.contains(&std::ptr::from_ref(s)))
            || row
                .forced
                .is_some_and(|s| suppressed.contains(&std::ptr::from_ref(s)));
        if wanted && !blocked {
            row.custos = anticipate(next, row.end_clef);
        }
        // Claves em vigor antes de cada mudança, desempilhadas de trás para frente.
        let mut clef = row.clef;
        let mut before = Vec::new();
        for g in &glyphs {
            if let Some(change) = Clef::from_symbol(g.symbol) {
                before.push(clef);
                clef = change;
            }
        }
        for g in glyphs.iter_mut().rev() {
            match g.symbol {
                Symbol::Note(note) => next = Some(staff_index(note.position) - clef.degree()),
                Symbol::Clef { .. } => {
                    clef = before.pop().unwrap_or(clef);
                    if style.custos && !suppressed.contains(&std::ptr::from_ref(g.symbol)) {
                        g.custos = anticipate(next, clef);
                    }
                }
                Symbol::Custos { pitch, .. } => {
                    g.custos = match pitch {
                        Some(pitch) => Some(note_y(*pitch, page.lines)),
                        None => anticipate(next, clef),
                    }
                }
                _ => (),
            }
        }
    }
}
