//! Transcrição para a pauta moderna de cinco linhas, só para leitura.
//!
//! As cabeças não têm haste, porque o canto não tem figuras de duração. Uma
//! ligadura reúne as notas de cada sílaba. A cabeça vazia indica só o cavum.
use crate::greciliae::LINE_GAP;
use crate::layout::{PAPER_WIDTH, Role, headings, repetitions};
use crate::smufl::{self, Outline};
use crate::svg::{Escaped, Family, N, lyric_spans, tied_lyric};
use crate::text::{self, Format, Run, text_width};
use crate::{Engraving, NoteView, Options, Page, Symbol};
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

/// Espaço entre duas linhas da pauta moderna, cerca de 1,75 mm em A4.
const S: f64 = LINE_GAP * 0.62;
const HEAD: f64 = 1.18 * S;
const LINE: f64 = S * 0.11;
const NATURAL: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModernClef {
    Treble,
    /// Sol com 8 embaixo: soa uma oitava abaixo, para vozes masculinas.
    TrebleOctave,
    Bass,
}

/// Opções próprias da partitura moderna.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Modern {
    pub clef: ModernClef,
    /// Semitons, de -12 a 12.
    pub transpose: i32,
    pub ictus: bool,
}

impl Default for Modern {
    fn default() -> Self {
        Self {
            clef: ModernClef::Treble,
            transpose: 0,
            ictus: true,
        }
    }
}

impl Modern {
    pub const KEYS: &'static [&'static str] = &["modern", "transpose", "ictus"];

    pub fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        match key {
            "modern" => {
                self.clef = match value {
                    "treble" => ModernClef::Treble,
                    "treble8" => ModernClef::TrebleOctave,
                    "bass" => ModernClef::Bass,
                    _ => return Err("modern: use treble, treble8 ou bass".into()),
                }
            }
            "transpose" => {
                self.transpose = value
                    .parse()
                    .ok()
                    .filter(|n| (-12..=12).contains(n))
                    .ok_or("transpose: use de -12 a 12 semitons")?;
            }
            "ictus" => self.ictus = value.parse().map_err(|_| "ictus: use true ou false")?,
            _ => return Err(format!("opção desconhecida: {key}")),
        }
        Ok(())
    }
}

/// Altura escrita: graus acima do dó central e alteração em semitons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Pitch {
    degree: i32,
    alter: i32,
}

/// Passos no ciclo das quintas que correspondem à transposição, com a armadura
/// mais simples. `flat` indica o si bemol já escrito na clave.
fn fifths(transpose: i32, flat: bool) -> (i32, i32) {
    let base = -i32::from(flat);
    let steps = (-12..=12)
        .filter(|k| (k - 7 * transpose).rem_euclid(12) == 0)
        .min_by_key(|k| ((base + k).abs(), *k))
        .unwrap_or(0);
    (steps, base + steps)
}

impl Pitch {
    fn transposed(self, semitones: i32, steps: i32) -> Self {
        let class = self.degree.rem_euclid(7) as usize;
        let sound = NATURAL[class] + 12 * self.degree.div_euclid(7) + self.alter + semitones;
        // Posições no ciclo das quintas contadas a partir de fá.
        let place = [1, 3, 5, 0, 2, 4, 6][class] + 7 * self.alter + steps;
        let class = [3, 0, 4, 1, 5, 2, 6][place.rem_euclid(7) as usize];
        let alter = place.div_euclid(7);
        let octave = (sound - alter - NATURAL[class as usize]).div_euclid(12);
        Self {
            degree: class + 7 * octave,
            alter,
        }
    }

    /// Alteração que a armadura já dá a este grau.
    fn in_signature(self, signature: i32) -> i32 {
        let place = [1, 3, 5, 0, 2, 4, 6][self.degree.rem_euclid(7) as usize];
        if signature > place {
            1
        } else if -signature > 6 - place {
            -1
        } else {
            0
        }
    }
}

struct Head {
    index: usize,
    pitch: Pitch,
    accidental: Option<i32>,
    hollow: bool,
    small: bool,
    dot: bool,
    tenuto: bool,
    ictus: bool,
    quilisma: bool,
    /// As outras notas da recitação que esta representa.
    recited: Vec<usize>,
}

impl Head {
    fn width(&self) -> f64 {
        if self.recited.is_empty() {
            HEAD
        } else {
            smufl::RECITATION.bounds[2] / smufl::SPACE * S
        }
    }
}

/// Três ou mais cavum seguidos na mesma altura são a nota de recitação de um
/// salmo ou de uma leitura, como em `(hrhrhr)`.
fn join_recitation(items: &mut Vec<Item>, first: usize) {
    let hollow = |item: &Item| match item.notes() {
        Some([head]) if head.hollow => Some(head.pitch),
        _ => None,
    };
    let mut at = first;
    while at < items.len() {
        let pitch = hollow(&items[at]);
        let count = items[at..]
            .iter()
            .enumerate()
            .take_while(|(i, item)| {
                pitch.is_some() && hollow(item) == pitch
                    && (*i == 0 || item.chord.is_none() && item.above.is_none())
            })
            .count();
        if count >= 3 {
            let others: Vec<Item> = items.drain(at + 1..at + count).collect();
            let item = &mut items[at];
            if let Kind::Notes(heads) = &mut item.kind {
                let head = &mut heads[0];
                for other in others.iter().filter_map(Item::notes).flatten() {
                    head.recited.push(other.index);
                    head.dot |= other.dot;
                    head.tenuto |= other.tenuto;
                    head.ictus |= other.ictus;
                }
            }
            // O texto recitado começa sob a nota, em vez de ficar centrado nela.
            if let Some(lyric) = &mut item.lyric {
                lyric.center = lyric.center.min(item.kind.width() / 2.0);
            }
        }
        at += 1;
    }
}

struct Lyric {
    runs: Vec<Run>,
    size: f64,
    color: Option<String>,
    width: f64,
    /// Distância do início do texto ao ponto que fica sob a nota.
    center: f64,
    /// A palavra continua na próxima sílaba.
    hyphen: bool,
    sung: bool,
}

impl Kind {
    fn width(&self) -> f64 {
        match self {
            Kind::Notes(heads) => heads.iter().map(Head::width).fold(0.0, f64::max),
            _ => 0.0,
        }
    }
}

enum Kind {
    /// Mais de uma cabeça quando as notas soam juntas.
    Notes(Vec<Head>),
    Bar(String),
    Text,
}

struct ChordLabel {
    text: String,
    note: Option<usize>,
}

struct Item {
    kind: Kind,
    group: usize,
    lyric: Option<Lyric>,
    translation: String,
    above: Option<(String, Option<String>)>,
    chord: Option<ChordLabel>,
    /// Notas com o mesmo número ficam sob a mesma ligadura.
    slur: usize,
    syllable: usize,
    /// Pode começar uma pauta. `false` só cede quando a pauta não tem outro ponto.
    break_before: bool,
}

/// As divisões menores não interrompem a ligadura.
fn minor_division(sign: &str) -> bool {
    matches!(sign.chars().next(), Some('`' | '^' | ','))
}

fn signature_of(page: &Page) -> bool {
    page.groups
        .iter()
        .flat_map(|g| &g.symbols)
        .find_map(|s| match s {
            Symbol::Clef { flat, .. } => Some(*flat),
            _ => None,
        })
        .unwrap_or(false)
}

struct Reader<'a> {
    page: &'a Page,
    style: &'a Engraving,
    modern: &'a Modern,
    text_size: f64,
    mm: f64,
}

