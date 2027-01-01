//! Edições de sinais, figuras e sílabas iniciadas na pauta.
use crate::{
    clean::{Clean, clean, drop_empty, is_height},
    edit::{Edit, apply},
    editor::{Editor, HeaderChange, SharedEditor, View, update_metadata},
    lyrics::{LyricChange, change_lyrics},
    passage::remove_notes,
};
use notker::music::*;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Operation {
    Pattern {
        index: usize,
        template: String,
    },
    Overlay {
        index: usize,
        pitch: Option<char>,
    },
    Bracket {
        index: usize,
        kind: String,
        end: Option<usize>,
        mm: Option<u16>,
    },
    Nabc {
        group: usize,
        updates: Vec<NabcUpdate>,
    },
    InsertNabc {
        group: usize,
        segment: usize,
        layer: usize,
        code: String,
        split: Option<usize>,
    },
    AlignNabc {
        group: usize,
        left: usize,
        count: Option<usize>,
    },
    SplitNabc {
        index: usize,
    },
    Sign {
        group: usize,
        anchor: Option<usize>,
        after: bool,
        sign: String,
    },
    ReplaceSign {
        group: usize,
        ordinal: usize,
        sign: String,
    },
    ReplaceDivision {
        group: usize,
        ordinal: usize,
        sign: String,
    },
    RemoveSign {
        group: usize,
        ordinal: usize,
    },
    NoteExtra {
        index: usize,
        kind: String,
        value: String,
    },
    Comment {
        group: usize,
        comments: Vec<String>,
    },
    Split {
        group: usize,
        index: usize,
        left: String,
        right: String,
    },
    Join {
        group: usize,
    },
    Replace {
        index: usize,
        count: usize,
        figure: Edit,
    },
    Boundary {
        index: usize,
        sign: String,
    },
    Mark {
        index: usize,
        sign: String,
    },
    Clean {
        options: Clean,
    },
    /// Tira um sinal da nota, com o que dependa dele.
    EraseMark {
        index: usize,
        kind: String,
    },
    /// Troca a letra. Um grupo que fique vazio sai da peça.
    EraseText {
        group: usize,
        lyric: String,
    },
}

#[derive(Deserialize)]
pub struct NabcUpdate {
    segment: usize,
    layer: usize,
    value: String,
}

// Alterar nabc-lines muda a interpretação de cada barra vertical da peça.
// Complete os campos intermediários antes de gravar a música seguinte.
fn ensure_layers(score: &mut Score, required: usize) -> Result<(), String> {
    let lines = score.nabc_lines();
    if lines >= required {
        return Ok(());
    }
    let all = score.groups.iter().flat_map(|g| &g.segments);
    if all.clone().any(|s| s.nabc.len() > lines) {
        return Err(
            "Confira nabc-lines na aba Código antes de editar os campos existentes.".into(),
        );
    }
    if let Some(header) = score
        .headers
        .iter_mut()
        .rev()
        .find(|h| h.name == "nabc-lines")
    {
        header.value = required.to_string();
    } else {
        score.headers.push(Header {
            line: 1,
            name: "nabc-lines".into(),
            value: required.to_string(),
        });
    }
    for g in &mut score.groups {
        if let Some((_, prior)) = g.segments.split_last_mut() {
            for segment in prior {
                segment.nabc.resize(required, String::new());
            }
        }
    }
    Ok(())
}

fn update_nabc(score: &mut Score, group: usize, updates: Vec<NabcUpdate>) -> Result<(), String> {
    let target = score.groups.get(group).ok_or("Grupo inexistente.")?;
    let mut needed = 0;
    for update in &updates {
        if update.layer > 1 || update.segment >= target.segments.len() {
            return Err("Camada ou segmento NABC inexistente.".into());
        }
        if !update
            .value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "!/`<>~-+".contains(c))
        {
            return Err("Use apenas descritores NABC. Edite os separadores na aba Código.".into());
        }
        needed = needed.max(update.layer + 1);
    }
    ensure_layers(score, needed)?;
    for update in updates {
        let fields = &mut score.groups[group].segments[update.segment].nabc;
        if fields.len() <= update.layer {
            fields.resize(update.layer + 1, String::new());
        }
        fields[update.layer] = update.value;
    }
    Ok(())
}

// A divisão opcional e a inserção fazem parte da mesma revisão do editor.
fn insert_nabc(
    score: &mut Score,
    group: usize,
    mut segment: usize,
    layer: usize,
    code: String,
    split: Option<usize>,
) -> Result<(), String> {
    let target = score
        .groups
        .get(group)
        .and_then(|g| g.segments.get(segment))
        .ok_or("Segmento NABC inexistente.")?;
    if code.is_empty() || layer > 1 {
        return Err("Escolha uma camada e um neuma NABC.".into());
    }
    let mut value = String::new();
    if let Some(index) = split {
        let (g, s, _) = locate(score, index)?;
        if (g, s) != (group, segment) {
            return Err("A nota não pertence ao segmento escolhido.".into());
        }
        split_nabc(score, index)?;
        segment += 1;
    } else if let Some(before) = target.nabc.get(layer) {
        value.push_str(before);
    }
    value.push_str(&code);
    update_nabc(
        score,
        group,
        vec![NabcUpdate {
            segment,
            layer,
            value,
        }],
    )?;
    if split.is_some() {
        let target = &score.groups[group];
        if parse_staff_segments(&target.notation(), score.nabc_lines(), score.staff_lines())
            != target.segments
        {
            return Err("A divisão mudaria a leitura da música. Escolha outra nota.".into());
        }
    }
    Ok(())
}

fn split_nabc(score: &mut Score, index: usize) -> Result<(), String> {
    let (group, segment, offset) = locate(score, index)?;
    if !score.groups[group].segments[segment].events[..offset]
        .iter()
        .any(|e| e.note().is_some())
    {
        return Err("Essa nota já inicia um segmento.".into());
    }
    if score.nabc_lines() > 2 {
        return Err("Divida peças com mais de duas camadas na aba Código.".into());
    }
    ensure_layers(score, 1)?;
    let lines = score.nabc_lines();
    let segments = &mut score.groups[group].segments;
    let events = segments[segment].events.split_off(offset);
    segments[segment].nabc.resize(lines, String::new());
    let nabc = if segment + 1 < segments.len() {
        vec![String::new(); lines]
    } else {
        vec![]
    };
    segments.insert(segment + 1, Segment { events, nabc });
    Ok(())
}

// count é a quantidade de notas à esquerda da nova fronteira.
// Sem fronteira, reúna os campos de cada tradição na ordem de leitura.
fn align_nabc(
    score: &mut Score,
    group: usize,
    left: usize,
    count: Option<usize>,
) -> Result<(), String> {
    let lines = score.nabc_lines();
    if !(1..=2).contains(&lines) {
        return Err(
            "Confira nabc-lines na aba Código. O alinhamento requer uma ou duas camadas.".into(),
        );
    }
    let staff_lines = score.staff_lines();
    let target = score.groups.get_mut(group).ok_or("Grupo inexistente.")?;
    let mut next = target.clone();
    let Some([a, b, ..]) = next.segments.get_mut(left..) else {
        return Err("Escolha dois segmentos vizinhos na mesma sílaba.".into());
    };
    if a.nabc.len() != lines || b.nabc.len() > lines {
        return Err("Confira os campos NABC na aba Código.".into());
    }
    a.events.append(&mut b.events);
    if let Some(count) = count {
        let offset = a
            .events
            .iter()
            .enumerate()
            .filter(|(_, e)| e.note().is_some())
            .nth(count)
            .map(|(i, _)| i)
            .filter(|_| count > 0)
            .ok_or("Mantenha ao menos uma nota em cada segmento.")?;
        b.events = a.events.split_off(offset);
    } else {
        for (first, second) in a.nabc.iter_mut().zip(&b.nabc) {
            if !first.is_empty() && !second.is_empty() {
                first.push('/');
            }
            first.push_str(second);
        }
        next.segments.remove(left + 1);
    }
    // Alterar a fronteira pode juntar tokens antes separados pelo NABC.
    if parse_staff_segments(&next.notation(), lines, staff_lines) != next.segments {
        return Err(
            "A nova fronteira mudaria a leitura da música. Ajuste o GABC na aba Código.".into(),
        );
    }
    *target = next;
    Ok(())
}

fn locate(score: &Score, mut index: usize) -> Result<(usize, usize, usize), String> {
    for (g, group) in score.groups.iter().enumerate() {
        for (s, segment) in group.segments.iter().enumerate() {
            for (n, event) in segment.events.iter().enumerate() {
                if event.note().is_some() {
                    if index == 0 {
                        return Ok((g, s, n));
                    }
                    index -= 1;
                }
            }
        }
    }
    Err("Nota inexistente.".into())
}

pub fn control(event: &Event) -> bool {
    matches!(
        event,
        Event::Division(_)
            | Event::Accidental { .. }
            | Event::Custos(_)
            | Event::Break { .. }
            | Event::Clef(Clef {
                secondary: false,
                ..
            })
    )
}

type Place = (usize, usize, usize);

/// A quebra entre a última nota antes do grupo `cut` e a primeira nota a partir dele.
/// O segundo valor diz se há uma barra entre a quebra e `cut`.
fn break_between_notes(score: &Score, cut: usize) -> Option<(Place, bool)> {
    let events: Vec<(Place, &Event)> = score
        .groups
        .iter()
        .enumerate()
        .flat_map(|(g, group)| {
            group.segments.iter().enumerate().flat_map(move |(s, segment)| {
                let events = segment.events.iter().enumerate();
                events.map(move |(e, event)| ((g, s, e), event))
            })
        })
        .collect();
    let (before, after) = events.split_at(events.partition_point(|((g, ..), _)| *g < cut));
    let silent = |(_, event): &&(Place, &Event)| event.note().is_none();
    let mut bar = false;
    for (place, event) in before.iter().rev().take_while(silent) {
        match event {
            Event::Break { .. } => return Some((*place, bar)),
            Event::Division(_) => bar = true,
            _ => (),
        }
    }
    after
        .iter()
        .take_while(silent)
        .find(|(_, event)| matches!(event, Event::Break { .. }))
        .map(|(place, _)| (*place, false))
}

