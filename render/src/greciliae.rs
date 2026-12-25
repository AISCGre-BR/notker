//! Greciliae 6.1.0. Os códigos da área de uso privado dependem da versão da fonte.
//! A fonte usa 1.000 unidades por em e 157,5 por grau da pauta.
use crate::NoteView;

/// Uma entrelinha vale 100 unidades do viewBox, em qualquer tamanho de papel.
pub const LINE_GAP: f64 = 100.0;
const SCALE: f64 = LINE_GAP / 315.0;
pub const FONT_SIZE: f64 = 1000.0 * SCALE;
pub const CUSTOS_UP: char = '\u{e012}';
pub const CUSTOS_DOWN: char = '\u{e00f}';
pub const REPEAT_STEP: f64 = (166.0 + 75.0) * SCALE;
pub const NOTE_WIDTH: f64 = 166.0 * SCALE;
pub const BASELINE: f64 = 67.0 * SCALE;
/// Contorno das notas vazadas.
pub const HOLLOW_LINE: f64 = 18.0 * SCALE;

pub fn clef_width(key: char) -> f64 {
    if key == 'c' {
        NOTE_WIDTH
    } else {
        322.0 * SCALE
    }
}

pub fn clef_sign(key: char) -> char {
    if key == 'c' { '\u{e00a}' } else { '\u{e039}' }
}

pub fn accidental(sign: &str) -> Option<char> {
    match sign.chars().next()?.to_ascii_lowercase() {
        'x' => Some('\u{e03b}'),
        'y' => Some('\u{e041}'),
        '#' => Some('\u{e059}'),
        _ => None,
    }
}

pub fn staff_index(position: char) -> i32 {
    "abcdefghijklmnp".find(position).map_or(-1, |i| i as i32)
}

pub fn note_y(position: char, lines: u8) -> f64 {
    f64::from(2 * i32::from(lines) + 1 - staff_index(position)) * LINE_GAP / 2.0
}

fn code(value: i32) -> char {
    char::from_u32(value as u32).expect("código da fonte")
}

pub fn single_sign(
    shape: &str,
    orientation: Option<&str>,
    tail: Option<&str>,
    position: char,
) -> char {
    let degree = staff_index(position);
    let queue = if degree <= 3 { 2 } else { degree % 2 };
    if shape.ends_with("virga") || shape == "Virga" {
        return code(0xe109 + queue);
    }
    let small = tail == Some("Deminutus");
    let up = tail == Some("AuctusAscending");
    let long = tail.is_some() && !small;
    match shape {
        "Inclinatum" => match (tail, orientation) {
            (Some(_), _) if small => '\u{e04c}',
            (Some(_), _) => '\u{e04b}',
            (_, Some("Upright")) => '\u{e05d}',
            (_, Some("Ascending")) => '\u{e007}',
            _ => '\u{e017}',
        },
        "OriscusScapus" if orientation == Some("Descending") => code(0xe11b + queue),
        "OriscusScapus" => code(0xe118 + queue),
        "Oriscus" if small => '\u{e045}',
        "Oriscus" if orientation == Some("Descending") => '\u{e014}',
        "Oriscus" => '\u{e002}',
        "Punctum" if small => '\u{e049}',
        "Punctum" if up => '\u{e047}',
        "Punctum" if long => '\u{e04a}',
        "ReversedVirga" if long && up => code(0xe115 + queue),
        "ReversedVirga" if long => code(0xe112 + queue),
        "ReversedVirga" => code(0xe10f + queue),
        "Quilisma" | "QuilismaQuadratum" => '\u{e053}',
        "Linea" => '\u{e03f}',
        "LineaPunctum" => '\u{e040}',
        s if s == "Stropha" || s.ends_with("stropha") => match degree % 2 {
            _ if !long => '\u{e05e}',
            0 => '\u{e05f}',
            _ => '\u{e060}',
        },
        _ => '\u{e046}',
    }
}