impl Reader<'_> {
    fn head(&self, note: &NoteView, pitch: Pitch) -> Head {
        Head {
            index: note.index,
            pitch,
            accidental: None,
            hollow: note.cavum,
            small: note.liquescence.is_some() || note.onset == "InitioDebilis",
            dot: note.mora > 0,
            tenuto: note.horizontal,
            ictus: note.vertical && self.modern.ictus,
            quilisma: note.shape.starts_with("Quilisma"),
            recited: Vec::new(),
        }
    }

    fn lyric(&self, source: &str, active: &mut Format) -> Option<Lyric> {
        let mut runs = text::lyric_runs(source, active);
        if let Some(first) = runs.first_mut() {
            first.text = first.text.trim_start().into();
        }
        if let Some(last) = runs.last_mut() {
            last.text = last.text.trim_end().into();
        }
        runs.retain(|run| !run.text.is_empty());
        if runs.is_empty() {
            return None;
        }
        let ink = text::ink(&text::annotations(source).lyric).0;
        let size = ink
            .points
            .map_or(self.text_size, |points| points * self.mm * 25.4 / 72.27);
        let font = self.style.text_font;
        let width = text::formatted_width(&runs, size, font);
        // Em "℣. Be", a nota fica sobre "Be". Em "ia *", sobre "ia".
        let plain: String = runs.iter().map(|run| run.text.as_str()).collect();
        let mut at = 0;
        let mut sung = None;
        for word in plain.split(' ') {
            if word.chars().any(char::is_alphabetic) {
                sung = Some((at, word));
            }
            at += word.len() + 1;
        }
        let center = if runs.iter().any(|run| run.tie.is_some() || run.format.elision) {
            text::lyric_center(&plain, source, &runs, size, font, self.style.centering)
        } else {
            sung.map_or(width / 2.0, |(at, word)| {
                text_width(&plain[..at], size, font) + text_width(word, size, font) / 2.0
            })
        };
        Some(Lyric {
            runs,
            size,
            color: ink.color,
            width,
            center,
            hyphen: false,
            sung: sung.is_some(),
        })
    }

    /// A peça como uma sequência de notas, barras e textos, ainda sem posição.
    fn items(&self, steps: i32, signature: i32) -> Vec<Item> {
        let mut items: Vec<Item> = Vec::new();
        let mut format = Format::default();
        // Dó na linha mais alta, como na leitura das alturas.
        let mut clef = ('c', i32::from(self.page.lines));
        let mut current: HashMap<i32, i32> = HashMap::new();
        let mut in_word: HashSet<i32> = HashSet::new();
        let (mut slur, mut syllable) = (0, 0);
        // Último item com letra cantada, enquanto a palavra não termina.
        let mut word: Option<usize> = None;
        for (index, group) in self.page.groups.iter().enumerate() {
            if !group.joined {
                in_word.clear();
                word = None;
            }
            let notes = text::annotations(&group.lyric);
            let mut lyric = self.lyric(&group.lyric, &mut format);
            let translation = text::annotation_text(&notes.translation);
            let labels = |mark: Option<&crate::ChordView>, source: &str, note: Option<usize>| {
                let rubric = mark.map_or(source, |c| &c.rubric);
                let text = text::annotation_text(rubric);
                let above = (!text.is_empty()).then(|| (text, text::ink(rubric).0.color));
                let chord = mark
                    .filter(|_| self.style.chords)
                    .and_then(|c| notker::chords::Chord::parse(&c.text).ok())
                    .map(|c| ChordLabel {
                        text: c.transpose_fifths(steps).to_string(),
                        note,
                    });
                (above, chord)
            };
            let (mut above, mut chord) = labels(group.chord.as_ref(), &notes.above, None);
            let mut translation = Some(translation).filter(|t| !t.is_empty());
            let sung = lyric.as_ref().is_some_and(|l| l.sung);
            if sung {
                slur += 1;
                syllable += 1;
                if let Some(previous) = word.take()
                    && let Some(previous) = &mut items[previous].lyric
                {
                    previous.hyphen = true;
                }
                word = Some(items.len());
            }
            let first = items.len();
            let mut overlay = false;
            for symbol in &group.symbols {
                let kind = match symbol {
                    Symbol::Clef { key, line, .. } => {
                        clef = (*key, i32::from(*line));
                        continue;
                    }
                    Symbol::Division { sign } => {
                        if !minor_division(sign) {
                            slur += 1;
                        }
                        if sign.starts_with(':') {
                            current.clear();
                            in_word.clear();
                        }
                        overlay = false;
                        Kind::Bar(sign.clone())
                    }
                    Symbol::Note(note) => {
                        if let Some(source) = note.extras.iter()
                            .find_map(|e| notker::chords::directive_text(e))
                        {
                            let (rubric, symbol) = labels(note.chord.as_ref(), source, Some(note.index));
                            above = rubric.or(above);
                            chord = symbol.or(chord);
                        }
                        let reference = if clef.0 == 'c' { 7 } else { 3 };
                        let step = notker::music::StaffPosition::from_letter(note.position)
                            .map_or(0, |p| i32::from(p.index()));
                        let degree = reference + step - (2 * clef.1 + 1);
                        let natural =
                            NATURAL[degree.rem_euclid(7) as usize] + 12 * degree.div_euclid(7);
                        let pitch = Pitch {
                            degree,
                            alter: i32::from(note.semitones) - natural,
                        }
                        .transposed(self.modern.transpose, steps);
                        let mut head = self.head(note, pitch);
                        // O acidente reaparece a cada palavra, porque a pauta moderna
                        // não tem compassos que delimitem o seu efeito.
                        let usual = pitch.in_signature(signature);
                        let now = *current.get(&pitch.degree).unwrap_or(&usual);
                        let repeated = pitch.alter != usual && !in_word.contains(&pitch.degree);
                        if pitch.alter != now || repeated {
                            head.accidental = Some(pitch.alter);
                            current.insert(pitch.degree, pitch.alter);
                        }
                        in_word.insert(pitch.degree);
                        // Em ghg___ e jk.. os sinais valem também para as notas anteriores.
                        let earlier = items[first..].iter_mut().rev().map_while(|item| {
                            match &mut item.kind {
                                Kind::Notes(heads) => heads.last_mut(),
                                _ => None,
                            }
                        });
                        for (i, before) in earlier.enumerate() {
                            before.tenuto |= i + 1 < note.episemas.len();
                            before.dot |= i + 1 < note.mora;
                        }
                        let count = repetitions(&note.shape);
                        let same = std::mem::replace(&mut overlay, note.overlay);
                        if same
                            && let Some(Item {
                                kind: Kind::Notes(heads),
                                ..
                            }) = items.last_mut()
                        {
                            heads.push(head);
                            continue;
                        }
                        let neume = note.glyph.as_ref().is_some_and(|g| g.new_element);
                        for i in 1..count {
                            let mut copy = self.head(note, pitch);
                            copy.accidental = head.accidental.take();
                            (copy.dot, copy.tenuto, copy.ictus) = (false, false, false);
                            items.push(Item {
                                kind: Kind::Notes(vec![copy]),
                                group: index,
                                lyric: lyric.take(),
                                translation: translation.take().unwrap_or_default(),
                                above: above.take(),
                                chord: chord.take(),
                                slur,
                                syllable,
                                break_before: i == 1 && neume,
                            });
                        }
                        items.push(Item {
                            kind: Kind::Notes(vec![head]),
                            group: index,
                            lyric: lyric.take(),
                            translation: translation.take().unwrap_or_default(),
                            above: above.take(),
                            chord: chord.take(),
                            slur,
                            syllable,
                            break_before: count == 1 && neume,
                        });
                        continue;
                    }
                    _ => continue,
                };
                items.push(Item {
                    kind,
                    group: index,
                    lyric: lyric.take(),
                    translation: translation.take().unwrap_or_default(),
                    above: above.take(),
                    chord: None,
                    slur,
                    syllable,
                    break_before: false,
                });
            }
            join_recitation(&mut items, first);
            if lyric.is_some() || translation.is_some() || above.is_some() || chord.is_some() {
                items.push(Item {
                    kind: Kind::Text,
                    group: index,
                    lyric,
                    translation: translation.unwrap_or_default(),
                    above,
                    chord,
                    slur,
                    syllable,
                    break_before: true,
                });
            }
        }
        // Um melisma só se divide entre pautas quando é longo.
        let mut sizes: HashMap<usize, usize> = HashMap::new();
        for item in &items {
            *sizes.entry(item.syllable).or_default() += usize::from(item.notes().is_some());
        }
        for i in 1..items.len() {
            let starts = items[i].syllable != items[i - 1].syllable
                || matches!(items[i - 1].kind, Kind::Bar(_));
            let long = sizes[&items[i].syllable] > 14;
            let bar = matches!(items[i].kind, Kind::Bar(_));
            items[i].break_before = !bar && (starts || long && items[i].break_before);
        }
        items
    }
}