/// Onde a música recomeça depois de uma sílaba. As barras e os textos sem nota que a
/// seguem ficam com ela: a frase termina com a divisão, em vez de começar com uma.
fn next_music(score: &Score, from: usize) -> usize {
    let starts = |group: &Group| {
        let has = |test: fn(&Event) -> bool| {
            group.segments.iter().flat_map(|s| &s.events).any(test)
        };
        has(|e| e.note().is_some())
            || has(|e| matches!(e, Event::Clef(_))) && !has(|e| matches!(e, Event::Division(_)))
    };
    let rest = score.groups.iter().skip(from);
    from + rest.take_while(|group| !starts(group)).count()
}

/// A mesma validação vale para inserir e substituir um sinal escrito.
fn checked_sign(score: &Score, sign: &str) -> Result<Event, String> {
    let mut parsed = parse_events(sign);
    if parsed.len() != 1 || !control(&parsed[0]) {
        return Err("Sinal inválido.".into());
    }
    let event = parsed.remove(0);
    if let Event::Accidental { position, .. } | Event::Custos(Custos::Manual(position)) = &event
        && position.step(0, score.staff_lines()).is_none()
    {
        return Err("Altura do sinal fora da pauta.".into());
    }
    if let Event::Clef(clef) = &event
        && !clef.valid_on_staff(score.staff_lines())
    {
        return Err("Linha de clave inválida.".into());
    }
    Ok(event)
}

/// Substitui somente o controle da mesma categoria, no lugar já escrito.
fn replace_control(
    score: &mut Score, group: usize, ordinal: usize, replacement: Event,
) -> Result<(), String> {
    let event = score
        .groups
        .get_mut(group)
        .ok_or("Grupo inexistente.")?
        .segments
        .iter_mut()
        .flat_map(|segment| &mut segment.events)
        .filter(|event| control(event))
        .nth(ordinal)
        .ok_or("Sinal inexistente.")?;
    if std::mem::discriminant(event) != std::mem::discriminant(&replacement) {
        return Err("Sinal inválido.".into());
    }
    *event = replacement;
    Ok(())
}

fn sign_at(
    score: &mut Score,
    group: usize,
    anchor: Option<usize>,
    after: bool,
    sign: String,
) -> Result<(), String> {
    let event = checked_sign(score, &sign)?;
    let (s, n) = if let Some(index) = anchor {
        let (g, s, n) = locate(score, index)?;
        if group != g {
            return Err("O destino da inserção mudou.".into());
        }
        (s, n + usize::from(after))
    } else {
        if group == score.groups.len() {
            score.groups.push(Group {
                comments: vec![],
                line: 1,
                before: Boundary::Word,
                lyric: None,
                segments: vec![Segment::default()],
            });
        }
        (0, 0)
    };
    let target = score.groups.get(group).ok_or("Grupo inexistente.")?;
    let before = s == 0 && n == 0;
    if matches!(event, Event::Break { .. }) {
        let last = target.segments.len() == s + 1
            && target.segments[s].events[n..]
                .iter()
                .all(|e| e.note().is_none());
        if !before && !last {
            return Err("Insira a quebra entre duas sílabas.".into());
        }
        let mut cut = if before {
            group
        } else {
            next_music(score, group + 1)
        };
        let has_notes = |items: &[Group]| {
            items
                .iter()
                .flat_map(|g| &g.segments)
                .flat_map(|s| &s.events)
                .any(|e| e.note().is_some())
        };
        if !has_notes(&score.groups[..cut]) || !has_notes(&score.groups[cut..]) {
            return Err("A quebra precisa ter música dos dois lados.".into());
        }
        // A quebra existente pode estar em um grupo próprio, como em "son.(g) (z)".
        // Entre as duas notas vizinhas cabe só uma: o outro tipo toma o lugar dela.
        // Uma quebra escrita antes da barra passa para depois dela.
        if let Some(((g, s, e), bar)) = break_between_notes(score, cut) {
            let events = &mut score.groups[g].segments[s].events;
            if !bar {
                if events[e] == event {
                    return Err("Já existe uma quebra neste ponto.".into());
                }
                events[e] = event;
                return Ok(());
            }
            events.remove(e);
            if drop_empty(score, g) {
                cut -= 1;
            }
        }
        let previous = &mut score.groups[cut - 1];
        if previous.segments.is_empty() {
            previous.segments.push(Segment::default())
        }
        let events = &mut previous.segments.last_mut().unwrap().events;
        events.push(event);
        return Ok(());
    }
    // Uma clave na abertura da sílaba substitui a clave imediatamente anterior.
    if before
        && group > 0
        && matches!(event, Event::Clef(_))
        && let Some(prev) = score.groups[group - 1]
            .segments
            .last_mut()
            .and_then(|s| s.events.last_mut())
        && matches!(
            prev,
            Event::Clef(Clef {
                secondary: false,
                ..
            })
        )
    {
        *prev = event;
        return Ok(());
    }
    let segments = &mut score.groups[group].segments;
    if segments.is_empty() {
        segments.push(Segment::default())
    }
    let events = &mut segments[s].events;
    if matches!(event, Event::Clef(_))
        && n > 0
        && matches!(
            events[n - 1],
            Event::Clef(Clef {
                secondary: false,
                ..
            })
        )
    {
        events[n - 1] = event;
    } else {
        events.insert(n, event);
    }
    Ok(())
}

pub(crate) fn mark(note: &mut Note, sign: &str) -> Result<(), String> {
    match sign {
        ".." => {
            let count = note
                .marks
                .iter()
                .filter(|m| matches!(m, Mark::Mora(_)))
                .count();
            note.marks.retain(|m| !matches!(m, Mark::Mora(_)));
            if count != 2 {
                note.marks.extend(vec![Mark::Mora(Placement::Auto); 2]);
            }
        }
        "r" | "r0" => {
            let next = if sign == "r" {
                Mark::Cavum
            } else {
                Mark::Special(0)
            };
            let remove = note.marks.contains(&next);
            note.marks
                .retain(|m| !matches!(m, Mark::Cavum | Mark::Special(0)));
            if !remove {
                note.marks.push(next);
            }
        }
        "r1" | "r2" | "r3" | "r4" | "r5" => {
            let next = Mark::Special(sign.as_bytes()[1] - b'0');
            let remove = note.marks.contains(&next);
            note.marks.retain(|m| !matches!(m, Mark::Special(1..=5)));
            if !remove {
                note.marks.push(next);
            }
        }
        "-" => {
            if note.onset == Onset::Fused {
                return Err("Remova primeiro a fusão explícita.".into());
            }
            note.onset = if note.onset == Onset::InitioDebilis {
                Onset::Normal
            } else {
                Onset::InitioDebilis
            };
        }
        "~" | "<" | ">" | "normal" => {
            note.marks.retain(|m| {
                !matches!(
                    m,
                    Mark::Deminutus | Mark::AuctusAscending | Mark::AuctusDescending
                )
            });
            if sign != "normal" {
                note.marks.push(match sign {
                    "~" => Mark::Deminutus,
                    "<" => Mark::AuctusAscending,
                    _ => Mark::AuctusDescending,
                });
                if note.liquescence().is_none() {
                    return Err("Terminação incompatível com a forma da nota.".into());
                }
            }
        }
        "0" | "1" | "2" | "auto" => {
            if !matches!(
                note.shape,
                Shape::Oriscus | Shape::OriscusScapus | Shape::Inclinatum
            ) || (sign == "2" && note.shape != Shape::Inclinatum)
            {
                return Err("Orientação incompatível com a forma da nota.".into());
            }
            note.marks.retain(|m| !matches!(m, Mark::Orientation(_)));
            if sign != "auto" {
                note.marks
                    .insert(0, Mark::Orientation(sign.as_bytes()[0] - b'0'))
            }
        }
        _ => return Err("Sinal desconhecido.".into()),
    }
    Ok(())
}

pub(crate) fn erase_mark(score: &mut Score, index: usize, kind: &str) -> Result<(), String> {
    let (g, s, n) = locate(score, index)?;
    let events = &mut score.groups[g].segments[s].events;
    let Event::Note(note) = &mut events[n] else {
        return Err("Nota inexistente.".into());
    };
    let before = note.marks.len();
    note.marks.retain(|m| match kind {
        "mora" => !matches!(m, Mark::Mora(_)),
        "vertical" => !matches!(m, Mark::VerticalEpisema(_)),
        "horizontal" => !matches!(m, Mark::HorizontalEpisema(_)),
        "special" => !matches!(m, Mark::Special(1..=5)),
        _ => true,
    });
    if note.marks.len() == before {
        return Err("A nota não tem esse sinal.".into());
    }
    if kind == "horizontal" {
        // A altura ajustada à mão não faz sentido sem o episema.
        let end = events[n + 1..]
            .iter()
            .position(|e| !matches!(e, Event::Directive(_)))
            .map_or(events.len(), |i| n + 1 + i);
        let mut i = n + 1;
        for _ in n + 1..end {
            if is_height(&events[i]) {
                events.remove(i);
            } else {
                i += 1;
            }
        }
    }
    Ok(())
}

fn boundary(events: &mut Vec<Event>, n: usize, sign: &str) -> Result<(), String> {
    let gap = matches!(events.get(n+1),Some(Event::Space(s)) if matches!(s.as_str(),"!"|"/"|"//"));
    let next = n + 1 + usize::from(gap);
    let Some(Event::Note(right)) = events.get_mut(next) else {
        return Err("Escolha duas notas vizinhas do mesmo segmento.".into());
    };
    if right.onset == Onset::InitioDebilis && sign == "@" {
        return Err("Retire o initio debilis da segunda nota.".into());
    }
    if right.onset == Onset::Fused {
        right.onset = Onset::Normal
    }
    match sign {
        "@" => right.onset = Onset::Fused,
        "" | "!" | "/" | "//" => (),
        _ => return Err("Separação inválida.".into()),
    }
    if gap {
        events.remove(n + 1);
    }
    if matches!(sign, "!" | "/" | "//") {
        events.insert(n + 1, Event::Space(sign.into()))
    }
    Ok(())
}

