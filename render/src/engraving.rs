//! Opções de gravura, com os mesmos nomes usados pelo editor.
use crate::nabc::{self, Tradition};
use crate::{Page, text};

pub const MUSIC_FONTS: &[&str] = &[
    "greciliae",
    "gregorio",
    "granapadano",
    "greciliae-op",
    "gregorio-op",
    "granapadano-op",
];
pub const TEXT_FONTS: &[&str] = &[
    "Latin Modern Roman",
    "Latin Modern Sans",
    "Latin Modern Caps",
    "TeX Gyre Pagella",
    "TeX Gyre Termes",
    "Crimson Pro",
];

macro_rules! engraving {
    (
        choices { $($choice:ident $choice_key:literal = $values:expr;)* }
        numbers { $($number:ident $number_key:literal = $min:literal..=$max:literal;)* }
        colors { $($color:ident $color_key:literal = $initial:literal;)* }
        switches { $($switch:ident $switch_key:literal = $on:literal;)* }
    ) => {
        /// Aparência da partitura. Os números são percentuais.
        #[derive(Clone, Debug, PartialEq)]
        pub struct Engraving {
            $(pub(crate) $choice: &'static str,)*
            $(pub(crate) $number: f64,)*
            $(pub(crate) $color: String,)*
            $(pub(crate) $switch: bool,)*
        }

        impl Default for Engraving {
            fn default() -> Self {
                Self {
                    $($choice: $values[0],)*
                    $($number: 100.0,)*
                    $($color: $initial.into(),)*
                    $($switch: $on,)*
                }
            }
        }

        impl Engraving {
            /// Nomes aceitos por [`Engraving::set`].
            pub const KEYS: &'static [&'static str] = &[
                $($choice_key,)* $($number_key,)* $($color_key,)* $($switch_key,)*
            ];

            /// Altera uma opção e recusa valores fora do que o editor permite.
            pub fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
                match key {
                    $($choice_key => {
                        self.$choice = $values.iter().find(|v| **v == value).ok_or_else(|| {
                            format!("{key}: use {}", $values.join(", "))
                        })?;
                    })*
                    $($number_key => {
                        self.$number = value.parse().ok()
                            .filter(|n| ($min as f64..=$max as f64).contains(n))
                            .ok_or_else(|| {
                                format!("{key}: use um número de {} a {}", $min, $max)
                            })?;
                    })*
                    $($color_key => {
                        let digits = value.strip_prefix('#').unwrap_or_default();
                        if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
                            return Err(format!("{key}: use uma cor no formato #rrggbb"));
                        }
                        self.$color = value.into();
                    })*
                    $($switch_key => {
                        self.$switch = value.parse()
                            .map_err(|_| format!("{key}: use true ou false"))?;
                    })*
                    _ => return Err(format!("opção desconhecida: {key}")),
                }
                Ok(())
            }
        }
    };
}

engraving! {
    choices {
        music_font "musicFont" = MUSIC_FONTS;
        text_font "textFont" = TEXT_FONTS;
        title_font "titleFont" = TEXT_FONTS;
        subtitle_font "subtitleFont" = TEXT_FONTS;
        commentary_font "commentaryFont" = TEXT_FONTS;
        above_font "aboveFont" = TEXT_FONTS;
        initial_font "initialFont" = TEXT_FONTS;
        mode_font "modeFont" = TEXT_FONTS;
        first_nabc "firstNabc" = ["auto", "gregall", "grelaon"];
        nabc_mode "nabcMode" = ["auto", "above", "below", "triplex", "hidden"];
        nabc_top "nabcTop" = ["grelaon", "gregall"];
        nabc_single "nabcSingle" = ["auto", "gregall", "grelaon"];
        gall_alignment "gallAlignment" = ["full", "neume"];
        laon_alignment "laonAlignment" = ["full", "neume"];
        initial_lines "initialLines" = ["1", "0", "2"];
        centering "centering" = ["vowel", "syllable", "firstletter"];
        lyric_tie "lyricTie" = ["undertie", "overtie", "doubletie"];
        last_line "lastLine" = ["full", "short", "justify"];
        mode "mode" = ["lower", "upper", "hidden"];
    }
    // Os mesmos limites de `limits`, em ui/engraving.ts. Os controles do editor cobrem menos.
    numbers {
        nabc_size "nabcSize" = 25..=400;
        scale "scale" = 25..=400;
        margin "margin" = 0..=300;
        staff_weight "staffWeight" = 25..=400;
        text_size "textSize" = 25..=400;
        title_size "titleSize" = 25..=400;
        subtitle_size "subtitleSize" = 25..=400;
        commentary_size "commentarySize" = 25..=400;
        above_size "aboveSize" = 25..=400;
        chord_size "chordSize" = 25..=400;
        mode_size "modeSize" = 25..=400;
        initial_size "initialSize" = 25..=400;
        text_gap "textGap" = 25..=400;
        system_gap "systemGap" = 25..=400;
        syllable_gap "syllableGap" = 25..=400;
        word_gap "wordGap" = 25..=400;
        neume_gap "neumeGap" = 25..=400;
        bar_gap "barGap" = 25..=400;
        hyphen_threshold "hyphenThreshold" = 25..=400;
    }
    colors {
        gall_color "gallColor" = "#982e28";
        laon_color "laonColor" = "#252525";
        staff_color "staffColor" = "#000000";
        music_color "musicColor" = "#000000";
        text_color "textColor" = "#000000";
        title_color "titleColor" = "#000000";
        subtitle_color "subtitleColor" = "#000000";
        commentary_color "commentaryColor" = "#000000";
        initial_color "initialColor" = "#000000";
        mode_color "modeColor" = "#000000";
        rubric_color "rubricColor" = "#000000";
        symbol_color "symbolColor" = "#b22222";
        above_color "aboveColor" = "#b22222";
        chord_color "chordColor" = "#000000";
    }
    switches {
        title "title" = false;
        staff "staff" = true;
        notes "notes" = true;
        clef "clef" = true;
        custos "custos" = true;
        chords "chords" = true;
    }
}