impl Item {
    fn notes(&self) -> Option<&[Head]> {
        match &self.kind {
            Kind::Notes(heads) => Some(heads),
            _ => None,
        }
    }

    /// Espaço da música antes e depois da posição do item.
    fn music(&self) -> (f64, f64) {
        match &self.kind {
            Kind::Notes(heads) => {
                let left = heads
                    .iter()
                    .filter_map(|h| h.accidental)
                    .map(|a| accidental_width(a) + 0.2 * S)
                    .fold(0.0, f64::max);
                let dot = heads.iter().any(|h| h.dot);
                (left, self.kind.width() + if dot { 0.7 * S } else { 0.0 })
            }
            Kind::Bar(sign) if sign.starts_with("::") => (0.0, 0.5 * S),
            _ => (0.0, 0.0),
        }
    }

    fn middle(&self) -> f64 {
        self.kind.width() / 2.0
    }

    /// Início e fim da letra em relação à posição do item.
    fn text(&self) -> Option<(f64, f64)> {
        let lyric = self.lyric.as_ref()?;
        let left = self.middle() - lyric.center;
        Some((left, left + lyric.width))
    }
}

fn accidental_sign(alter: i32) -> &'static Outline {
    match alter.signum() {
        -1 => &smufl::FLAT,
        1 => &smufl::SHARP,
        _ => &smufl::NATURAL,
    }
}

fn accidental_width(alter: i32) -> f64 {
    let sign = accidental_sign(alter);
    sign.bounds[2] / smufl::SPACE * S * f64::from(alter.abs().max(1))
}

/// Como a letra da pauta anterior segue nesta.
#[derive(Clone, Copy)]
enum Open {
    No,
    /// A palavra continua, mas a próxima sílaba ainda não começou.
    Hyphen,
    /// A última sílaba da palavra ainda é cantada.
    Extender,
}

struct Row {
    items: Vec<Item>,
    x: Vec<f64>,
    left: f64,
    start: f64,
    end: f64,
    open: Open,
    /// A primeira ligadura vem da pauta anterior, e a última segue na próxima.
    enters: bool,
    leaves: bool,
}

struct Placed {
    svg: String,
    ascent: f64,
    descent: f64,
}

struct Sheet<'a> {
    style: &'a Engraving,
    modern: &'a Modern,
    signature: i32,
    left: f64,
    right: f64,
    text_size: f64,
    hyphen: f64,
    marks: &'a [notker::maestro::Draft],
}

macro_rules! put {
    ($out:expr, $($arg:tt)*) => { let _ = write!($out, $($arg)*); };
}

fn outline(out: &mut String, sign: &Outline, x: f64, y: f64, scale: f64) {
    put!(
        out,
        r#"<path transform="translate({} {}) scale({:.5})" d="{}"/>"#,
        N(x),
        N(y),
        S / smufl::SPACE * scale,
        sign.path
    );
}