fn replace(
    events: &mut Vec<Event>,
    n: usize,
    count: usize,
    figure: Edit,
    lines: u8,
) -> Result<(), String> {
    if !matches!(
        figure,
        Edit::Pes
            | Edit::Clivis
            | Edit::Torculus
            | Edit::Porrectus
            | Edit::Scandicus
            | Edit::Climacus
    ) || count == 0
        || count > events.len() - n
        || events[n..n + count].iter().any(|e| e.note().is_none())
    {
        return Err("Selecione uma figura contínua.".into());
    }
    let mut new = vec![events[n].clone()];
    apply(&mut new, 0, figure, lines)?;
    // Sinais rítmicos acompanham a ordem das notas e a liquescência permanece na cauda.
    let tail = events[n + count - 1].note().unwrap().liquescence();
    for (old, event) in events[n..n + count].iter().zip(&mut new) {
        if let Event::Note(note) = event {
            note.marks = old
                .note()
                .unwrap()
                .marks
                .iter()
                .filter(|m| {
                    !matches!(
                        m,
                        Mark::Orientation(_)
                            | Mark::Deminutus
                            | Mark::AuctusAscending
                            | Mark::AuctusDescending
                    )
                })
                .cloned()
                .collect();
        }
    }
    if let (Some(tail), Some(Event::Note(last))) = (tail, new.last_mut()) {
        last.marks.push(match tail {
            Liquescence::Deminutus => Mark::Deminutus,
            Liquescence::AuctusAscending => Mark::AuctusAscending,
            Liquescence::AuctusDescending => Mark::AuctusDescending,
        });
    }
    events.splice(n..n + count, new);
    Ok(())
}

// Os modelos têm intervalos relativos. Não aceite diretivas ou novas sílabas
// como parte de uma figura, nem atravesse a fronteira de um segmento NABC.
fn pattern(events: &mut Vec<Event>, n: usize, template: &str, lines: u8) -> Result<(), String> {
    if template.len() > 32 || !template.is_ascii() {
        return Err("Modelo de neuma inválido.".into());
    }
    let mut pattern = parse_events(template);
    let old = events[n].note().unwrap();
    let start = pattern
        .first()
        .and_then(Event::note)
        .ok_or("Modelo sem nota inicial.")?;
    let delta = old.position.index() as i8 - start.position.index() as i8;
    for event in &mut pattern {
        match event {
            Event::Note(note) => {
                note.position = note
                    .position
                    .step(delta, lines)
                    .ok_or("O neuma ultrapassa os limites da pauta.")?;
            }
            Event::Space(gap) if matches!(gap.as_str(), "!" | "/" | "//") => (),
            _ => return Err("Modelo de neuma inválido.".into()),
        }
    }
    if pattern.len() < 2 || pattern.last().and_then(Event::note).is_none() {
        return Err("Modelo incompleto.".into());
    }
    if let Event::Note(head) = &mut pattern[0] {
        head.onset = old.onset;
        for mark in &old.marks {
            if matches!(
                mark,
                Mark::Mora(_)
                    | Mark::VerticalEpisema(_)
                    | Mark::HorizontalEpisema(_)
                    | Mark::ChoralSign(_)
                    | Mark::NabcChoralSign(_)
            ) && !head
                .marks
                .iter()
                .any(|m| std::mem::discriminant(m) == std::mem::discriminant(mark))
            {
                head.marks.push(mark.clone());
            }
        }
    }
    events.splice(n..=n, pattern);
    Ok(())
}

fn voice_pair(events: &[Event]) -> bool {
    matches!(events, [Event::Opaque(a),Event::Note(_), Event::Opaque(b),Event::Note(_)] if a=="{" && b=="}")
}

fn arc_args(event: &Event) -> Option<(&str, &str)> {
    let Event::Directive(text) = event else {
        return None;
    };
    let (prefix, args) = text.split_once(':')?;
    matches!(prefix, "[ob" | "[ocb" | "[ocba").then_some((prefix, args))
}

// Uma edição parcial (inclusive de passagem) não pode deixar uma voz sem
// apoio, nem separar a diretiva de uma nota ou perder o outro extremo.
pub(crate) fn check_pairs(score: &Score) -> Result<(), String> {
    let mut pending = None;
    for segment in score.groups.iter().flat_map(|g| &g.segments) {
        let events = &segment.events;
        for (i, event) in events.iter().enumerate() {
            if let Event::Opaque(token) = event {
                let start = match token.as_str() {
                    "{" => Some(i),
                    "}" => i.checked_sub(2),
                    _ => continue,
                };
                if !start
                    .and_then(|n| events.get(n..n + 4))
                    .is_some_and(voice_pair)
                {
                    return Err("Remova a voz sobreposta antes de separar as notas.".into());
                }
            }
            if let Some((prefix, args)) = arc_args(event) {
                if i == 0 || events[i - 1].note().is_none() {
                    return Err(
                        "Remova o arco antes de apagar ou separar sua nota de apoio.".into(),
                    );
                }
                if args.ends_with("{]") {
                    if pending.replace(prefix).is_some() {
                        return Err(
                            "Os arcos de comprimento variável não podem se sobrepor.".into()
                        );
                    }
                } else if args.ends_with("}]") && pending.take() != Some(prefix) {
                    return Err("Inclua o início do arco na edição.".into());
                }
            }
        }
    }
    if pending.is_some() {
        return Err("Inclua o fim do arco na edição.".into());
    }
    Ok(())
}

fn overlay(score: &mut Score, index: usize, pitch: Option<char>) -> Result<(), String> {
    let (g, s, n) = locate(score, index)?;
    let lines = score.staff_lines();
    let events = &mut score.groups[g].segments[s].events;
    if pitch.is_none() {
        let from = if n > 0 && events.get(n - 1..n + 3).is_some_and(voice_pair) {
            n - 1
        } else if n >= 3 && voice_pair(&events[n - 3..=n]) {
            n - 3
        } else {
            return Err("Selecione uma das vozes sobrepostas.".into());
        };
        events.drain(from..from + 3);
        return Ok(());
    }
    let position = pitch
        .and_then(StaffPosition::from_letter)
        .and_then(|p| p.step(0, lines))
        .ok_or("Altura inválida.")?;
    if events
        .get(n.wrapping_sub(1))
        .is_some_and(|e| matches!(e,Event::Opaque(v) if v=="{" || v=="}"))
    {
        return Err("Remova a sobreposição existente antes de criar outra.".into());
    }
    let Event::Note(note) = &mut events[n] else {
        unreachable!()
    };
    if note.position == position || note.shape != Shape::Punctum {
        return Err("Escolha um punctum e outra altura para a segunda voz.".into());
    }
    note.marks
        .retain(|m| !matches!(m, Mark::Cavum | Mark::Special(0)));
    note.marks.insert(0, Mark::Cavum);
    events.splice(n..n, parse_events(&format!("{{{}r}}", position.letter())));
    Ok(())
}

fn bracket(
    score: &mut Score,
    index: usize,
    kind: &str,
    end: Option<usize>,
    mm: Option<u16>,
) -> Result<(), String> {
    let (g, s, n) = locate(score, index)?;
    if kind == "remove" {
        let directive = score.groups[g].segments[s]
            .events
            .get(n + 1)
            .and_then(|e| {
                if let Event::Directive(t) = e {
                    Some(t.clone())
                } else {
                    None
                }
            })
            .ok_or("Selecione o início do arco.")?;
        let (prefix, args) = directive.split_once(':').ok_or("Arco inválido.")?;
        if !matches!(prefix, "[ob" | "[ocb" | "[ocba")
            || !(args.contains(';') || args.ends_with("{]"))
        {
            return Err("Selecione o início do arco.".into());
        }
        if args.ends_with("{]") {
            let closing = format!("{prefix}:");
            'search: for (gi, group) in score.groups.iter_mut().enumerate().skip(g) {
                for (si, seg) in
                    group
                        .segments
                        .iter_mut()
                        .enumerate()
                        .skip(if gi == g { s } else { 0 })
                {
                    let from = if gi == g && si == s { n + 2 } else { 0 };
                    if let Some(off) = seg.events[from..].iter().position(|e| {
                        matches!(e, Event::Directive(t) if t.starts_with(&closing) && t.ends_with("}]"))
                    }) {
                        seg.events.remove(from + off);
                        break 'search;
                    }
                }
            }
        }
        score.groups[g].segments[s].events.remove(n + 1);
        return Ok(());
    }
    if !matches!(kind, "ob" | "ocb" | "ocba") {
        return Err("Tipo de arco inválido.".into());
    }
    if score.groups[g].segments[s]
        .events
        .get(n + 1)
        .and_then(arc_args)
        .is_some()
    {
        return Err("Já existe um arco nesta nota.".into());
    }
    let opening = match (end, mm) {
        (None, Some(length @ 1..=210)) => format!("[{kind}:1;{length}mm]"),
        (Some(last), None) if last > index => {
            let (eg, es, en) = locate(score, last)?;
            let mut open = false;
            let mut pos = 0;
            for e in score.events() {
                if e.note().is_some() {
                    if (index..=last).contains(&pos) && open {
                        return Err("Os arcos não podem se sobrepor.".into());
                    }
                    pos += 1;
                } else if let Some((_, args)) = arc_args(e) {
                    if (index + 1..=last + 1).contains(&pos) {
                        return Err("O intervalo já contém um arco.".into());
                    }
                    if args.ends_with("{]") || args.ends_with("}]") {
                        open = args.ends_with("{]");
                    }
                }
            }
            score.groups[eg].segments[es]
                .events
                .insert(en + 1, Event::Directive(format!("[{kind}:0}}]")));
            format!("[{kind}:1{{]")
        }
        _ => return Err("Escolha a nota final ou um comprimento de 1 a 210 mm.".into()),
    };
    score.groups[g].segments[s]
        .events
        .insert(n + 1, Event::Directive(opening));
    Ok(())
}