/// Fonte que precisa estar disponível onde o SVG for exibido.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontFile {
    pub family: &'static str,
    pub file: &'static str,
}

impl FontFile {
    fn new(family: &'static str) -> Self {
        let file = match family {
            "Latin Modern Roman" => "lmroman10-regular.otf",
            "Latin Modern Sans" => "lmsans10-regular.otf",
            "Latin Modern Caps" => "lmromancaps10-regular.otf",
            "TeX Gyre Pagella" => "texgyrepagella-regular.otf",
            "TeX Gyre Termes" => "texgyretermes-regular.otf",
            "Crimson Pro" => "CrimsonPro-Regular.ttf",
            "Junicode" => "Junicode-Regular.otf",
            "gregorio" => "gregorio.ttf",
            "granapadano" => "granapadano.ttf",
            "greciliae-op" => "greciliae-op.ttf",
            "gregorio-op" => "gregorio-op.ttf",
            "granapadano-op" => "granapadano-op.ttf",
            "gregall" => "gregall.ttf",
            "grelaon" => "grelaon.ttf",
            _ => "greciliae.ttf",
        };
        Self { family, file }
    }
}

/// Lista as fontes usadas pela peça com esta aparência.
pub fn required_fonts(page: &Page, style: &Engraving) -> Vec<FontFile> {
    let placement = nabc::Placement::new(page, style);
    let choral = page.groups.iter().flat_map(|g| &g.symbols).any(
        |s| matches!(s, crate::Symbol::Note(n) if n.extras.iter().any(|e| e.starts_with("[cn:"))),
    );
    let mut families = vec![style.music_font, style.text_font];
    if style.title {
        families.extend([style.title_font, style.subtitle_font, style.commentary_font]);
    }
    if page.groups.iter().any(|g| {
        g.lyric.contains("<alt>")
            || g.symbols.iter().any(|s| {
                matches!(s, crate::Symbol::Note(n) if n.extras.iter().any(|e| e.starts_with("[alt:")))
            })
    }) {
        families.push(style.above_font);
    }
    if style.chords && page.groups.iter().any(|g| {
        g.chord.is_some() || g.symbols.iter().any(|s| matches!(s, crate::Symbol::Note(n) if n.chord.is_some()))
    }) {
        families.push(notker::chords::FONT);
    }
    if style.initial_lines != "0" {
        families.push(style.initial_font);
    }
    if style.mode != "hidden" && !page.mode.is_empty() {
        families.push(style.mode_font);
    }
    families.extend(
        [placement.above, placement.below]
            .into_iter()
            .flatten()
            .map(Tradition::family),
    );
    if choral {
        families.push("gregall");
    }
    let mut tags = text::Format::default();
    let liturgical = page.groups.iter().any(|g| {
        text::lyric_runs(&g.lyric, &mut tags)
            .iter()
            .any(|run| text::needs_junicode(&run.text, style.text_font))
    });
    if liturgical || style.title
            && std::iter::once(&page.title)
                .chain(page.headers.iter().map(|(_, value)| value))
                .any(|text| {
                    [style.title_font, style.subtitle_font, style.commentary_font]
                        .iter()
                        .any(|font| text::needs_junicode(text, font))
                }) {
        families.push("Junicode");
    }
    let mut fonts: Vec<FontFile> = Vec::new();
    for family in families {
        if fonts.iter().all(|f| f.family != family) {
            fonts.push(FontFile::new(family));
        }
    }
    fonts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_values_outside_the_editor_limits() {
        let mut style = Engraving::default();
        style.set("scale", "120").unwrap();
        style.set("staffColor", "#aB3010").unwrap();
        style.set("title", "true").unwrap();
        assert_eq!((style.scale, style.title), (120.0, true));
        for (key, value) in [
            ("scale", "500"),
            ("margin", "301"),
            ("scale", "NaN"),
            ("staffColor", "red\" onload=\"x"),
            ("musicFont", "Arial"),
            ("clef", "sim"),
            ("outra", "1"),
        ] {
            assert!(style.set(key, value).is_err(), "{key}={value}");
        }
    }
}