impl Sheet<'_> {
    fn y(&self, degree: i32) -> f64 {
        // Mi 4 na primeira linha da clave de sol; sol 2 na de fá, uma oitava abaixo.
        let bottom = if self.modern.clef == ModernClef::Bass {
            -3
        } else {
            2
        };
        4.0 * S - f64::from(degree - bottom) * S / 2.0
    }

    fn clef(&self) -> (&'static Outline, f64) {
        match self.modern.clef {
            ModernClef::Treble => (&smufl::G_CLEF, 3.0 * S),
            ModernClef::TrebleOctave => (&smufl::G_CLEF_8VB, 3.0 * S),
            ModernClef::Bass => (&smufl::F_CLEF, S),
        }
    }

    /// Largura da clave e da armadura, até a primeira nota.
    fn opening(&self) -> f64 {
        let clef = self.clef().0.bounds[2] / smufl::SPACE * S;
        let width = accidental_width(self.signature.signum());
        let count = f64::from(self.signature.abs());
        let signature = if count > 0.0 { 0.6 * S } else { 0.0 } + count * width * 0.95;
        0.5 * S + clef + signature + 1.1 * S
    }

    /// Menor distância entre dois itens seguidos, sem contar a letra.
    fn gap(&self, before: &Item, item: &Item) -> f64 {
        let space = match (&before.kind, &item.kind) {
            (Kind::Notes(_), Kind::Notes(_)) if before.syllable == item.syllable => 0.95,
            (Kind::Notes(_), Kind::Notes(_)) => 1.3,
            (Kind::Text, _) | (_, Kind::Text) => 0.3,
            _ => 1.0,
        };
        before.music().1 + space * S + item.music().0
    }

    fn above_width(&self, item: &Item) -> f64 {
        let chord_size = LINE_GAP * 1.1 * self.style.chord_size / 100.0;
        let above_size = LINE_GAP * 1.1 * self.style.above_size / 100.0;
        let chord = item.chord.as_ref().map_or(0.0, |c| text_width(&c.text, chord_size, notker::chords::FONT));
        let rubric = item.above.as_ref().map_or(0.0, |(text, _)| text_width(text, above_size, self.style.above_font));
        chord + rubric + if chord > 0.0 && rubric > 0.0 { chord_size * 0.45 } else { 0.0 }
    }

    /// Posições naturais dos itens de uma pauta que começa em `start`.
    fn place(&self, items: &[Item], start: f64, limit: f64) -> (Vec<f64>, bool) {
        let mut x: Vec<f64> = Vec::new();
        let mut lyric_end = f64::NEG_INFINITY;
        let mut translation_end = f64::NEG_INFINITY;
        let mut above_end = f64::NEG_INFINITY;
        let has_above = items.iter().any(|item| item.chord.is_some() || item.above.is_some());
        for (i, item) in items.iter().enumerate() {
            let mut at = match i.checked_sub(1) {
                None => start + item.music().0,
                Some(before) => x[before] + self.gap(&items[before], item),
            };
            if let Some((left, _)) = item.text() {
                at = at.max(if i == 0 {
                    self.left - left
                } else {
                    lyric_end - left
                });
            }
            // O texto recitado pode ser longo. A barra espera por ele.
            let recited = i > 0
                && items[i - 1]
                    .notes()
                    .is_some_and(|heads| heads.iter().any(|h| !h.recited.is_empty()));
            if recited && matches!(item.kind, Kind::Bar(_)) {
                at = at.max(lyric_end);
            }
            let translation = text_width(
                &item.translation,
                self.text_size * 0.8,
                self.style.text_font,
            );
            if translation > 0.0 {
                at = at.max(translation_end + translation / 2.0 - item.middle());
                translation_end = at + item.middle() + translation / 2.0 + self.text_size * 0.3;
            }
            let above_width = if has_above { self.above_width(item) } else { 0.0 };
            if above_width > 0.0 {
                at = at.max(above_end);
                above_end = at + above_width + self.text_size * 0.25;
            }
            let mut end = (at + item.music().1).max(at + above_width);
            if let (Some((_, right)), Some(lyric)) = (item.text(), &item.lyric) {
                let after = if lyric.hyphen {
                    self.hyphen + 0.2 * self.text_size
                } else {
                    0.0
                };
                end = end.max(at + right + after);
                lyric_end = at
                    + right
                    + if lyric.hyphen {
                        after
                    } else {
                        0.32 * self.text_size
                    };
            }
            x.push(at);
            if end > limit {
                return (x, false);
            }
        }
        (x, true)
    }

    fn rows(&self, mut items: Vec<Item>, indent: f64) -> Vec<Row> {
        let mut rows: Vec<Row> = Vec::new();
        while !items.is_empty() {
            let left = self.left + if rows.is_empty() { indent } else { 0.0 };
            let start = left + self.opening();
            let (mut x, fits) = self.place(&items, start, self.right);
            let rest = if fits {
                Vec::new()
            } else {
                // O último item colocado já passou da margem.
                let over = x.len() - 1;
                let cut = (1..=over)
                    .rev()
                    .find(|&i| items[i].break_before)
                    .unwrap_or(over.max(1));
                x.truncate(cut);
                items.split_off(cut)
            };
            let has_above = items.iter().any(|item| item.chord.is_some() || item.above.is_some());
            let tail = |item: &Item| {
                let text = item.text().map_or(0.0, |(_, right)| right);
                let air = if item.notes().is_some() { 0.4 * S } else { 0.0 };
                (item.music().1 + air).max(text).max(if has_above { self.above_width(item) } else { 0.0 })
            };
            // A posição de cada item cresce na mesma proporção, então nada se sobrepõe.
            let mut stretch = items
                .iter()
                .zip(&x)
                .filter(|(_, x)| **x > start)
                .map(|(item, x)| (self.right - tail(item) - start) / (x - start))
                .fold(f64::MAX, f64::min);
            if stretch == f64::MAX || rest.is_empty() && stretch > 1.35 {
                stretch = 1.1;
            }
            let stretch = stretch.max(1.0);
            for at in &mut x {
                *at = start + (*at - start) * stretch;
            }
            let end = if rest.is_empty() {
                let ends = items.iter().zip(&x).map(|(item, x)| x + tail(item));
                match items.last().map(|item| &item.kind) {
                    Some(Kind::Bar(sign)) if sign.starts_with(':') => {
                        x[x.len() - 1] + items[items.len() - 1].music().1
                    }
                    _ => ends.fold(0.0, f64::max),
                }
            } else {
                self.right
            };
            let same = |a: Option<&Item>, b: Option<&Item>| match (a, b) {
                (Some(a), Some(b)) => a.slur == b.slur,
                _ => false,
            };
            let before = rows.last().and_then(|r| r.items.last());
            let open = match before {
                Some(b) if b.syllable == items[0].syllable => rows
                    .iter()
                    .rev()
                    .flat_map(|r| r.items.iter().rev())
                    .find_map(|item| item.lyric.as_ref().filter(|l| l.sung))
                    .map_or(Open::No, |lyric| {
                        if lyric.hyphen {
                            Open::Hyphen
                        } else {
                            Open::Extender
                        }
                    }),
                _ => Open::No,
            };
            let enters = same(before, items.first());
            let leaves = same(items.last(), rest.first());
            rows.push(Row {
                items,
                x,
                left,
                start,
                end,
                open,
                enters,
                leaves,
            });
            items = rest;
        }
        rows
    }

    fn line(&self, out: &mut String, x: (f64, f64), y: (f64, f64), color: &str, width: f64) {
        put!(
            out,
            r#"<line x1="{}" x2="{}" y1="{}" y2="{}" stroke="{color}" stroke-width="{}"/>"#,
            N(x.0),
            N(x.1),
            N(y.0),
            N(y.1),
            N(width)
        );
    }

    fn staff_line(&self, out: &mut String, x1: f64, x2: f64, y: f64) {
        let weight = LINE * self.style.staff_weight / 100.0;
        self.line(out, (x1, x2), (y, y), &self.style.staff_color, weight);
    }

    fn bar(&self, out: &mut String, sign: &str, x: f64) {
        let mut draw = |x: f64, from: f64, to: f64| {
            self.line(out, (x, x), (from * S, to * S), "currentColor", 0.15 * S);
        };
        match sign {
            "`" => outline(out, &smufl::BREATH, x - 0.3 * S, -0.5 * S, 1.0),
            "::" => {
                draw(x, 0.0, 4.0);
                draw(x + 0.5 * S, 0.0, 4.0);
            }
            ":?" => {
                for i in 0..6 {
                    let from = f64::from(i) * 0.7;
                    draw(x, from, from + 0.5);
                }
            }
            _ if sign.starts_with(':') => draw(x, 0.0, 4.0),
            _ if sign.starts_with(';') => draw(x, 1.0, 3.0),
            _ => draw(x, -0.5, 0.5),
        }
    }

    /// Desenha a coluna de cabeças e devolve o topo e a base do que ocupa.
    fn heads(&self, out: &mut String, heads: &[Head], x: f64) -> (f64, f64) {
        let ys = || heads.iter().map(|h| self.y(h.pitch.degree));
        let (high, low) = (ys().fold(f64::MAX, f64::min), ys().fold(f64::MIN, f64::max));
        let (mut top, mut bottom) = (high - 0.5 * S, low + 0.5 * S);
        let width = heads.iter().map(Head::width).fold(HEAD, f64::max);
        for i in 1..=((-high / S + 0.01).floor().max(0.0) as i32) {
            self.staff_line(out, x - 0.35 * S, x + width + 0.35 * S, -f64::from(i) * S);
        }
        for i in 1..=((low / S - 4.0 + 0.01).floor().max(0.0) as i32) {
            let y = (4.0 + f64::from(i)) * S;
            self.staff_line(out, x - 0.35 * S, x + width + 0.35 * S, y);
        }
        for head in heads {
            let y = self.y(head.pitch.degree);
            put!(
                out,
                r#"<g data-note="{}" data-maestro-x="{}" data-maestro-y="{}" data-maestro-unit="{}">"#,
                head.index,
                N(x + width / 2.0),
                N(y),
                N(S)
            );
            for index in &head.recited {
                put!(
                    out,
                    r#"<g data-note="{index}" data-maestro-x="{}" data-maestro-y="{}" data-maestro-unit="{}">"#,
                    N(x + width / 2.0),
                    N(y),
                    N(S)
                );
            }
            let sign = if !head.recited.is_empty() {
                &smufl::RECITATION
            } else if head.hollow {
                &smufl::NOTE_HALF
            } else {
                &smufl::NOTE_BLACK
            };
            let scale = if head.small { 0.72 } else { 1.0 };
            outline(out, sign, x + width * (1.0 - scale) / 2.0, y, scale);
            out.push_str(&"</g>".repeat(head.recited.len()));
            if let Some(alter) = head.accidental {
                let sign = accidental_sign(alter);
                let width = accidental_width(alter) / f64::from(alter.abs().max(1));
                for i in 1..=alter.abs().max(1) {
                    outline(out, sign, x - 0.2 * S - width * f64::from(i), y, 1.0);
                }
            }
            if head.dot {
                // O ponto de uma nota em linha sobe para o espaço.
                let on_line = (y / (S / 2.0)).round() as i32 % 2 == 0;
                let y = if on_line { y - S / 2.0 } else { y };
                put!(
                    out,
                    r#"<circle cx="{}" cy="{}" r="{}"/>"#,
                    N(x + width + 0.45 * S),
                    N(y),
                    N(0.2 * S)
                );
            }
            out.push_str("</g>");
            for mark in self
                .marks
                .iter()
                .filter(|m| m.note == head.index || head.recited.contains(&m.note))
            {
                maestro(out, mark, x + width / 2.0, y, S);
            }
        }
        let on_line = |y: f64| (y / (S / 2.0)).round() as i32 % 2 == 0;
        if heads.iter().any(|h| h.tenuto) {
            // Dentro da pauta, o traço procura o espaço, para não se confundir com a linha.
            let y = high
                - if on_line(high) && high > 0.5 * S {
                    1.5
                } else {
                    1.0
                } * S;
            self.line(out, (x, x + width), (y, y), "currentColor", 0.17 * S);
            top = y - 0.1 * S;
        }
        if heads.iter().any(|h| h.ictus) {
            let from = low + 0.75 * S;
            let middle = x + width / 2.0;
            self.line(
                out,
                (middle, middle),
                (from, from + 0.7 * S),
                "currentColor",
                0.13 * S,
            );
            bottom = from + 0.7 * S;
        }
        (top, bottom)
    }

    /// Ligadura por cima das notas. `points` traz o centro e o topo de cada uma.
    /// Devolve a altura da curva em cada ponto.
    fn slur(&self, out: &mut String, points: &[(f64, f64)]) -> Vec<f64> {
        let clear = 0.35 * S;
        let (&(x0, t0), &(x1, t1)) = (&points[0], &points[points.len() - 1]);
        let (mut y0, mut y1) = (t0 - clear, t1 - clear);
        let length = (x1 - x0).max(1.0);
        // Com os controles nos terços, a altura no ponto t é 3t(1-t)h acima da corda.
        let mut height = (0.1 * length + 0.4 * S).clamp(0.6 * S, 1.8 * S);
        let highest = height * 1.5;
        let need = |y0: f64, y1: f64, x: f64, top: f64| {
            let t = (x - x0) / length;
            (y0 + (y1 - y0) * t - (top - clear), 3.0 * t * (1.0 - t))
        };
        let inner = &points[1..points.len() - 1];
        for &(x, top) in inner {
            let (missing, bow) = need(y0, y1, x, top);
            height = height.max((missing / bow).min(highest));
        }
        // Se a curva não basta, a ligadura inteira sobe.
        let lift = inner.iter().fold(0.0f64, |lift, &(x, top)| {
            let (missing, bow) = need(y0, y1, x, top);
            lift.max(missing - bow * height)
        });
        y0 -= lift;
        y1 -= lift;
        let (a, b) = (x0 + length / 3.0, x1 - length / 3.0);
        let control = |x: f64, h: f64| y0 + (y1 - y0) * (x - x0) / length - h;
        let outer = height + 0.24 * S;
        put!(
            out,
            r#"<path d="M{} {}C{} {} {} {} {} {}C{} {} {} {} {} {}Z"/>"#,
            N(x0),
            N(y0),
            N(a),
            N(control(a, outer)),
            N(b),
            N(control(b, outer)),
            N(x1),
            N(y1),
            N(b),
            N(control(b, height)),
            N(a),
            N(control(a, height)),
            N(x0),
            N(y0)
        );
        points
            .iter()
            .map(|(x, _)| {
                let t = (x - x0) / length;
                y0 + (y1 - y0) * t - 3.0 * t * (1.0 - t) * outer
            })
            .collect()
    }

    fn draw(&self, row: &Row, mode: Option<(&str, f64)>) -> Placed {
        let style = self.style;
        let mut out = String::new();
        for i in 0..5 {
            self.staff_line(&mut out, row.left, row.end, f64::from(i) * S);
        }
        if let Some((mode, size)) = mode {
            put!(
                out,
                r#"<text x="{}" y="{}" font-size="{}" font-family="{}" fill="{}">{}</text>"#,
                N(self.left),
                N(2.0 * S + size * 0.35),
                N(size),
                Family(style.mode_font),
                style.mode_color,
                Escaped(mode)
            );
        }
        let (clef, line) = self.clef();
        outline(&mut out, clef, row.left + 0.5 * S, line, 1.0);
        let mut x = row.left + 0.5 * S + clef.bounds[2] / smufl::SPACE * S + 0.6 * S;
        // Graus da armadura na clave de sol. Na de fá, tudo desce uma terça na pauta.
        let degrees = if self.signature < 0 {
            [6, 9, 5, 8, 4, 7, 3]
        } else {
            [10, 7, 11, 8, 5, 9, 6]
        };
        let shift = if self.modern.clef == ModernClef::Bass {
            -7
        } else {
            0
        };
        for degree in degrees.iter().take(self.signature.unsigned_abs() as usize) {
            let sign = accidental_sign(self.signature.signum());
            outline(&mut out, sign, x, self.y(degree + shift), 1.0);
            x += accidental_width(self.signature.signum()) * 0.95;
        }

        // A clave de sol passa um espaço e meio para cada lado da pauta.
        let mut top = -1.5 * S;
        let mut bottom = 4.0 * S;
        let mut points: Vec<Option<(f64, f64)>> = Vec::new();
        for (item, &x) in row.items.iter().zip(&row.x) {
            put!(out, r#"<g data-group="{}">"#, item.group);
            points.push(match &item.kind {
                Kind::Notes(heads) => {
                    let (high, low) = self.heads(&mut out, heads, x);
                    top = top.min(high);
                    bottom = bottom.max(low);
                    Some((x + item.middle(), high))
                }
                Kind::Bar(sign) => {
                    self.bar(&mut out, sign, x);
                    None
                }
                Kind::Text => None,
            });
            out.push_str("</g>");
        }
        let slurs: Vec<_> = row
            .items
            .iter()
            .zip(&points)
            .filter_map(|(item, point)| point.map(|p| (item.slur, p)))
            .collect();
        let count = slurs.chunk_by(|a, b| a.0 == b.0).count();
        let mut curves: Vec<(f64, f64)> = Vec::new();
        for (i, run) in slurs.chunk_by(|a, b| a.0 == b.0).enumerate() {
            let mut points: Vec<_> = run.iter().map(|(_, p)| *p).collect();
            // Na mudança de pauta, a ligadura vai até a margem.
            if i == 0 && row.enters {
                points.insert(0, (row.start - 0.8 * S, points[0].1));
            }
            if i + 1 == count && row.leaves {
                let (x, y) = points[points.len() - 1];
                points.push((row.end.max(x + S), y));
            }
            if points.len() > 1 {
                for ((x, _), y) in points.iter().zip(self.slur(&mut out, &points)) {
                    top = top.min(y);
                    curves.push((*x, y));
                }
            }
        }

        // O sinal do quilisma fica por fora da pauta e da ligadura.
        for (item, point) in row.items.iter().zip(&points) {
            let (Some(heads), Some((x, high))) = (item.notes(), point) else {
                continue;
            };
            if heads.iter().any(|h| h.quilisma) {
                let width = smufl::QUILISMA.bounds[2] / smufl::SPACE * S * 0.6;
                let curve = curves.iter().find(|(at, _)| at == x);
                let y = curve.map_or(*high, |(_, y)| *y).min(*high).min(0.0) - 0.3 * S;
                outline(&mut out, &smufl::QUILISMA, x - width / 2.0, y, 0.6);
                top = top.min(y - 0.6 * S);
            }
        }

        let above_size = LINE_GAP * 1.1 * style.above_size / 100.0;
        let chord_size = LINE_GAP * 1.1 * style.chord_size / 100.0;
        let has_chords = row.items.iter().any(|item| item.chord.is_some());
        let has_above = row.items.iter().any(|item| item.above.is_some());
        if has_above || has_chords {
            top -= 0.5 * S;
            for (item, x) in row.items.iter().zip(&row.x) {
                let mut x = *x;
                if let Some(chord) = &item.chord {
                    let target = chord.note.map_or_else(String::new, |i| {
                        format!(r#" data-chord-note="{i}""#)
                    });
                    put!(
                        out,
                        r#"<text data-chord="{}"{} x="{}" y="{}" font-family="{}" font-size="{}" fill="{}">{}</text>"#,
                        item.group, target, N(x), N(top), Family(notker::chords::FONT), N(chord_size), style.chord_color, Escaped(&chord.text)
                    );
                    x += text_width(&chord.text, chord_size, notker::chords::FONT) + chord_size * 0.45;
                }
                let Some((text, color)) = &item.above else { continue };
                put!(
                    out,
                    r#"<text x="{}" y="{}" font-family="{}" font-size="{}" font-style="italic" fill="{}">{}</text>"#,
                    N(x), N(top), Family(style.above_font), N(above_size),
                    color.as_deref().unwrap_or(&style.above_color), Escaped(text)
                );
            }
            top -= (if has_chords { chord_size } else { 0.0 }).max(if has_above { above_size } else { 0.0 }) * 0.8;
        }

        let lyrics = row.items.iter().any(|item| item.lyric.is_some());
        if lyrics {
            bottom =
                (bottom + 0.5 * S).max(5.0 * S) + self.text_size * 0.8 * style.text_gap / 100.0;
            self.lyrics(&mut out, row, bottom);
            bottom += self.text_size * 0.3;
        }
        if row.items.iter().any(|item| !item.translation.is_empty()) {
            bottom += self.text_size * 0.8;
            for (item, x) in row.items.iter().zip(&row.x) {
                if item.translation.is_empty() {
                    continue;
                }
                put!(
                    out,
                    r#"<text text-anchor="middle" x="{}" y="{}" font-size="{}" font-style="italic" fill="{}">{}</text>"#,
                    N(x + item.middle()),
                    N(bottom),
                    N(self.text_size * 0.8),
                    style.text_color,
                    Escaped(&item.translation)
                );
            }
            bottom += self.text_size * 0.25;
        }
        Placed {
            svg: out,
            ascent: -top,
            descent: bottom,
        }
    }

    fn lyrics(&self, out: &mut String, row: &Row, y: f64) {
        let color = &self.style.text_color;
        let texts: Vec<_> = row
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, item)| Some((i, item.lyric.as_ref()?, item.text()?)))
            .collect();
        let spans: Vec<_> = texts
            .iter()
            .map(|&(i, _, (left, right))| (row.x[i] + left, row.x[i] + right))
            .collect();
        let marks: Vec<_> = texts
            .iter()
            .zip(&spans)
            .filter(|((_, lyric, _), _)| !lyric.sung)
            .map(|(_, span)| *span)
            .collect();
        for (n, &(i, lyric, (left, right))) in texts.iter().enumerate() {
            let (left, right) = (row.x[i] + left, row.x[i] + right);
            if lyric.runs.iter().any(|run| run.tie.is_some()) {
                tied_lyric(
                    out,
                    &lyric.runs,
                    left,
                    y,
                    lyric.size,
                    lyric.color.as_deref().unwrap_or(color),
                    self.style,
                );
            } else {
                put!(
                    out,
                    r#"<text x="{}" y="{}" font-size="{}" fill="{}">"#,
                    N(left),
                    N(y),
                    N(lyric.size),
                    lyric.color.as_deref().unwrap_or(color)
                );
                lyric_spans(out, &lyric.runs, lyric.size, self.style);
                out.push_str("</text>");
            }
            let next = texts[n + 1..]
                .iter()
                .find(|(_, lyric, _)| lyric.sung)
                .map(|&(j, _, (left, _))| row.x[j] + left);
            if lyric.hyphen {
                self.hyphens(out, right, next.unwrap_or(row.end), &marks, y);
            } else if lyric.sung {
                let after = spans.iter().map(|s| s.0).find(|left| *left > right);
                self.extender(out, row, row.items[i].syllable, right, after, y);
            }
        }
        // O que ficou em aberto na pauta anterior segue até a próxima sílaba.
        let next = texts
            .iter()
            .find(|(_, lyric, _)| lyric.sung)
            .map(|&(j, _, (left, _))| row.x[j] + left);
        let from = row.start - 0.8 * S;
        match row.open {
            Open::Hyphen => self.hyphens(out, from, next.unwrap_or(row.end), &marks, y),
            Open::Extender => {
                let after = spans.first().map(|s| s.0);
                self.extender(out, row, row.items[0].syllable, from, after, y);
            }
            Open::No => (),
        }
    }

    /// Hífens entre duas sílabas, repetidos nos melismas longos.
    fn hyphens(&self, out: &mut String, from: f64, to: f64, spans: &[(f64, f64)], y: f64) {
        let count = ((to - from) / (12.0 * S)).round().max(1.0);
        for i in 0..count as usize {
            let x = from + (to - from) * (i as f64 + 0.5) / count;
            // Um asterisco no meio do melisma ocupa o lugar do hífen.
            if spans
                .iter()
                .any(|(a, b)| x > a - self.hyphen && x < b + self.hyphen)
            {
                continue;
            }
            put!(
                out,
                r#"<text x="{}" y="{}" text-anchor="middle" font-size="{}" fill="{}">-</text>"#,
                N(x),
                N(y),
                N(self.text_size),
                self.style.text_color
            );
        }
    }

    /// Linha depois da última sílaba da palavra, enquanto ela é cantada.
    fn extender(
        &self,
        out: &mut String,
        row: &Row,
        syllable: usize,
        from: f64,
        next: Option<f64>,
        y: f64,
    ) {
        let last = row
            .items
            .iter()
            .zip(&row.x)
            .rfind(|(item, _)| item.syllable == syllable && item.notes().is_some());
        let Some((_, x)) = last else { return };
        let from = from + 0.15 * self.text_size;
        let to = next.map_or(x + HEAD, |next| (x + HEAD).min(next - 0.3 * self.text_size));
        if to - from > 1.5 * S {
            let color = &self.style.text_color;
            self.line(out, (from, to), (y, y), color, 0.1 * S);
        }
    }
}