/// Primeiro caractere de cada família na Greciliae 6.1.0, nas terminações
/// normal, deminuta, aucta ascendente e aucta descendente. As variantes
/// seguintes são ordenadas pelos intervalos diatônicos de um a cinco graus.
const FAMILIES: &[(&str, [i32; 4])] = &[
    ("Podatus", [0xe11e, 0xe123, 0xe17d, 0xe196]),
    ("PesDebilis", [0xe13c, 0xe141, 0xe182, 0xe19b]),
    ("PesQuadratum", [0xe146, 0, 0xe17d, 0xe196]),
    ("PesQuassus", [0xe15c, 0xe132, 0xe187, 0xe1a0]),
    ("QuilismaPes", [0xe128, 0xe12d, 0xe191, 0xe1aa]),
    ("QuilismaPesQuadratum", [0xe172, 0, 0xe191, 0xe1aa]),
    ("PesAscendensOriscus", [0xe1af, 0, 0, 0]),
    ("PesDescendensOriscus", [0xe1b4, 0, 0, 0]),
    ("Flexa", [0xe1c8, 0xe1f8, 0xe212, 0xe242]),
    ("FlexusOriscus", [0xe1be, 0xe1ee, 0xe208, 0xe238]),
    ("Scandicus", [0xe263, 0xe27c, 0, 0]),
    ("Ancus", [0, 0xe295, 0, 0]),
    ("Salicus", [0xe2c7, 0xe2f9, 0xe312, 0xe32b]),
    ("SalicusFlexus", [0xe344, 0xe3c1, 0xe43e, 0xe4bb]),
    ("Torculus", [0xe538, 0xe619, 0xe5ce, 0xe583]),
    ("TorculusDebilis", [0xe56a, 0xe64b, 0, 0]),
    ("TorculusQuilisma", [0xe551, 0xe632, 0xe5e7, 0xe59c]),
    ("TorculusLiquescens", [0, 0xe664, 0, 0]),
    ("TorculusLiquescensQuilisma", [0, 0xe6e1, 0, 0]),
    ("FlexaFused", [0xe1b9, 0xe1e9, 0xe203, 0xe233]),
    ("PorrectusFused", [0xe77c, 0xe835, 0xe7b3, 0xe7ea]),
    ("PorrectusFlexus", [0xe8fd, 0xec36, 0xeb23, 0xea10]),
    ("TorculusResupinus", [0xeccc, 0xee43, 0xf131, 0xf2a8]),
    ("TorculusResupinusDebilis", [0xed49, 0xeec0, 0xf1ae, 0xf325]),
    ("Porrectus", [0xe75e, 0xe803, 0xe795, 0xe7cc]),
];

fn family(first: &NoteView) -> Option<String> {
    let glyph = first.glyph.as_ref()?;
    let kind = glyph.kind.as_str();
    if glyph.onset == "Fused"
        && !glyph.new_element
        && first.shape == "Punctum"
        && matches!(kind, "Flexa" | "Porrectus")
    {
        return Some(format!("{kind}Fused"));
    }
    if glyph.onset == "InitioDebilis" {
        return match kind {
            "TorculusResupinus" => Some("TorculusResupinusDebilis".into()),
            "Podatus" | "PesQuadratum" => Some("PesDebilis".into()),
            "Torculus" => Some("TorculusDebilis".into()),
            _ => None,
        };
    }
    match first.shape.as_str() {
        "QuilismaQuadratum" if kind == "PesQuadratum" => Some("QuilismaPesQuadratum".into()),
        "Quilisma" => match kind {
            "Podatus" => Some("QuilismaPes".into()),
            "Torculus" | "TorculusLiquescens" => Some(format!("{kind}Quilisma")),
            _ => None,
        },
        "Oriscus" | "OriscusScapus" => match kind {
            "Podatus" => Some("PesQuassus".into()),
            "Flexa" => Some("FlexusOriscus".into()),
            _ => None,
        },
        _ => Some(kind.into()),
    }
}