/// Uma diretiva [alt:…] vale para a próxima nota. Ao criar, escreva-a
/// logo depois da nota anterior, antes de espaços como / que o Gregorio
/// não aceita imediatamente antes de [alt:…].
fn edit_above(
    group: &mut Group,
    segment: usize,
    n: usize,
    chord: bool,
    value: &str,
) -> Result<(), String> {
    use notker::chords::{annotation, directive_text, note_annotations, with_symbol};
    let index = group.segments[..segment]
        .iter()
        .flat_map(|s| &s.events)
        .chain(&group.segments[segment].events[..n])
        .filter(|e| e.note().is_some())
        .count();
    let directives = note_annotations(group)
        .nth(index)
        .ok_or("Nota inexistente.")?;
    let (s, i, source) = match directives.as_slice() {
        [] => {
            let events = &group.segments[segment].events;
            let start = events[..n]
                .iter()
                .rposition(|e| e.note().is_some())
                .map_or(0, |i| i + 1);
            let offset = events[start..n]
                .iter()
                .take_while(|e| arc_args(e).is_some())
                .count();
            (segment, start + offset, "")
        }
        [directive] => (directive.segment, directive.event, directive.text),
        _ => {
            return Err(
                "Há várias diretivas deste tipo. Edite-as individualmente em Código.".into(),
            );
        }
    };
    let body = if chord {
        with_symbol(source, value, true)?
    } else {
        let rubric = if value.is_empty() {
            ""
        } else {
            directive_text(value)
                .filter(|t| {
                    !t.trim().is_empty()
                        && !t.contains(['[', ']', '%', '|', '<', '>', '$', '(', ')', '\n', '\r'])
                        && !t.contains(notker::chords::MACRO)
                })
                .ok_or("Valor de gravura inválido.")?
        };
        if let Some(a) = annotation(source) {
            if rubric.is_empty() {
                a.prefix.into()
            } else {
                format!("{} {rubric}", a.prefix)
            }
        } else if source.contains(notker::chords::MACRO) {
            return Err("Macro de cifra inválida; edite-a em Código.".into());
        } else {
            rubric.to_owned()
        }
    };
    let end = if directives.is_empty() { i } else { i + 1 };
    let replacement = (!body.is_empty()).then(|| Event::Directive(format!("[alt:{body}]")));
    group.segments[s].events.splice(i..end, replacement);
    Ok(())
}

// As diretivas fixas e os espaços são eventos independentes, ligados à
// nota anterior. Não modifique arcos, fusões ou linhas de extensão variável.
fn note_extra(score: &mut Score, index: usize, kind: &str, value: &str) -> Result<(), String> {
    let (g, s, n) = locate(score, index)?;
    if matches!(kind, "above" | "chord") {
        return edit_above(&mut score.groups[g], s, n, kind == "chord", value);
    }
    let events = &mut score.groups[g].segments[s].events;
    if matches!(kind, "choral" | "nabcChoral") {
        let is_nabc = kind == "nabcChoral";
        let prefix = if is_nabc { "[cn:" } else { "[cs:" };
        let mark = if value.is_empty() {
            None
        } else {
            let text = value
                .strip_prefix(prefix)
                .and_then(|v| v.strip_suffix(']'))
                .filter(|v| {
                    !v.is_empty() && !v.contains(['[', ']', '%', '\r', '\n', '(', ')', '|', '$'])
                })
                .ok_or("Sinal coral inválido.")?;
            if is_nabc
                && !text
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "!/`<>~-+".contains(c))
            {
                return Err("Use apenas descritores NABC no sinal coral.".into());
            }
            Some(if is_nabc {
                Mark::NabcChoralSign(text.into())
            } else {
                Mark::ChoralSign(text.into())
            })
        };
        let Event::Note(note) = &mut events[n] else {
            return Err("Nota inexistente.".into());
        };
        let matching = |m: &Mark| {
            if is_nabc {
                matches!(m, Mark::NabcChoralSign(_))
            } else {
                matches!(m, Mark::ChoralSign(_))
            }
        };
        let positions: Vec<_> = note
            .marks
            .iter()
            .enumerate()
            .filter_map(|(i, m)| matching(m).then_some(i))
            .collect();
        if positions.len() > 1 {
            return Err("Edite múltiplos sinais em Código.".into());
        }
        if let Some(&i) = positions.first() {
            if let Some(mark) = mark {
                note.marks[i] = mark;
            } else {
                note.marks.remove(i);
            }
        } else if let Some(mark) = mark {
            note.marks.push(mark);
        }
        return Ok(());
    }
    let matches_kind = |event: &Event| match (kind, event) {
        ("ledger", Event::Directive(t)) => {
            (t.starts_with("[oll:") || t.starts_with("[ull:")) && !t.contains(['{', '}'])
        }
        ("space", Event::Space(_)) => true,
        _ => false,
    };
    let event = if value.is_empty() {
        None
    } else {
        let parsed = parse_events(value);
        if parsed.len() != 1 || !matches_kind(&parsed[0]) || parsed[0].to_string() != value {
            return Err("Diretiva inválida.".into());
        }
        let valid = match kind {
            "ledger" => {
                value.ends_with(']')
                    && value[5..value.len() - 1]
                        .split_once(';')
                        .is_some_and(|(left, right)| {
                            let length = |v: &str| {
                                v.strip_suffix("mm")
                                    .and_then(|n| n.parse::<f32>().ok())
                                    .is_some_and(|n| (0.0..=30.0).contains(&n))
                            };
                            (matches!(left, "0" | "1") || length(left)) && length(right)
                        })
            }
            "space" => {
                let raw = value.strip_prefix('!').unwrap_or(value);
                matches!(raw, "" | "/" | "//" | "/0" | "/!" | " ")
                    || raw
                        .strip_prefix("/[")
                        .and_then(|s| s.strip_suffix(']'))
                        .and_then(|s| s.parse::<f32>().ok())
                        .is_some_and(|n| (-10.0..=10.0).contains(&n))
            }
            _ => false,
        };
        if !valid {
            return Err("Valor de gravura inválido.".into());
        }
        Some(parsed.into_iter().next().unwrap())
    };
    if !matches!(kind, "ledger" | "space") {
        return Err("Tipo de diretiva desconhecido.".into());
    }
    // Preserve a diretiva de arco que precisa estar imediatamente após a nota.
    let mut end = n + 1;
    while end < events.len() && matches!(events[end], Event::Directive(_) | Event::Space(_)) {
        // Um delimitador de fusão não pertence a esta nota.
        if matches!(&events[end], Event::Directive(t) if matches!(t.as_str(), "@[" | "]" | "[[" | "]]" | "<nlba>" | "</nlba>"))
        {
            break;
        }
        end += 1;
    }
    let existing: Vec<_> = (n + 1..end).filter(|&i| matches_kind(&events[i])).collect();
    if existing.len() > 1 {
        return Err("Há várias diretivas deste tipo. Edite-as individualmente em Código.".into());
    }
    if let Some(&i) = existing.first() {
        if let Some(event) = event {
            events[i] = event;
        } else {
            events.remove(i);
        }
    } else if let Some(event) = event {
        events.insert(end, event);
    }
    Ok(())
}

