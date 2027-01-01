use std::fmt::{self, Display, Formatter};

/// Índice de linha ou espaço na pauta. A letra 'o' é um modificador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct StaffPosition(u8);

impl StaffPosition {
    const LETTERS: &[u8] = b"abcdefghijklmnp";

    pub fn from_letter(letter: char) -> Option<Self> {
        let index = Self::LETTERS
            .iter()
            .position(|&ch| char::from(ch) == letter.to_ascii_lowercase())?;
        Some(Self(index as u8))
    }

    /// Distância diatônica em linhas e espaços desde a posição 'a'.
    pub fn index(self) -> u8 {
        self.0
    }

    pub fn letter(self) -> char {
        Self::LETTERS[self.0 as usize] as char
    }

    pub fn step(self, steps: i8, staff_lines: u8) -> Option<Self> {
        let next = self.0.checked_add_signed(steps)?;
        ((2..=5).contains(&staff_lines) && next <= 2 * staff_lines + 4).then_some(Self(next))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PitchClass {
    Do,
    Re,
    Mi,
    Fa,
    Sol,
    La,
    Si,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClefKind {
    C,
    F,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clef {
    pub kind: ClefKind,
    pub line: u8,
    pub flat: bool,
    pub secondary: bool,
}

impl Clef {
    /// Gregorio aceita dó e fá, com ou sem bemol, em qualquer linha existente.
    pub fn valid_on_staff(self, staff_lines: u8) -> bool {
        (1..=staff_lines.min(5)).contains(&self.line)
    }

    /// Classe diatônica, sem atribuição de oitava ou aplicação de acidentes.
    pub fn pitch(self, position: StaffPosition) -> PitchClass {
        use PitchClass::*;
        let reference = match self.kind {
            ClefKind::C => 0,
            ClefKind::F => 3,
        };
        // A primeira linha é 'd' (índice 3). Duas posições separam linhas vizinhas.
        let offset = i16::from(position.0) - (2 * i16::from(self.line) + 1);
        [Do, Re, Mi, Fa, Sol, La, Si][(reference + offset).rem_euclid(7) as usize]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Note(Note),
    Clef(Clef),
    Accidental {
        position: StaffPosition,
        kind: Accidental,
    },
    Division(Division),
    Space(String),
    Break {
        ragged: bool,
        custos: Option<bool>,
    },
    Custos(Custos),
    Directive(String),
    /// Grafia ainda sem interpretação, mantida na posição original.
    Opaque(String),
}

impl Event {
    pub fn note(&self) -> Option<&Note> {
        if let Self::Note(note) = self {
            Some(note)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Custos {
    Automatic,
    Manual(StaffPosition),
    Suppressed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accidental {
    Flat,
    Natural,
    Sharp,
    ParenthesizedFlat,
    ParenthesizedNatural,
    ParenthesizedSharp,
    ConditionalFlat,
    ConditionalNatural,
    ConditionalSharp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Division {
    Virgula,
    Minimis,
    Minima,
    ParenthesizedMinima,
    Minor,
    Maior,
    DottedMaior,
    Finalis,
    Dominican(u8),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub position: StaffPosition,
    pub shape: Shape,
    /// Em Fs, a forma vem do sufixo. A maiúscula fica só para preservar a grafia.
    pub capital: bool,
    pub onset: Onset,
    pub marks: Vec<Mark>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Liquescence {
    Deminutus,
    AuctusAscending,
    AuctusDescending,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    Descending,
    Ascending,
    Upright,
}

impl Note {
    /// O Gregorio normaliza o sinal conforme a forma, mas a grafia fica em marks.
    pub fn liquescence(&self) -> Option<Liquescence> {
        use Liquescence::*;
        let tail = self.marks.iter().rev().find_map(|mark| match mark {
            Mark::Deminutus => Some(Deminutus),
            Mark::AuctusAscending => Some(AuctusAscending),
            Mark::AuctusDescending => Some(AuctusDescending),
            _ => None,
        })?;
        match (self.shape, tail) {
            (Shape::OriscusScapus, _) => None,
            (Shape::Oriscus, AuctusAscending | AuctusDescending) => None,
            (Shape::Stropha | Shape::Distropha | Shape::Tristropha, AuctusDescending) => {
                Some(AuctusAscending)
            }
            _ => Some(tail),
        }
    }

    pub fn orientation(&self) -> Option<Orientation> {
        self.marks.iter().find_map(|mark| match mark {
            Mark::Orientation(0) => Some(Orientation::Descending),
            Mark::Orientation(1) => Some(Orientation::Ascending),
            Mark::Orientation(2) if self.shape == Shape::Inclinatum => Some(Orientation::Upright),
            _ => None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Onset {
    Normal,
    InitioDebilis,
    Fused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Punctum,
    Inclinatum,
    Virga,
    Bivirga,
    Trivirga,
    ReversedVirga,
    Stropha,
    Distropha,
    Tristropha,
    Oriscus,
    OriscusScapus,
    Quilisma,
    Quadratum,
    QuilismaQuadratum,
    Linea,
    LineaPunctum,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    Auto,
    Below,
    Above,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mark {
    Mora(Placement),
    VerticalEpisema(Placement),
    HorizontalEpisema(String),
    Deminutus,
    AuctusAscending,
    AuctusDescending,
    ChoralSign(String),
    NabcChoralSign(String),
    Cavum,
    Special(u8),
    Orientation(u8),
}

impl Display for Event {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Note(note) => note.fmt(f),
            Self::Clef(clef) => {
                if clef.secondary {
                    f.write_str("@")?;
                }
                f.write_str(match clef.kind {
                    ClefKind::C => "c",
                    ClefKind::F => "f",
                })?;
                if clef.flat {
                    f.write_str("b")?;
                }
                write!(f, "{}", clef.line)
            }
            Self::Accidental { position, kind } => {
                write!(f, "{}{}", position.letter(), kind.suffix())
            }
            Self::Division(bar) => match bar {
                Division::Virgula => f.write_str("`"),
                Division::Minimis => f.write_str("^"),
                Division::Minima => f.write_str(","),
                Division::ParenthesizedMinima => f.write_str(",?"),
                Division::Minor => f.write_str(";"),
                Division::Maior => f.write_str(":"),
                Division::DottedMaior => f.write_str(":?"),
                Division::Finalis => f.write_str("::"),
                Division::Dominican(line) => write!(f, ";{line}"),
            },
            Self::Break { ragged, custos } => {
                f.write_str(if *ragged { "Z" } else { "z" })?;
                f.write_str(match custos {
                    Some(true) => "+",
                    Some(false) => "-",
                    None => "",
                })
            }
            Self::Custos(Custos::Automatic) => f.write_str("z0"),
            Self::Custos(Custos::Manual(position)) => write!(f, "{}+", position.letter()),
            Self::Custos(Custos::Suppressed) => f.write_str("[nocustos]"),
            Self::Space(text) | Self::Directive(text) | Self::Opaque(text) => f.write_str(text),
        }
    }
}

impl Display for Note {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(match self.onset {
            Onset::Normal => "",
            Onset::InitioDebilis => "-",
            Onset::Fused => "@",
        })?;
        let letter = self.position.letter();
        if self.shape == Shape::Inclinatum {
            write!(f, "{}", letter.to_ascii_uppercase())?;
        } else {
            let letter = if self.capital {
                letter.to_ascii_uppercase()
            } else {
                letter
            };
            write!(f, "{letter}{}", self.shape.suffix())?;
        }
        for mark in &self.marks {
            match mark {
                Mark::Mora(placement) => write!(f, ".{}", placement.suffix())?,
                Mark::VerticalEpisema(placement) => write!(f, "'{}", placement.suffix())?,
                Mark::HorizontalEpisema(options) => write!(f, "_{options}")?,
                Mark::Deminutus => f.write_str("~")?,
                Mark::AuctusAscending => f.write_str("<")?,
                Mark::AuctusDescending => f.write_str(">")?,
                Mark::ChoralSign(text) => write!(f, "[cs:{text}]")?,
                Mark::NabcChoralSign(text) => write!(f, "[cn:{text}]")?,
                Mark::Cavum => f.write_str("r")?,
                Mark::Special(n) => write!(f, "r{n}")?,
                Mark::Orientation(n) => write!(f, "{n}")?,
            }
        }
        Ok(())
    }
}

impl Placement {
    fn suffix(self) -> &'static str {
        match self {
            Self::Auto => "",
            Self::Below => "0",
            Self::Above => "1",
        }
    }
}

impl Shape {
    fn suffix(self) -> &'static str {
        match self {
            Self::Punctum | Self::Inclinatum => "",
            Self::Virga => "v",
            Self::Bivirga => "vv",
            Self::Trivirga => "vvv",
            Self::ReversedVirga => "V",
            Self::Stropha => "s",
            Self::Distropha => "ss",
            Self::Tristropha => "sss",
            Self::Oriscus => "o",
            Self::OriscusScapus => "O",
            Self::Quilisma => "w",
            Self::Quadratum => "q",
            Self::QuilismaQuadratum => "W",
            Self::Linea => "=",
            Self::LineaPunctum => "R",
        }
    }
}

impl Accidental {
    fn suffix(self) -> &'static str {
        match self {
            Self::Flat => "x",
            Self::Natural => "y",
            Self::Sharp => "#",
            Self::ParenthesizedFlat => "x?",
            Self::ParenthesizedNatural => "y?",
            Self::ParenthesizedSharp => "#?",
            Self::ConditionalFlat => "X",
            Self::ConditionalNatural => "Y",
            Self::ConditionalSharp => "##",
        }
    }
}