// Geometria em espaços de pauta, igual à camada SVG da notação quadrada.
fn maestro(out: &mut String, mark: &notker::maestro::Draft, x: f64, y: f64, unit: f64) {
    use notker::maestro::Shape;
    let color = &mark.color;
    if mark.validate().is_err() {
        return;
    }
    let pt = |p: [i32; 2]| {
        (
            f64::from(p[0]) * unit / 100.0,
            f64::from(p[1]) * unit / 100.0,
        )
    };
    put!(
        out,
        r#"<g data-maestro-mark="{}" transform="translate({} {})" pointer-events="none">"#,
        mark.note,
        N(x),
        N(y)
    );
    match &mark.shape {
        Shape::Circle => {
            let r = 0.9 * unit;
            let k = r * 0.55228475;
            put!(
                out,
                r#"<path d="M{} 0 C{} {} {} {} 0 {} C{} {} {} {} {} 0 C{} {} {} {} 0 {} C{} {} {} {} {} 0" fill="none" stroke="{}" stroke-width="{}"/>"#,
                N(r),
                N(r),
                N(k),
                N(k),
                N(r),
                N(r),
                N(-k),
                N(r),
                N(-r),
                N(k),
                N(-r),
                N(-r),
                N(-k),
                N(-k),
                N(-r),
                N(-r),
                N(k),
                N(-r),
                N(r),
                N(-k),
                N(r),
                color,
                N(unit * 0.14)
            );
        }
        Shape::Text { text, at } => {
            let (dx, dy) = pt(*at);
            put!(
                out,
                r#"<text x="{}" y="{}" font-style="italic" font-size="{}" fill="{}">{}</text>"#,
                N(dx),
                N(dy),
                N(unit * 1.35),
                color,
                Escaped(text)
            );
        }
        Shape::Draw { points } => {
            let mut d = String::new();
            for (i, p) in points.iter().enumerate() {
                let (dx, dy) = pt(*p);
                put!(d, "{}{} {} ", if i == 0 { "M" } else { "L" }, N(dx), N(dy));
            }
            put!(
                out,
                r#"<path d="{}" fill="none" stroke="{}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round"/>"#,
                d.trim(),
                color,
                N(unit * 0.14)
            );
        }
    }
    out.push_str("</g>");
}