fn change(score: &mut Score, op: Operation) -> Result<(), String> {
    match op {
        Operation::Pattern { index, template } => {
            let (g, s, n) = locate(score, index)?;
            let lines = score.staff_lines();
            pattern(&mut score.groups[g].segments[s].events, n, &template, lines)?;
        }
        Operation::Overlay { index, pitch } => overlay(score, index, pitch)?,
        Operation::Bracket {
            index,
            kind,
            end,
            mm,
        } => bracket(score, index, &kind, end, mm)?,

        Operation::Nabc { group, updates } => update_nabc(score, group, updates)?,
        Operation::InsertNabc {
            group,
            segment,
            layer,
            code,
            split,
        } => insert_nabc(score, group, segment, layer, code, split)?,
        Operation::SplitNabc { index } => split_nabc(score, index)?,
        Operation::AlignNabc { group, left, count } => align_nabc(score, group, left, count)?,
        Operation::Sign {
            group,
            anchor,
            after,
            sign,
        } => sign_at(score, group, anchor, after, sign)?,
        Operation::ReplaceSign {
            group,
            ordinal,
            sign,
        } => {
            let replacement = checked_sign(score, &sign)?;
            replace_control(score, group, ordinal, replacement)?;
        }
        Operation::ReplaceDivision {
            group,
            ordinal,
            sign,
        } => {
            let replacement = checked_sign(score, &sign)?;
            if !matches!(replacement, Event::Division(_)) {
                return Err("Divisão inválida.".into());
            }
            replace_control(score, group, ordinal, replacement)?;
        }
        Operation::RemoveSign { group, mut ordinal } => {
            let g = score.groups.get_mut(group).ok_or("Grupo inexistente.")?;
            for seg in &mut g.segments {
                for i in 0..seg.events.len() {
                    if control(&seg.events[i]) {
                        if ordinal == 0 {
                            seg.events.remove(i);
                            if g.lyric.is_none()
                                && g.comments.is_empty()
                                && !g.has_nabc()
                                && g.segments.iter().all(|s| s.events.is_empty())
                            {
                                score.groups.remove(group);
                            }
                            return Ok(());
                        }
                        ordinal -= 1;
                    }
                }
            }
            return Err("Sinal inexistente.".into());
        }
        Operation::NoteExtra { index, kind, value } => note_extra(score, index, &kind, &value)?,
        Operation::Comment { group, comments } => {
            let g = score.groups.get_mut(group).ok_or("Grupo inexistente.")?;
            g.comments = comments
                .into_iter()
                .filter(|s| !s.trim().is_empty())
                .map(|text| Comment { line: g.line, text })
                .collect();
        }
        Operation::Split {
            group,
            index,
            left,
            right,
        } => {
            let (g, s, n) = locate(score, index)?;
            if group != g || s != 0 || left.is_empty() || right.is_empty() {
                return Err("Preencha as duas sílabas.".into());
            }
            let source = &mut score.groups[g];
            if source.has_nabc()
                || source.segments.len() != 1
                || !source.segments[0].events[..n]
                    .iter()
                    .any(|e| e.note().is_some())
                || source.segments[0]
                    .events
                    .iter()
                    .any(|e| matches!(e, Event::Directive(_)))
            {
                return Err(
                    "A divisão exige duas notas e um segmento sem NABC ou diretivas.".into(),
                );
            }
            let events = source.segments[0].events.split_off(n);
            let next = Group {
                line: source.line,
                before: Boundary::Continue,
                comments: vec![],
                lyric: None,
                segments: vec![Segment {
                    events,
                    nabc: vec![],
                }],
            };
            let joined = source.before == Boundary::Continue;
            score.groups.insert(g + 1, next);
            change_lyrics(
                score,
                vec![
                    LyricChange {
                        group: g,
                        lyric: left,
                        joined,
                        append: false,
                    },
                    LyricChange {
                        group: g + 1,
                        lyric: right,
                        joined: true,
                        append: false,
                    },
                ],
            )?;
        }
        Operation::Join { group } => {
            let pair = score
                .groups
                .get(group..)
                .and_then(|g| g.get(..2))
                .ok_or("Não há uma próxima sílaba.")?;
            if pair.iter().any(|g| {
                g.has_nabc()
                    || g.segments.len() != 1
                    || g.lyric.is_none()
                    || g.segments[0].events.iter().any(control)
            }) {
                return Err(
                    "Escolha sílabas consecutivas sem NABC, barras, claves ou quebras.".into(),
                );
            }
            let next = score.groups.remove(group + 1);
            let g = &mut score.groups[group];
            g.lyric
                .as_mut()
                .unwrap()
                .push_str(next.lyric.as_deref().unwrap());
            g.comments.extend(next.comments);
            g.segments[0]
                .events
                .extend(next.segments.into_iter().next().unwrap().events);
        }
        Operation::Clean { options } => {
            // Sem nada a retirar, a peça fica igual e a janela avisa.
            clean(score, options);
        }
        Operation::EraseMark { index, kind } => erase_mark(score, index, &kind)?,
        Operation::EraseText { group, lyric } => {
            let joined = score
                .groups
                .get(group)
                .is_some_and(|g| g.before == Boundary::Continue);
            let change = LyricChange {
                group,
                lyric,
                joined,
                append: false,
            };
            change_lyrics(score, vec![change])?;
            drop_empty(score, group);
        }
        Operation::Mark { index, sign } => mark(
            score.notes_mut().nth(index).ok_or("Nota inexistente.")?,
            &sign,
        )?,
        Operation::Boundary { index, sign } => {
            let (g, s, n) = locate(score, index)?;
            boundary(&mut score.groups[g].segments[s].events, n, &sign)?;
        }
        Operation::Replace {
            index,
            count,
            figure,
        } => {
            let (g, s, n) = locate(score, index)?;
            let lines = score.staff_lines();
            replace(
                &mut score.groups[g].segments[s].events,
                n,
                count,
                figure,
                lines,
            )?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn change_score(
    editor: tauri::State<'_, SharedEditor>,
    piece: usize,
    operation: Operation,
) -> Result<View, String> {
    editor
        .lock()
        .unwrap()
        .edit(piece, |score| change(score, operation))
}

/// Apaga elementos de vários tipos em uma só revisão. As operações vêm do fim para o começo da
/// peça, porque um grupo que fica vazio sai dela. As notas saem por último.
fn erase(
    editor: &mut Editor,
    piece: usize,
    operations: Vec<Operation>,
    notes: Vec<usize>,
    headers: Vec<HeaderChange>,
) -> Result<View, String> {
    editor.batch(|draft| {
        draft.edit(piece, |score| {
            for operation in operations {
                change(score, operation)?;
            }
            if !notes.is_empty() {
                // Um grupo vazio que já estava na peça fica como está.
                let musical = |g: &Group| g.segments.iter().any(|s| s.events.iter().any(|e| e.note().is_some()));
                let before: Vec<_> = (0..score.groups.len())
                    .rev()
                    .filter(|&i| musical(&score.groups[i]))
                    .collect();
                remove_notes(score, &notes);
                for index in before {
                    let segments = &mut score.groups[index].segments;
                    if segments.iter().all(|s| {
                        s.events.is_empty() && s.nabc.iter().all(|field| field.is_empty())
                    }) {
                        segments.iter_mut().for_each(|s| s.nabc.clear());
                    }
                    drop_empty(score, index);
                }
            }
            Ok(())
        })?;
        if !headers.is_empty() {
            update_metadata(draft, piece, headers)?;
        }
        Ok(())
    })
}

#[tauri::command]
pub fn erase_elements(
    editor: tauri::State<'_, SharedEditor>,
    piece: usize,
    operations: Vec<Operation>,
    notes: Vec<usize>,
    headers: Vec<HeaderChange>,
) -> Result<View, String> {
    erase(
        &mut editor.lock().unwrap(),
        piece,
        operations,
        notes,
        headers,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use notker::document::{Format, Revision};
    use serde_json::{Value, json};
    fn invoke(s: &mut Score, op: Value) {
        change(s, serde_json::from_value(op).unwrap()).unwrap();
    }

    #[test]
    fn mixed_elements_leave_in_one_revision_or_not_at_all() {
        let input = "name: Teste;\nmode: 2;\nnabc-lines: 1;\n%%\n(c4) Ky(g_h|vi)ri(i.) (,) e(j) () (::)\n";
        let mut editor = Editor::default();
        editor.load(Revision::parse(Format::Gabc, input).unwrap());
        let original = editor.revision();
        let operations = |last: Value| -> Vec<Operation> {
            serde_json::from_value(json!([
                {"type":"removeSign","group":3,"ordinal":0},
                {"type":"eraseText","group":2,"lyric":""},
                {"type":"nabc","group":1,"updates":[{"segment":0,"layer":0,"value":""}]},
                last
            ]))
            .unwrap()
        };
        let headers = || {
            vec![HeaderChange {
                name: "mode".into(),
                value: None,
            }]
        };
        let mark = json!({"type":"eraseMark","index":0,"kind":"horizontal"});
        erase(&mut editor, 0, operations(mark), vec![1, 2], headers()).unwrap();
        let next = editor.revision();
        let score = next.document.scores().next().unwrap();
        let groups: Vec<_> = score.groups.iter().map(|g| g.notation()).collect();
        assert_eq!(groups, ["c4", "g|", "j", "", "::"]);
        assert!(!score.headers.iter().any(|h| h.name == "mode"));
        editor.history(false);
        assert!(editor.revision() == original);
        // Sem letra, neuma e notas, a sílaba inteira sai.
        let all = serde_json::from_value(json!([
            {"type":"nabc","group":1,"updates":[{"segment":0,"layer":0,"value":""}]},
            {"type":"eraseText","group":1,"lyric":""}
        ]))
        .unwrap();
        erase(&mut editor, 0, all, vec![0, 1], vec![]).unwrap();
        let next = editor.revision();
        let score = next.document.scores().next().unwrap();
        assert_eq!(score.groups[1].lyric.as_deref(), Some("ri"));
        editor.history(false);
        assert!(editor.revision() == original);
        let bad = json!({"type":"removeSign","group":90,"ordinal":0});
        assert!(erase(&mut editor, 0, operations(bad), vec![], vec![]).is_err());
        assert!(editor.revision() == original);
    }

    #[test]
    fn summary_rejects_orphans_without_affecting_history() {
        let text = "%%\n(c4) Du({fr}hr) A(g[ocba:1{])men(h[ocba:0}]) (::)\n";
        let mut editor = Editor::default();
        editor.load(Revision::parse(Format::Gabc, text).unwrap());
        for (group, index) in [(1, 1), (1, 3), (2, 0), (3, 0)] {
            let result = editor.edit(0, |score| {
                apply(
                    &mut score.groups[group].segments[0].events,
                    index,
                    Edit::Remove,
                    4,
                )
            });
            assert!(result.is_err());
            assert_eq!(editor.revision().gabc_source(0).unwrap(), text);
        }
        editor.edit(0, |score| overlay(score, 0, None)).unwrap();
        editor.history(false);
        assert_eq!(editor.revision().gabc_source(0).unwrap(), text);
    }

    #[test]
    fn summary_patterns_round_trip_in_gabc() {
        for template in [
            "fgh", "f!gh", "fg!hv", "f/gh", "f//gh", "ge", "gi", "geg", "gi_g_", "gege", "ge~",
            "gvF'E~", "gwig>.", "geg~", "fgOh", "ggOf", "gqh", "gwh", "gWh",
        ] {
            let input = format!("nabc-lines: 1;\n%%\n(c4) A({}|vi) (::)\n", &template[..1]);
            let mut editor = Editor::default();
            editor.load(Revision::parse(Format::Gabc, &input).unwrap());
            editor
                .edit(0, |score| {
                    invoke(
                        score,
                        json!({"type":"pattern","index":0,"template":template}),
                    );
                    Ok(())
                })
                .unwrap();
            let text = editor.revision().gabc_source(0).unwrap();
            let reopened = Format::Gabc.parse(&text).unwrap();
            assert_eq!(
                reopened.scores().next().unwrap().groups[1].notation(),
                format!("{template}|vi")
            );
        }
        let mut d = Format::Gabc.parse("%%\n(c4) A(i)men(m)").unwrap();
        let score = d.scores_mut().next().unwrap();
        invoke(
            score,
            json!({"type":"pattern","index":0,"template":"gvF'E~"}),
        );
        assert_eq!(score.groups[1].notation(), "ivH'G~");
        assert!(
            change(
                score,
                Operation::Pattern {
                    index: 3,
                    template: "gi".into()
                }
            )
            .is_err()
        );
        assert_eq!(score.groups[2].notation(), "m");
    }

    #[test]
    fn summary_voices_brackets_and_marks_are_editable() {
        let mut d = Format::Gabc.parse("%%\n(c4) A(h) B(g) C(gh) (::)").unwrap();
        let score = d.scores_mut().next().unwrap();
        invoke(score, json!({"type":"overlay","index":0,"pitch":"f"}));
        assert_eq!(score.groups[1].notation(), "{fr}hr");
        assert!(overlay(score, 1, Some('j')).is_err());
        for kind in ["ob", "ocb"] {
            invoke(
                score,
                json!({"type":"bracket","index":2,"kind":kind,"mm":33}),
            );
            assert_eq!(score.groups[2].notation(), format!("g[{kind}:1;33mm]"));
            invoke(score, json!({"type":"bracket","index":2,"kind":"remove"}));
        }
        invoke(
            score,
            json!({"type":"bracket","index":2,"kind":"ocba","end":4}),
        );
        let saved = Format::Gabc.write(&d).unwrap().files.remove(0);
        let mut reopened = Format::Gabc.parse(&saved).unwrap();
        let score = reopened.scores_mut().next().unwrap();
        assert_eq!(score.groups[1].notation(), "{fr}hr");
        assert_eq!(score.groups[2].notation(), "g[ocba:1{]");
        assert_eq!(score.groups[3].notation(), "gh[ocba:0}]");
        invoke(score, json!({"type":"bracket","index":2,"kind":"remove"}));
        invoke(score, json!({"type":"overlay","index":1,"pitch":null}));
        assert_eq!(score.groups[1].notation(), "hr");
        assert_eq!(score.groups[3].notation(), "gh");
        for sign in ["..", "r", "r1", "r0"] {
            let op = json!({"type":"mark","index":1,"sign":sign});
            invoke(score, op.clone());
            assert_eq!(score.groups[2].notation(), format!("g{sign}"));
            if sign != "r0" {
                invoke(score, op);
            }
        }
        for sign in ["r2", "r3", "r4", "r5"] {
            invoke(score, json!({"type":"mark","index":1,"sign":sign}));
            assert_eq!(score.groups[2].notation(), format!("gr0{sign}"));
        }
    }

    #[test]
    fn replace_only_the_selected_division() {
        let mut doc = Format::Gabc.parse("%%\n(c4) A(g,h;z)").unwrap();
        let score = doc.scores_mut().next().unwrap();
        invoke(
            score,
            json!({"type":"replaceDivision","group":1,"ordinal":1,"sign":"::"}),
        );
        assert_eq!(score.groups[1].notation(), "g,h::z");
    }

    #[test]
    fn consecutive_division_replacements_keep_their_target_and_history() {
        let mut editor = Editor::default();
        editor.load(Revision::parse(Format::Gabc, "%%\n(c4) A(g,h;z)").unwrap());
        let initial = editor.revision();
        let replace = |sign: &str| {
            serde_json::from_value(json!({
                "type": "replaceDivision", "group": 1, "ordinal": 1, "sign": sign
            })).unwrap()
        };
        editor.edit(0, |score| change(score, replace(":"))).unwrap();
        let first = editor.revision();
        editor.edit(0, |score| change(score, replace("::"))).unwrap();
        let second = editor.revision();
        assert_eq!(second.document.scores().next().unwrap().groups[1].notation(), "g,h::z");
        editor.history(false);
        assert!(editor.revision() == first);
        editor.history(false);
        assert!(editor.revision() == initial);
        editor.history(true);
        assert!(editor.revision() == first);
        editor.history(true);
        assert!(editor.revision() == second);
    }

    #[test]
    fn replace_written_clef_and_other_controls_atomically() {
        let mut editor = Editor::default();
        editor.load(Revision::parse(Format::Gabc, "nabc-lines: 1;\n%%\n(c4) A(g|vi) (f2) B(hxhz+)").unwrap());
        let initial = editor.revision();
        let replace = |group: usize, ordinal: usize, sign: &str| {
            serde_json::from_value(json!({
                "type": "replaceSign", "group": group, "ordinal": ordinal, "sign": sign
            })).unwrap()
        };
        for (group, ordinal, sign) in [(0, 0, "c3"), (0, 0, "cb2"), (2, 0, "fb1"),
                                      (3, 0, "hy"), (3, 1, "Z+")] {
            editor.edit(0, |score| change(score, replace(group, ordinal, sign))).unwrap();
        }
        let latest = editor.revision();
        let score = latest.document.scores().next().unwrap();
        assert_eq!(score.groups[0].notation(), "cb2");
        assert_eq!(score.groups[1].notation(), "g|vi");
        assert_eq!(score.groups[2].notation(), "fb1");
        assert_eq!(score.groups[3].notation(), "hyhZ+");
        for forbidden in ["c0", "f5", "c6", "g", ":", "@c3"] {
            assert!(editor.edit(0, |score| change(score, replace(0, 0, forbidden))).is_err());
            assert!(editor.revision() == latest);
        }
        for _ in 0..5 { editor.history(false); }
        assert!(editor.revision() == initial);
        for _ in 0..5 { editor.history(true); }
        assert!(editor.revision() == latest);
    }

    #[test]
    fn summary_palette_inserts_and_removes_controls_and_shapes() {
        for sign in [
            "c3", "f4", "cb2", ",", "\x60", ";", ":", "::", ";1", ";2", ";3", ";6", "gx", "gy",
            "g#", "g+",
        ] {
            let mut d = Format::Gabc.parse("%%\n(c4) A(g) B(g)").unwrap();
            let score = d.scores_mut().next().unwrap();
            invoke(
                score,
                json!({"type":"sign","group":2,"anchor":1,"after":false,"sign":sign}),
            );
            assert_eq!(score.groups[2].notation(), format!("{sign}g"));
            invoke(score, json!({"type":"removeSign","group":2,"ordinal":0}));
            assert_eq!(score.groups[2].notation(), "g");
        }
        for (shape, expected) in [
            ("inclinatum", "G"),
            ("virga", "gv"),
            ("reversedvirga", "gV"),
            ("stropha", "gs"),
            ("quilisma", "gw"),
            ("oriscus", "go"),
            ("oriscusscapus", "gO"),
            ("lineapunctum", "gR"),
            ("quadratum", "gq"),
            ("quilismaquadratum", "gW"),
        ] {
            let mut events = parse_events("g");
            let op =
                serde_json::from_value(json!({"type":"shape","value":{"shape":shape}})).unwrap();
            apply(&mut events, 0, op, 4).unwrap();
            assert_eq!(events[0].to_string(), expected);
        }
    }

    #[test]
    fn two_layers_keep_segments_and_empty_fields_across_formats_and_history() {
        let input = "name: Estudo;\nnabc-lines: 1;\n%%\n(c4) A(gh|pe|i|vi)men.(j|ta|g|pu) (::)\n";
        let mut editor = Editor::default();
        editor.load(Revision::parse(Format::Gabc, input).unwrap());
        editor
            .edit(0, |score| {
                invoke(
                    score,
                    json!({"type":"nabc","group":1,"updates":[
                {"segment":1,"layer":1,"value":"un"},
                {"segment":0,"layer":0,"value":"pe-"}]}),
                );
                Ok(())
            })
            .unwrap();
        let current = editor.revision();
        let page = serde_json::to_value(notker_render::Page::from(
            current.document.scores().next().unwrap(),
        ))
        .unwrap();
        assert_eq!(page["nabcLines"], 2);
        assert_eq!(
            page["groups"][1]["segments"],
            json!([
            {"first":0,"count":2,"fields":["pe-",""]},
            {"first":2,"count":1,"fields":["vi","un"]}])
        );
        for format in [Format::Gabc, Format::Gly] {
            let text = &current.write(format).unwrap().files[0];
            let doc = format.parse(text).unwrap();
            let score = doc.scores().next().unwrap();
            assert_eq!(score.nabc_lines(), 2);
            assert_eq!(score.groups[1].notation(), "gh|pe-||i|vi|un");
            assert_eq!(score.groups[2].notation(), "j|ta||g|pu");
            assert_eq!(score.notes().count(), 5);
        }
        editor.history(false);
        assert_eq!(editor.revision().gabc_source(0).unwrap(), input);
        editor.history(true);
        assert!(editor.revision() == current);
    }

    #[test]
    fn individual_nabc_edits_survive_history_and_both_file_formats() {
        let input = include_str!("../../examples/edicao-09-nabc.gabc");
        let mut editor = Editor::default();
        editor.load(Revision::parse(Format::Gabc, input).unwrap());
        let before = editor.revision();
        let op = serde_json::from_value(json!({"type":"nabc","group":1,"updates":[
          {"segment":0,"layer":0,"value":"/vihglsc9`/ta"},
          {"segment":1,"layer":1,"value":"unheppn1sun2lti2"}]}))
        .unwrap();
        editor.edit(0, |s| change(s, op)).unwrap();
        let after = editor.revision();
        for format in [Format::Gabc, Format::Gly] {
            let written = after.write(format).unwrap();
            let doc = format.parse(&written.files[0]).unwrap();
            let score = doc.scores().next().unwrap();
            assert_eq!(
                score.groups[1].notation(),
                "gh|/vihglsc9`/ta|pu/un|ij|vilsl1lst3|unheppn1sun2lti2"
            );
            assert!(
                score
                    .events()
                    .eq(before.document.scores().next().unwrap().events())
            );
        }
        editor.history(false);
        assert!(editor.revision() == before);
        editor.history(true);
        assert!(editor.revision() == after);
    }

    #[test]
    fn palette_inserts_nabc_in_one_revision_without_replacing_other_fields() {
        let mut editor = Editor::default();
        let input = "%%\n(c4) A(ghi)men.(j) (::)\n";
        editor.load(Revision::parse(Format::Gabc, input).unwrap());
        let op = |layer: usize, code: &str, split: Option<usize>| {
            serde_json::from_value(json!({"type":"insertNabc","group":1,"segment":0,
                "layer":layer,"code":code,"split":split}))
            .unwrap()
        };
        editor.edit(0, |s| change(s, op(0, "vi", None))).unwrap();
        editor.edit(0, |s| change(s, op(0, "ta", None))).unwrap();
        let before = editor.revision();
        assert_eq!(
            before.document.scores().next().unwrap().groups[1].notation(),
            "ghi|vita"
        );
        for bad in [
            op(1, "un", Some(3)),
            op(1, "un", Some(0)),
            op(1, "|", Some(1)),
        ] {
            assert!(editor.edit(0, |s| change(s, bad)).is_err());
            assert!(editor.revision() == before);
        }
        editor.edit(0, |s| change(s, op(1, "un", Some(1)))).unwrap();
        let after = editor.revision();
        for format in [Format::Gabc, Format::Gly] {
            let written = after.write(format).unwrap();
            let doc = format.parse(&written.files[0]).unwrap();
            let score = doc.scores().next().unwrap();
            assert_eq!(score.nabc_lines(), 2);
            assert_eq!(score.groups[1].notation(), "g|vita||hi||un");
            assert!(
                score
                    .events()
                    .eq(before.document.scores().next().unwrap().events())
            );
        }
        editor.history(false);
        assert!(editor.revision() == before);
        editor.history(true);
        assert!(editor.revision() == after);
    }

    #[test]
    fn separate_alignment_without_splitting_the_lyric_or_moving_fields() {
        let mut doc = Format::Gabc.parse("%%\n(c4) A(ghi) (::)\n").unwrap();
        let score = doc.scores_mut().next().unwrap();
        invoke(score, json!({"type":"splitNabc","index":2}));
        assert_eq!(score.groups[1].notation(), "gh||i");
        invoke(
            score,
            json!({"type":"nabc","group":1,"updates":[
            {"segment":0,"layer":0,"value":"pe"},
            {"segment":1,"layer":1,"value":"un"}]}),
        );
        invoke(score, json!({"type":"splitNabc","index":1}));
        assert_eq!(score.groups[1].notation(), "g|pe||h|||i||un");
        assert_eq!(score.groups[1].lyric.as_deref(), Some("A"));
        assert_eq!(score.notes().count(), 3);
        let text = Format::Gabc.write(&doc).unwrap().files.remove(0);
        let reopened = Format::Gabc.parse(&text).unwrap();
        assert_eq!(
            reopened.scores().next().unwrap().groups[1].notation(),
            "g|pe||h|||i||un"
        );
    }

    #[test]
    fn realign_then_join_preserves_both_traditions_and_history() {
        let input = "nabc-lines: 2;\n%%\n(c4) A(g_h|pe-|pe|i.j|vi|un|k|ta|)men.(g.) (::)\n";
        let mut editor = Editor::default();
        editor.load(Revision::parse(Format::Gabc, input).unwrap());
        let original = editor.revision();
        let op = |count| {
            serde_json::from_value(json!({"type":"alignNabc","group":1,"left":0,"count":count}))
                .unwrap()
        };
        for (count, expected) in [
            (Some(1), "g_|pe-|pe|hi.j|vi|un|k|ta|"),
            (Some(3), "g_hi.|pe-|pe|j|vi|un|k|ta|"),
            (None, "g_hi.j|pe-/vi|pe/un|k|ta|"),
        ] {
            let before = editor.revision();
            editor.edit(0, |s| change(s, op(count))).unwrap();
            let revision = editor.revision();
            for format in [Format::Gabc, Format::Gly] {
                let written = revision.write(format).unwrap();
                let doc = format.parse(&written.files[0]).unwrap();
                let score = doc.scores().next().unwrap();
                assert_eq!(score.groups[1].notation(), expected);
                assert_eq!(score.groups[1].lyric.as_deref(), Some("A"));
                assert!(
                    score
                        .events()
                        .eq(original.document.scores().next().unwrap().events())
                );
            }
            editor.history(false);
            assert!(editor.revision() == before);
            editor.history(true);
            assert!(editor.revision() == revision);
        }
    }

    #[test]
    fn realignment_cannot_split_a_voice_pair() {
        let mut editor = Editor::default();
        let input = "nabc-lines: 1;\n%%\n(c4) A(g|vi|{fr}hr|pe) (::)\n";
        editor.load(Revision::parse(Format::Gabc, input).unwrap());
        let original = editor.revision();
        let result = editor.edit(0, |score| align_nabc(score, 1, 0, Some(2)));
        assert!(matches!(result, Err(message) if message.contains("voz sobreposta")));
        assert!(editor.revision() == original);
        editor.history(false);
        assert!(editor.revision() == original);
    }

    #[test]
    fn alignment_guards_boundaries_empty_fields_and_ambiguous_music() {
        for (lines, notation, expected) in [
            (1, "g|pe|h", "gh|pe"),
            (2, "g||pe|h|ta", "gh|ta|pe"),
            (2, "g|||h||un", "gh||un"),
        ] {
            let text = format!("nabc-lines: {lines};\n%%\nA({notation})");
            let mut doc = Format::Gabc.parse(&text).unwrap();
            let score = doc.scores_mut().next().unwrap();
            align_nabc(score, 0, 0, None).unwrap();
            assert_eq!(score.groups[0].notation(), expected);
        }
        for (lines, text, left, count) in [
            (1, "g|vi|h|ta", 0, Some(0)),
            (1, "g|vi|h|ta", 0, Some(2)),
            (1, "g|vi|h|ta", 1, None),
            (1, "g|vi|h|ta", usize::MAX, None),
            (1, "g:|vi|:h|ta", 0, None),
            (3, "g|vi|un|zz|h|ta", 0, None),
        ] {
            let text = format!("nabc-lines: {lines};\n%%\nA({text})");
            let mut doc = Format::Gabc.parse(&text).unwrap();
            let score = doc.scores_mut().next().unwrap();
            let old = score.clone();
            assert!(align_nabc(score, 0, left, count).is_err(), "{text}");
            assert_eq!(score, &old);
        }
    }

    #[test]
    fn nabc_rejects_separators_and_ambiguous_headers_without_mutation() {
        for (source, value) in [
            ("%%\nA(g)", "vi|j"),
            ("%%\nA(g)", "vi) B(i"),
            ("%%\nA(g|vi)", "pe"),
        ] {
            let mut doc = Format::Gabc.parse(source).unwrap();
            let score = doc.scores_mut().next().unwrap();
            let old = score.clone();
            assert!(
                update_nabc(
                    score,
                    0,
                    vec![NabcUpdate {
                        segment: 0,
                        layer: 1,
                        value: value.into()
                    }]
                )
                .is_err()
            );
            assert_eq!(score, &old);
        }
    }

    #[test]
    fn manual_examples_keep_the_edited_score_after_history_and_reopening() {
        const LAB: &str = include_str!("../../examples/edicao-02.gabc");
        const NABC: &str = include_str!("../../examples/edicao-02-nabc.gabc");

        // A projeção inclui glifos, alturas e letra. A grafia inclui os campos NABC.
        fn snapshot(revision: &Revision) -> (Value, Vec<String>) {
            let score = revision.document.scores().next().unwrap();
            let page = serde_json::to_value(notker_render::Page::from(score)).unwrap();
            (page, score.groups.iter().map(Group::notation).collect())
        }

        for (source, total, index, lyric, expected) in [
            (LAB, 39, 15, "Stél", "g_i_g"),
            (NABC, 5, 3, "rí", "i|vi|k|ta"),
        ] {
            let mut editor = Editor::default();
            let original = Revision::parse(Format::Gabc, source).unwrap();
            let score = original.document.scores().next().unwrap();
            assert_eq!(score.notes().count(), total);
            let (group, segment, offset) = locate(score, index).unwrap();
            let joined = score.groups[group].before == Boundary::Continue;
            let lines = score.staff_lines();
            editor.load(original.clone());
            editor
                .edit(0, |score| {
                    let events = &mut score.groups[group].segments[segment].events;
                    apply(events, offset, Edit::Step(1), lines)
                })
                .unwrap();
            let pitched = editor.revision();
            assert_eq!(snapshot(&pitched).1[group], expected);
            editor.history(false);
            assert!(*editor.revision() == original);
            editor.history(true);
            assert!(editor.revision() == pitched);
            editor
                .edit(0, |score| {
                    let edit = LyricChange {
                        group,
                        lyric: lyric.into(),
                        joined,
                        append: false,
                    };
                    change_lyrics(score, vec![edit])?;
                    let comments = vec!["Apoiar".into(), "Sem pausa".into()];
                    change(score, Operation::Comment { group, comments })
                })
                .unwrap();
            let edited = editor.revision();
            for format in [Format::Gabc, Format::Gly] {
                let saved = edited.write(format).unwrap();
                let reopened = Revision::parse(format, &saved.files[0]).unwrap();
                assert_eq!(snapshot(&reopened), snapshot(&edited), "{}", saved.files[0]);
            }
        }
    }

    #[test]
    fn advanced_marks_keep_note_alignment_and_survive_history_and_formats() {
        let mut editor = crate::editor::Editor::default();
        let source = include_str!("../../examples/edicao-03.gabc");
        editor.load(Revision::parse(Format::Gabc, source).unwrap());
        let before = editor.revision();
        editor
            .edit(0, |score| {
                note_extra(score, 0, "choral", "[cs:t]")?;
                note_extra(score, 0, "nabcChoral", "[cn:vi]")?;
                note_extra(score, 0, "ledger", "[oll:0;2mm]")?;
                note_extra(score, 1, "space", "/[2]")?;
                Ok(())
            })
            .unwrap();
        let current = editor.revision();
        let score = current.document.scores().next().unwrap();
        assert_eq!(
            score.notes().count(),
            before.document.scores().next().unwrap().notes().count()
        );
        assert!(
            score.groups[1]
                .notation()
                .contains("[cs:t][cn:vi][oll:0;2mm]")
        );
        assert!(score.groups[1].notation().contains("/[2]"));
        for format in [Format::Gabc, Format::Gly] {
            let text = current.write(format).unwrap().files.remove(0);
            let reopened = Revision::parse(format, &text).unwrap();
            assert_eq!(
                reopened.document.scores().next().unwrap().groups[1].notation(),
                score.groups[1].notation()
            );
        }
        assert!(
            editor
                .edit(0, |score| note_extra(score, 0, "choral", "[cs:bad|x]"))
                .is_err()
        );
        editor.history(false);
        assert!(editor.revision().document == before.document);
        editor.history(true);
        assert!(editor.revision().document == current.document);
        editor
            .edit(0, |score| note_extra(score, 0, "choral", ""))
            .unwrap();
        assert!(
            !editor.revision().document.scores().next().unwrap().groups[1]
                .notation()
                .contains("[cs:")
        );
    }

    #[test]
    fn controls_and_lyrics_round_trip() {
        for format in [Format::Gabc, Format::Gly] {
            let mut doc = Format::Gabc.parse("%%\n(c4) Ky(gh)ri(j)e(k) (::)").unwrap();
            let s = doc.scores_mut().next().unwrap();
            invoke(
                s,
                json!({"type":"sign","group":1,"anchor":0,"after":true,"sign":";"}),
            );
            invoke(
                s,
                json!({"type":"sign","group":2,"anchor":2,"after":false,"sign":"f3"}),
            );
            invoke(
                s,
                json!({"type":"sign","group":1,"anchor":1,"after":true,"sign":"z"}),
            );
            // O outro tipo de quebra toma o lugar da que existe. O mesmo é recusado.
            invoke(
                s,
                json!({"type":"sign","group":1,"anchor":1,"after":true,"sign":"Z"}),
            );
            assert_eq!(s.groups[1].notation(), "g;hZ");
            assert!(sign_at(s, 1, Some(1), true, "Z".into()).is_err());
            invoke(
                s,
                json!({"type":"sign","group":1,"anchor":1,"after":true,"sign":"z"}),
            );
            assert_eq!(s.groups[1].notation(), "g;hz");
            assert_eq!(s.groups[2].notation(), "f3j");
            assert!(sign_at(s, 2, Some(2), false, "f5".into()).is_err());
            assert!(sign_at(s, 1, Some(0), true, "z".into()).is_err());
            let text = format.write(&doc).unwrap().files.remove(0);
            let mut reopened = format.parse(&text).unwrap();
            let score = reopened.scores_mut().next().unwrap();
            assert_eq!(score.groups[1].notation(), "g;hz", "{text}");
            assert_eq!(score.groups[2].notation(), "f3j", "{text}");
            assert_eq!(score.groups[2].lyric.as_deref(), Some("ri"), "{text}");
            invoke(score, json!({"type":"removeSign","group":1,"ordinal":1}));
            assert_eq!(score.groups[1].notation(), "g;h");
        }
    }
    #[test]
    fn chord_before_target_note_preserves_rubric_and_nabc() {
        let source = "nabc-lines: 1;\n%%\n(c4) A(g[alt:Solo]/h|vi|i|ta) (::)";
        let mut revision = Revision::parse(Format::Gabc, source).unwrap();
        let score = revision.document.scores_mut().next().unwrap();
        let original = score.clone();
        note_extra(score, 1, "chord", "Bb7/F").unwrap();
        assert_eq!(
            score.groups[1].notation(),
            r"g[alt:\NotkerCifra{B♭7/F} Solo]/h|vi|i|ta"
        );
        let saved = score.clone();
        assert!(note_extra(score, 1, "chord", "G7(b9").is_err());
        assert_eq!(*score, saved);
        note_extra(score, 1, "above", "[alt:Tutti]").unwrap();
        assert_eq!(
            score.groups[1].notation(),
            r"g[alt:\NotkerCifra{B♭7/F} Tutti]/h|vi|i|ta"
        );
        note_extra(score, 1, "above", "[alt:Solo]").unwrap();
        note_extra(score, 1, "chord", "").unwrap();
        assert_eq!(*score, original);
        note_extra(score, 2, "chord", "Dm7(b9)").unwrap();
        assert_eq!(
            score.groups[1].notation(),
            r"g[alt:Solo]/h|vi|[alt:\NotkerCifra{Dm7$(♭9$)}]i|ta"
        );
        let notation = score.groups[1].notation();
        let project = revision.write(Format::Project).unwrap();
        let mut imported = Revision::parse(Format::Project, &project.files[0]).unwrap();
        let reopened = imported.document.scores_mut().next().unwrap();
        assert_eq!(reopened.groups[1].notation(), notation);
        note_extra(reopened, 2, "chord", "").unwrap();
        assert_eq!(reopened.groups[1].notation(), original.groups[1].notation());
    }

    #[test]
    fn eraser_removes_one_thing_at_a_time() {
        let mut doc = Format::Gabc
            .parse("%%\n(c4) Ky<alt>Solo</alt>[Se](g_[oh:h][alt:nota].'h_)ri(ir1..) *(;) *() e(g) (::)")
            .unwrap();
        let s = doc.scores_mut().next().unwrap();
        for (index, kind, group, expected) in [
            (0, "horizontal", 1, "g[alt:nota].'h_"),
            (2, "special", 2, "i.."),
            (2, "mora", 2, "i"),
        ] {
            invoke(s, json!({"type":"eraseMark","index":index,"kind":kind}));
            assert_eq!(s.groups[group].notation(), expected);
        }
        assert!(erase_mark(s, 2, "vertical").is_err());
        invoke(s, json!({"type":"noteExtra","index":1,"kind":"above","value":"[alt:tutti]"}));
        assert_eq!(s.groups[1].notation(), "g[alt:tutti].'h_");
        assert!(note_extra(s, 1, "above", "[alt:a(b]").is_err());
        invoke(s, json!({"type":"noteExtra","index":1,"kind":"above","value":""}));
        assert_eq!(s.groups[1].notation(), "g.'h_");
        invoke(s, json!({"type":"eraseText","group":1,"lyric":"Ky[Se]"}));
        assert_eq!(s.groups[1].lyric.as_deref(), Some("Ky[Se]"));
        // O asterisco sob a barra some; o que estava sozinho leva o grupo.
        invoke(s, json!({"type":"eraseText","group":3,"lyric":""}));
        assert_eq!((s.groups.len(), s.groups[3].notation()), (7, ";".into()));
        invoke(s, json!({"type":"eraseText","group":4,"lyric":""}));
        assert_eq!((s.groups.len(), s.groups[4].notation()), (6, "g".into()));
    }

    #[test]
    fn only_one_break_fits_between_two_notes() {
        let mut doc = Format::Gabc
            .parse("%%\n(c4) son.(g) (;) (z) Chri(h)ste(i) (::)")
            .unwrap();
        let s = doc.scores_mut().next().unwrap();
        let before = s.groups.len();
        for (group, anchor, after) in [(1, 0, true), (4, 1, false)] {
            assert!(sign_at(s, group, Some(anchor), after, "z".into()).is_err());
            sign_at(s, group, Some(anchor), after, "Z".into()).unwrap();
            let written: Vec<_> = s.groups.iter().map(|g| g.notation()).collect();
            assert_eq!(written, ["c4", "g", ";", "Z", "h", "i", "::"]);
            sign_at(s, group, Some(anchor), after, "z".into()).unwrap();
        }
        assert_eq!(s.groups.len(), before);
        // Depois de outra nota ainda cabe uma quebra nova.
        sign_at(s, 4, Some(1), true, "z".into()).unwrap();
        assert_eq!(s.groups[4].notation(), "hz");
    }

    #[test]
    fn a_break_goes_after_the_bar_that_follows_the_syllable() {
        let place = |text: &str, group, anchor, after| {
            let mut doc = Format::Gabc.parse(&format!("%%\n{text}")).unwrap();
            let s = doc.scores_mut().next().unwrap();
            sign_at(s, group, Some(anchor), after, "z".into()).map(|_| {
                let written: Vec<_> = s.groups.iter().map(|g| g.notation()).collect();
                written.join(" ")
            })
        };
        // Barra em grupo próprio, na mesma sílaba, com asterisco e antes de uma clave.
        for (text, expected) in [
            ("(c4) A(g) (,) B(h)", "c4 g ,z h"),
            ("(c4) A(g;) B(h)", "c4 g;z h"),
            ("(c4) A(g) *(:) *() B(h)", "c4 g : z h"),
            ("(c4) A(g) (::) (f3) B(h)", "c4 g ::z f3 h"),
            ("(c4) A(g) B(h)", "c4 gz h"),
        ] {
            assert_eq!(place(text, 1, 0, true).unwrap(), expected, "{text}");
        }
        // Uma quebra que deixava a barra no começo da linha muda de lugar.
        assert_eq!(place("(c4) A(gz) (,) B(h)", 1, 0, true).unwrap(), "c4 g ,z h");
        assert_eq!(place("(c4) A(g) (z) (,) B(h)", 1, 0, true).unwrap(), "c4 g ,z h");
        assert!(place("(c4) A(g) (,z) B(h)", 1, 0, true).is_err());
        assert!(place("(c4) A(g) (::)", 1, 0, true).is_err());
        assert_eq!(place("(c4) A(g) (,) B(h)", 3, 1, false).unwrap(), "c4 g ,z h");
    }

    #[test]
    fn shape_and_extremity_marks_survive_replacement() {
        let mut doc = Format::Gabc.parse("%%\n(c4) Ky(g_h)ri(i) (::)").unwrap();
        let s = doc.scores_mut().next().unwrap();
        invoke(s, json!({"type":"mark","index":0,"sign":"-"}));
        invoke(s, json!({"type":"mark","index":1,"sign":"~"}));
        invoke(
            s,
            json!({"type":"replace","index":0,"count":2,"figure":{"type":"torculus"}}),
        );
        assert_eq!(s.groups[1].notation(), "-g_ig~");
        assert_eq!(s.groups[2].notation(), "i");
        for (sign, expected) in [
            ("@", "-g_@ig~"),
            ("!", "-g_!ig~"),
            ("/", "-g_/ig~"),
            ("", "-g_ig~"),
        ] {
            invoke(s, json!({"type":"boundary","index":0,"sign":sign}));
            assert_eq!(s.groups[1].notation(), expected)
        }
    }
    #[test]
    fn explicit_orientation_precedes_rhythm_and_can_be_cleared() {
        let mut doc = Format::Gabc.parse("%%\n(c4) A(go.H_)").unwrap();
        let s = doc.scores_mut().next().unwrap();
        for (index, sign, expected) in [
            (0, "1", "go1.H_"),
            (1, "2", "go1.H2_"),
            (0, "auto", "go.H2_"),
        ] {
            invoke(s, json!({"type":"mark","index":index,"sign":sign}));
            assert_eq!(s.groups[1].notation(), expected);
            assert_eq!(parse_events(expected), s.groups[1].segments[0].events)
        }
    }
    #[test]
    fn split_join_and_comments_preserve_notes() {
        let mut doc = Format::Gabc.parse("%%\n(c4) Ave(g_h) (::)").unwrap();
        let s = doc.scores_mut().next().unwrap();
        invoke(
            s,
            json!({"type":"split","group":1,"index":1,"left":"A","right":"ve"}),
        );
        assert_eq!(s.groups[1].notation(), "g_");
        assert_eq!(s.groups[2].before, Boundary::Continue);
        invoke(
            s,
            json!({"type":"comment","group":2,"comments":["respirar"]}),
        );
        invoke(s, json!({"type":"join","group":1}));
        assert_eq!(s.groups[1].notation(), "g_h");
        assert_eq!(s.groups[1].lyric.as_deref(), Some("Ave"));
        assert_eq!(s.groups[1].comments[0].text, "respirar");
        invoke(s, json!({"type":"comment","group":1,"comments":[]}));
        assert!(s.groups[1].comments.is_empty());
    }
}