/// Posições dos centros em unidades da fonte. No pes e nas terminações
/// diminutas, duas notas podem ocupar a mesma coluna em alturas distintas.
fn centers_for(name: &str, intervals: &[i32], ending: &str) -> Vec<f64> {
    let a = intervals[0];
    let b = intervals.get(1).copied().unwrap_or(0);
    let small = ending == "Deminutus";
    let plain = ending == "Normal";
    let step = |interval| if interval == 1 { 166.0 } else { 148.0 };
    let descent = || [503.0, 628.0, 628.0, 628.0, 931.0][a as usize - 1];
    match name {
        "PesDebilis" if small => return vec![42.0, 42.0],
        "PesDebilis" => return vec![42.0, 148.0],
        "Podatus" | "QuilismaPes" if plain || small => return vec![83.0, 83.0],
        "PesQuassus" if small => return vec![83.0, 83.0],
        // Um torculus resupinus acrescenta um ataque ao desenho do porrectus.
        "TorculusResupinus" | "TorculusResupinusDebilis" => {
            let weak = name.ends_with("Debilis");
            let advance = if weak { 65.0 } else { step(a) };
            let mut centers = vec![if weak { 42.0 } else { 83.0 }];
            centers.extend(
                centers_for("Porrectus", &intervals[1..], ending)
                    .iter()
                    .map(|x| x + advance),
            );
            return centers;
        }
        "PorrectusFlexus" => {
            let second = descent() - 83.0;
            let third = second + if small { 150.0 } else { step(b) };
            let last = if small { 0.0 } else { step(intervals[2]) };
            return vec![83.0, second, third, third + last];
        }
        "Porrectus" | "PorrectusFused" => {
            if !plain && !small {
                let second = descent() - 83.0;
                return vec![83.0, second, second + step(b)];
            }
            let widths = if b == 1 {
                [503.0, 628.0, 678.0, 721.0, 933.0]
            } else {
                [447.0, 547.0, 628.0, 704.0, 849.0]
            };
            let width = widths[a as usize - 1];
            return vec![83.0, width - 231.0, width - 83.0];
        }
        _ => (),
    }
    let mut center = if name == "TorculusDebilis" {
        42.0
    } else {
        83.0
    };
    let mut centers = vec![center];
    for (i, &interval) in intervals.iter().enumerate() {
        let stacked = i == intervals.len() - 1 && (small || name == "Scandicus");
        center += match name {
            _ if stacked => 0.0,
            "TorculusDebilis" if i == 0 => 106.0,
            "QuilismaPesQuadratum" => 148.0,
            _ => step(interval),
        };
        centers.push(center);
    }
    centers
}

pub struct Compound {
    pub sign: char,
    pub width: f64,
    pub centers: Vec<f64>,
}

/// Procura um único caractere da fonte para o neuma inteiro.
pub fn compound(notes: &[&NoteView]) -> Option<Compound> {
    let (last, before) = notes.split_last()?;
    if before.is_empty() || before.iter().any(|n| n.mora > 0) {
        return None;
    }
    let name = family(notes[0])?;
    let name = name.as_str();
    let ending = last.liquescence.unwrap_or("Normal");
    let column = ["Normal", "Deminutus", "AuctusAscending", "AuctusDescending"]
        .iter()
        .position(|e| *e == ending)?;
    let base = FAMILIES.iter().find(|(n, _)| *n == name)?.1[column];
    if base == 0 {
        return None;
    }
    let intervals: Vec<i32> = notes
        .windows(2)
        .map(|w| (staff_index(w[1].position) - staff_index(w[0].position)).abs())
        .collect();
    if intervals.iter().any(|d| !(1..=5).contains(d)) {
        return None;
    }
    let variant = intervals.iter().fold(0, |offset, d| offset * 5 + d - 1);
    // Para a clivis e o pes quadratum, as famílias com haste longa ficam
    // cinco posições depois. A haste aberta só existe no intervalo de segunda.
    let mut queue = 0;
    let first = staff_index(notes[0].position);
    if name == "Flexa"
        || ending == "Normal"
            && matches!(name, "PesQuadratum" | "QuilismaPesQuadratum" | "PesQuassus")
    {
        let lower = if name == "Flexa" {
            staff_index(notes[1].position)
        } else {
            first
        };
        let second = intervals[0] == 1;
        if second && lower <= 3 {
            queue = 10;
        } else if (lower % 2 == 0) == second {
            queue = 5;
        }
    }
    if name == "Porrectus" && intervals[0] == 1 && first % 2 == 1 && first > 3 {
        queue = 25;
    }
    let centers = centers_for(name, &intervals, ending);
    if centers.len() != notes.len() {
        return None;
    }
    let tail = if name == "PesDebilis" && ending == "Deminutus" {
        41.0
    } else {
        83.0
    };
    Some(Compound {
        sign: code(base + variant + queue),
        width: (centers[centers.len() - 1] + tail) * SCALE,
        centers: centers.iter().map(|x| x * SCALE).collect(),
    })
}