/// Desenha a peça na pauta moderna. Com `paged`, devolve uma página A4 por
/// elemento `<svg>`; sem isso, um só, com a altura da peça.
pub fn render_modern(page: &Page, options: &Options, modern: &Modern, paged: bool) -> Vec<String> {
    render_modern_marked(page, options, modern, paged, &[])
}

pub fn render_modern_marked(
    page: &Page,
    options: &Options,
    modern: &Modern,
    paged: bool,
    marks: &[notker::maestro::Draft],
) -> Vec<String> {
    let style = &options.engraving;
    let width = 74.0 * LINE_GAP * 100.0 / style.scale;
    let margin = width * (20.0 / 210.0) * style.margin / 100.0;
    let text_size = LINE_GAP * 5.0 / 4.0 * style.text_size / 100.0;
    let (steps, signature) = fifths(modern.transpose, signature_of(page));
    let reader = Reader {
        page,
        style,
        modern,
        text_size,
        mm: width / 210.0,
    };
    let sheet = Sheet {
        style,
        modern,
        signature,
        left: margin,
        right: width - margin,
        text_size,
        hyphen: text_width("-", text_size, style.text_font),
        marks,
    };
    let mode_size = LINE_GAP * 1.1 * style.mode_size / 100.0;
    let mode = crate::layout::mode_label(page, style);
    let indent = if mode.is_empty() {
        0.0
    } else {
        text_width(&mode, mode_size, style.mode_font) + 0.6 * S
    };
    let items = reader.items(steps, signature);
    let rows = sheet.rows(items, indent);

    let paper = width * 297.0 / 210.0;
    let limit = paper - margin;
    let gap = 0.9 * LINE_GAP * style.system_gap / 100.0;
    let mut pages = vec![String::new()];
    let (lines, header) = headings(page, style, width - 2.0 * margin);
    for line in &lines {
        let (x, anchor, font, color) = match line.role {
            Role::Title => (width / 2.0, "middle", style.title_font, &style.title_color),
            Role::Subtitle => (
                width / 2.0,
                "middle",
                style.subtitle_font,
                &style.subtitle_color,
            ),
            Role::Commentary => (
                width - margin,
                "end",
                style.commentary_font,
                &style.commentary_color,
            ),
        };
        put!(
            pages[0],
            r#"<text x="{}" y="{}" text-anchor="{anchor}" font-family="{}" font-size="{}" fill="{color}">{}</text>"#,
            N(x),
            N(margin + line.y),
            Family(font),
            N(line.size),
            Escaped(&line.text)
        );
    }
    let mut y = margin + header;
    let mut fresh = true;
    for (i, row) in rows.iter().enumerate() {
        let placed = sheet.draw(
            row,
            (i == 0 && !mode.is_empty()).then_some((&*mode, mode_size)),
        );
        let mut origin = y + placed.ascent + if fresh { 0.0 } else { gap };
        if paged && !fresh && origin + placed.descent > limit {
            pages.push(String::new());
            origin = margin + placed.ascent;
        }
        fresh = false;
        let out = pages.last_mut().expect("há sempre uma página");
        put!(
            out,
            r#"<g transform="translate(0 {})">{}</g>"#,
            N(origin),
            placed.svg
        );
        y = origin + placed.descent;
    }
    if rows.is_empty() {
        put!(
            pages[0],
            r#"<text x="{}" y="{}" text-anchor="middle" font-size="{}">{}</text>"#,
            N(width / 2.0),
            N(y + 5.0 * LINE_GAP),
            N(text_size),
            crate::svg::EMPTY
        );
    }
    let height = if paged { paper } else { paper.max(y + margin) };
    let count = pages.len();
    let head = options.head();
    pages
        .iter()
        .enumerate()
        .map(|(i, body)| {
            let mut out = String::new();
            put!(
                out,
                r#"<svg xmlns="http://www.w3.org/2000/svg" role="img" aria-label="{} · notação moderna" width="{PAPER_WIDTH}" height="{}" viewBox="0 0 {} {}" font-family="{}" color="{}" fill="currentColor">{head}{body}"#,
                Escaped(&page.title),
                N(PAPER_WIDTH * height / width),
                N(width),
                N(height),
                Family(style.text_font),
                style.music_color
            );
            if count > 1 {
                put!(
                    out,
                    r#"<text x="{}" y="{}" text-anchor="middle" font-size="{}">{}</text>"#,
                    N(width / 2.0),
                    N(height - margin / 2.0),
                    N(LINE_GAP * 1.1),
                    i + 1
                );
            }
            out.push_str("</svg>");
            out
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use notker::document::Format as Source;

    fn page(notes: &str) -> Page {
        let document = Source::Gabc.parse(&format!("%%\n{notes}")).unwrap();
        Page::from(document.scores().next().unwrap())
    }

    /// Itens com a transposição dada.
    fn items(notes: &str, transpose: i32) -> Vec<Item> {
        let page = page(notes);
        let modern = Modern {
            transpose,
            ..Modern::default()
        };
        let (steps, signature) = fifths(transpose, signature_of(&page));
        let style = Engraving::default();
        let reader = Reader {
            page: &page,
            style: &style,
            modern: &modern,
            text_size: 100.0,
            mm: 1.0,
        };
        reader.items(steps, signature)
    }

    fn heads(items: &[Item]) -> Vec<&Head> {
        items.iter().filter_map(Item::notes).flatten().collect()
    }

    /// Notas por ligadura, só das que têm mais de uma.
    fn slurs(notes: &str) -> Vec<usize> {
        let items = items(notes, 0);
        let numbers: Vec<_> = items
            .iter()
            .filter(|i| i.notes().is_some())
            .map(|i| i.slur)
            .collect();
        numbers
            .chunk_by(|a, b| a == b)
            .map(<[usize]>::len)
            .filter(|n| *n > 1)
            .collect()
    }

    #[test]
    fn maestro_ink_is_optional_and_escaped() {
        use notker::maestro::{Draft, Shape};
        let score = notker::document::Format::Gabc
            .parse("%%\n(c4) A(gh) B(i) (::)")
            .unwrap();
        let page = Page::from(score.scores().next().unwrap());
        let options = Options::default();
        let marks = [
            Draft {
                note: 0,
                color: "#bd2525".into(),
                shape: Shape::Circle,
            },
            Draft {
                note: 1,
                color: "#2459b7".into(),
                shape: Shape::Text {
                    text: "<respire> & vá".into(),
                    at: [100, -200],
                },
            },
            Draft {
                note: 2,
                color: "#227749".into(),
                shape: Shape::Draw {
                    points: vec![[0, 0], [100, -100]],
                },
            },
        ];
        let clean = render_modern(&page, &options, &Modern::default(), true).join("");
        assert!(!clean.contains("data-maestro-mark="));
        let painted = render_modern_marked(
            &page,
            &options,
            &Modern {
                transpose: 2,
                ..Default::default()
            },
            true,
            &marks,
        )
        .join("");
        assert_eq!(painted.matches("data-maestro-mark=").count(), 3);
        assert!(painted.contains("&lt;respire&gt; &amp; vá"));
        assert!(
            painted.contains("#bd2525")
                && painted.contains("#2459b7")
                && painted.contains("#227749")
        );
    }
    fn svg(notes: &str, modern: &Modern) -> String {
        render_modern(&page(notes), &Options::default(), modern, false).concat()
    }

    #[test]
    fn labels_split_recitation_and_follow_the_target_note() {
        let music = items(r"(c4) A(gr[alt:\NotkerCifra{Dm7/A} Solo]grgrgr) (::)", 2);
        let item = music.iter().find(|item| item.chord.is_some()).unwrap();
        assert_eq!(item.notes().unwrap()[0].index, 1);
        let label = item.chord.as_ref().unwrap();
        assert_eq!(label.note, Some(1));
        assert_eq!(label.text, "Em7/B");
        assert_eq!(item.above.as_ref().unwrap().0, "Solo");
    }

    #[test]
    fn clefs_give_the_written_height() {
        // Dó na quarta linha, fá na terceira e a mesma nota depois de trocar de clave.
        for (notes, degrees) in [
            ("(c4) A(jdh)", vec![7, 1, 5]),
            ("(f3) A(hd)", vec![3, -1]),
            ("(c4) A(j) (c3) A(h)", vec![7, 7]),
        ] {
            let items = items(notes, 0);
            let found: Vec<_> = heads(&items).iter().map(|h| h.pitch.degree).collect();
            assert_eq!(found, degrees, "{notes}");
        }
    }

    #[test]
    fn transposing_moves_the_sound_and_the_signature() {
        for flat in [false, true] {
            let clef = if flat { "cb4" } else { "c4" };
            let notes = format!("({clef}) A(cdefghijklm)");
            let sound = |head: &Head| {
                let Pitch { degree, alter } = head.pitch;
                NATURAL[degree.rem_euclid(7) as usize] + 12 * degree.div_euclid(7) + alter
            };
            let original = items(&notes, 0);
            for n in -12..=12 {
                let moved = items(&notes, n);
                let (_, signature) = fifths(n, flat);
                assert!(signature.abs() <= 6, "{n}");
                for (a, b) in heads(&original).iter().zip(heads(&moved)) {
                    assert_eq!(sound(a) + n, sound(b), "{n}");
                    // Uma melodia sem acidentes continua sem eles em qualquer tom.
                    assert_eq!(b.accidental, None, "{n}");
                }
            }
        }
        assert_eq!(fifths(2, false).1, 2);
        assert_eq!(fifths(2, true).1, 1);
        assert_eq!(fifths(-1, true).1, 4);
    }

    #[test]
    fn accidentals_return_in_each_word_and_are_cancelled() {
        let items = items("(c4) A(ixii)ve(i) Ma(ixi)rí(h)a(::) a(i)", 0);
        let found: Vec<_> = heads(&items).iter().map(|h| h.accidental).collect();
        let flat = Some(-1);
        // Depois da barra dupla, o si volta a ser o da armadura.
        assert_eq!(found, [flat, None, None, flat, None, None]);
        let cancelled = super::tests::items("(c4) A(ixi) be(i)", 0);
        assert_eq!(heads(&cancelled)[1].accidental, Some(0));
    }

    #[test]
    fn slurs_follow_the_syllable_and_stop_at_larger_divisions() {
        for (notes, expected) in [
            ("(c4) A(g)ve(gh) Ma(ghi)", vec![2, 3]),
            ("(c4) A(gh,ij)", vec![4]),
            ("(c4) A(gh) (`) (ij)", vec![4]),
            ("(c4) A(gh;ij)", vec![2, 2]),
            ("(c4) A(gh) *(:) (ijk) (::)", vec![2, 3]),
            ("(c4) A(gsss)", vec![3]),
        ] {
            assert_eq!(slurs(notes), expected, "{notes}");
        }
    }

    #[test]
    fn signs_reach_every_note_they_were_written_for() {
        let items = items("(c4) A(ghg___) b(jk..) c(gr) d(h~) e(gwh) f(g')", 0);
        let heads = heads(&items);
        let signs = |f: fn(&Head) -> bool| -> Vec<usize> {
            heads.iter().filter(|h| f(h)).map(|h| h.index).collect()
        };
        assert_eq!(signs(|h| h.tenuto), [0, 1, 2]);
        assert_eq!(signs(|h| h.dot), [3, 4]);
        assert_eq!(signs(|h| h.hollow), [5]);
        assert_eq!(signs(|h| h.small), [6]);
        assert_eq!(signs(|h| h.quilisma), [7]);
        assert_eq!(signs(|h| h.ictus), [9]);
        let hidden = Modern {
            ictus: false,
            ..Modern::default()
        };
        let lines = |modern: &Modern| svg("(c4) A(g')", modern).matches("<line").count();
        assert_eq!(lines(&Modern::default()), lines(&hidden) + 1);
    }

    #[test]
    fn three_cavum_notes_become_one_recitation() {
        for (notes, expected) in [
            ("(c4) A(hrhrhr)", vec![2]),
            ("(c4) A(ghrhrhr) b(h)", vec![0, 2, 0]),
            ("(c4) A(hrhr)", vec![0, 0]),
            ("(c4) A(hrhrgr)", vec![0, 0, 0]),
            ("(c4) A(hhh)", vec![0, 0, 0]),
            ("(c4) A(hr) b(hr) c(hr)", vec![0, 0, 0]),
        ] {
            let items = items(notes, 0);
            let found: Vec<_> = heads(&items).iter().map(|h| h.recited.len()).collect();
            assert_eq!(found, expected, "{notes}");
        }
        // Todas as notas continuam no desenho, para o clique e a reprodução.
        let image = svg("(c4) Dó(hrhrhr)", &Modern::default());
        assert_eq!(image.matches("data-note").count(), 3);
        assert_eq!(image.matches("<g").count(), image.matches("</g>").count());
        assert!(slurs("(c4) A(hrhrhr)").is_empty());
        // A barra vem depois do texto recitado, por mais longo que ele seja.
        let bar = |text: &str| {
            let image = svg(&format!("(c4) {text}(hrhrhr) (:) b(h)"), &Modern::default());
            let group = image.split("data-group=\"1\"").nth(1).unwrap();
            let x = group
                .split("x1=\"")
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap();
            x.parse::<f64>().unwrap()
        };
        assert!(bar("Pai, afasta de mim este cálice") > bar("Pai") + 1000.0);
    }

    #[test]
    fn long_pieces_fill_the_width_without_leaving_the_page() {
        let source = "(c4) Al(ghgfghijh)le(g)lú(hihg,ghih)ia.(g.) (:) ".repeat(40);
        let page = page(&source);
        let options = Options::default();
        let pages = render_modern(&page, &options, &Modern::default(), true);
        assert!(pages.len() > 1);
        assert!(
            pages
                .iter()
                .all(|p| p.starts_with("<svg") && p.ends_with("</svg>"))
        );
        // Nenhuma nota some ou se repete entre as páginas.
        let all = pages.concat();
        let total = page
            .groups
            .iter()
            .flat_map(|g| &g.symbols)
            .filter(|s| matches!(s, Symbol::Note(_)))
            .count();
        assert_eq!(all.matches("data-note").count(), total);
        assert!(!all.contains("NaN") && !all.contains("inf"));
    }

    #[test]
    fn unusual_scores_still_draw() {
        for notes in [
            "",
            "(c4)",
            "(::)",
            "Texto()",
            "(c4) A(z) (Z) (g) (::)",
            "(c4) A(g)",
            "(c4) Umapalavramuitocompridaquenaocabenapautaumapalavramuitocompridaquenaocabenapauta(g) b(h)",
        ] {
            let image = svg(notes, &Modern::default());
            assert!(image.ends_with("</svg>"), "{notes}");
            assert!(!image.contains("NaN") && !image.contains("inf"), "{notes}");
        }
        let image = svg("(c4) A<alt><script></alt>(g)", &Modern::default());
        assert!(!image.contains("<script"));
    }

    #[test]
    fn options_are_checked() {
        let mut modern = Modern::default();
        modern.set("modern", "bass").unwrap();
        modern.set("transpose", "-5").unwrap();
        assert_eq!((modern.clef, modern.transpose), (ModernClef::Bass, -5));
        for (key, value) in [
            ("modern", "alto"),
            ("transpose", "13"),
            ("ictus", "sim"),
            ("outra", "1"),
        ] {
            assert!(modern.set(key, value).is_err(), "{key}={value}");
        }
    }
}
