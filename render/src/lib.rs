//! Desenha partituras gregorianas em SVG.
//!
//! ```
//! use notker::document::Format;
//! use notker_render::{Options, render};
//!
//! let document = Format::Gabc.parse("name: Kyrie;\n%%\n(c4) Ky(gh)ri(g)e(f.) (::)").unwrap();
//! let score = document.scores().next().unwrap();
//! let svg = render(score, &Options::default());
//! assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
//! ```
//!
//! Os neumas são caracteres das fontes musicais. Quem exibe o SVG precisa
//! ter as fontes listadas por [`required_fonts`] ou recebê-las em
//! [`Options::fonts`].
mod engraving;
mod greciliae;
mod layout;
mod modern;
mod nabc;
mod projection;
mod signs;
mod smufl;
mod svg;
mod text;

pub use engraving::{Engraving, FontFile, MUSIC_FONTS, TEXT_FONTS, required_fonts};
pub use modern::{Modern, ModernClef, render_modern, render_modern_marked};
pub use projection::*;

use notker::music::Score;
use std::fmt::Write;

#[derive(Default)]
pub struct Options {
    pub engraving: Engraving,
    /// Pinta o fundo de branco. Sem isso, o SVG é transparente.
    pub background: bool,
    /// Fontes embutidas no próprio SVG, com o conteúdo de cada arquivo.
    pub fonts: Vec<(FontFile, Vec<u8>)>,
}

impl Options {
    /// Fontes embutidas e fundo, no começo de cada `<svg>`.
    fn head(&self) -> String {
        let mut head = String::new();
        if !self.fonts.is_empty() {
            head += "<style>";
            for (font, bytes) in &self.fonts {
                let format = if font.file.ends_with(".otf") {
                    "opentype"
                } else {
                    "truetype"
                };
                let _ = write!(
                    head,
                    "@font-face{{font-family:'{}';src:url(data:font/{};base64,",
                    font.family,
                    &font.file[font.file.len() - 3..]
                );
                base64(bytes, &mut head);
                let _ = write!(head, ") format('{format}')}}");
            }
            head += "</style>";
        }
        if self.background {
            head += r#"<rect width="100%" height="100%" fill="white"/>"#;
        }
        head
    }
}

/// Desenha uma peça como um único elemento `<svg>`.
pub fn render(score: &Score, options: &Options) -> String {
    render_page(&Page::from(score), options)
}

pub fn render_page(page: &Page, options: &Options) -> String {
    let head = options.head();
    let sheet = layout::layout(page, &options.engraving);
    svg::draw(page, &options.engraving, &sheet, &head)
}

/// Desenha só a primeira pauta, sem as margens do papel. Uma peça sem música
/// não tem o que mostrar.
pub fn render_first_line(page: &Page, engraving: &Engraving) -> Option<String> {
    preview_with_count(page, engraving).map(|(svg, _)| svg)
}

/// A busca já distribui todas as pautas ao calcular a primeira.
pub fn preview_with_count(page: &Page, engraving: &Engraving) -> Option<(String, usize)> {
    let mut sheet = layout::layout(page, engraving);
    let count = sheet.systems.len();
    sheet.systems.truncate(1);
    let row = sheet.systems.first()?;
    let edge = greciliae::LINE_GAP / 2.0;
    let top = sheet.margin - edge;
    let bottom = row.y + row.lyric_y + row.below + sheet.text_size * 0.35 + edge;
    let area = [
        sheet.margin - edge,
        top,
        row.right - sheet.margin + 2.0 * edge,
        bottom - top,
    ];
    Some((svg::draw_area(page, engraving, &sheet, "", area), count))
}

fn base64(bytes: &[u8], out: &mut String) {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    out.reserve(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let byte = |i: usize| u32::from(chunk.get(i).copied().unwrap_or(0));
        let bits = byte(0) << 16 | byte(1) << 8 | byte(2);
        for i in 0..4 {
            if i <= chunk.len() {
                let digit = DIGITS[(bits >> (18 - 6 * i) & 63) as usize];
                out.push(char::from(digit));
            } else {
                out.push('=');
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use notker::document::Format;

    fn svg(source: &str, options: &Options) -> String {
        let document = Format::Gabc.parse(source).unwrap();
        render(document.scores().next().unwrap(), options)
    }

    #[test]
    fn elision_uses_small_italic_type_even_without_other_marks() {
        let image = svg("%%\n(c4) A(g) B<e>u</e>(g) (::)", &Options::default());
        let span = image
            .split(">u</tspan>")
            .next()
            .unwrap()
            .rsplit("<tspan")
            .next()
            .unwrap();
        assert!(span.contains("font-style=\"italic\"") && span.contains("font-size="));
        assert!(image.contains(">u</tspan>"));
    }

    #[test]
    fn lyric_tie_style_changes_only_the_shorthand_in_square_and_modern() {
        let test = |source: &str, style: &str, modern: bool| {
            let doc = Format::Gabc.parse(source).unwrap();
            let page = &Page::for_document(&doc)[0];
            let mut options = Options::default();
            options.engraving.set("lyricTie", style).unwrap();
            let image = if modern {
                render_modern(page, &options, &Modern::default(), false).concat()
            } else {
                render_page(page, &options)
            };
            image.matches("stroke-width=\"").count()
        };
        for modern in [false, true] {
            let count = |lyric: &str, style| {
                test(&format!("%%\n(c4) La(g) {lyric}(g) (::)"), style, modern)
            };
            let baseline = count("a~o", "undertie");
            assert_eq!(count("a~o", "overtie"), baseline);
            assert_eq!(count("a~o", "doubletie"), baseline + 1);
            assert_eq!(count("a<sp>dt</sp>o", "undertie"), baseline + 1);
            assert_eq!(count("a<sp>ut</sp>o", "doubletie"), baseline);
        }
    }

    #[test]
    fn chords_and_rubrics_are_independent_in_square_and_modern() {
        let source = r"%%
(c4) A<alt>\NotkerCifra{C♯m7/G♯} Solo</alt>(g) men<alt>B</alt>(h) (::)";
        let doc = Format::Gabc.parse(source).unwrap();
        let page = &Page::for_document(&doc)[0];
        let mut options = Options::default();
        let square = render_page(page, &options);
        assert!(square.contains("C♯m7/G♯") && square.contains("Solo"));
        assert!(!square.contains("NotkerCifra"));
        let modern = modern::Modern {
            transpose: 2,
            ..Default::default()
        };
        let transposed = modern::render_modern(page, &options, &modern, false).concat();
        assert!(transposed.contains("D♯m7/A♯") && transposed.contains("Solo"));
        assert!(!transposed.contains("NotkerCifra"));
        options.engraving.set("chords", "false").unwrap();
        let square = render_page(page, &options);
        let transposed = modern::render_modern(page, &options, &modern, false).concat();
        assert!(!square.contains("C♯m7/G♯") && square.contains("Solo"));
        assert!(!transposed.contains("D♯m7/A♯") && transposed.contains("Solo"));
    }

    #[test]
    fn base64_pads_the_last_group() {
        let encode = |s: &str| {
            let mut out = String::new();
            base64(s.as_bytes(), &mut out);
            out
        };
        assert_eq!(encode("Man"), "TWFu");
        assert_eq!(encode("Ma"), "TWE=");
        assert_eq!(encode("M"), "TQ==");
        assert_eq!(encode(""), "");
    }

    #[test]
    fn first_line_leaves_the_others_out() {
        let first = |source: &str| {
            let document = Format::Gabc.parse(source).unwrap();
            render_first_line(&Page::for_document(&document)[0], &Engraving::default())
        };
        let source = format!(
            "%%\n(c4) Pri(g)mus(h) {}Fi(g)nis(h) (::)",
            "la(g) ".repeat(80)
        );
        let line = first(&source).unwrap();
        assert!(line.contains("mus") && !line.contains("nis"), "{line}");
        assert!(svg(&source, &Options::default()).contains("nis"));
        assert!(first("%%\n").is_none());
    }

    #[test]
    fn text_from_the_score_is_escaped() {
        let source = "name: A \"<b> & c;\n%%\n(c4) A&B(g) x<v><script></v>(h)";
        let svg = svg(source, &Options::default());
        assert!(
            svg.contains("aria-label=\"A &quot;&lt;b&gt; &amp; c\""),
            "{svg}"
        );
        assert!(!svg.contains("<script"));
    }

    #[test]
    fn empty_scores_and_hidden_parts_still_draw() {
        assert!(svg("name: x;\n%%\n", &Options::default()).contains("não contém"));
        let mut options = Options::default();
        for key in ["staff", "notes", "clef", "custos"] {
            options.engraving.set(key, "false").unwrap();
        }
        let svg = svg("%%\n(c4) A(gh) (c3) B(f.) (::)", &options);
        assert!(
            !svg.contains("<line") && !svg.contains("greciliae"),
            "{svg}"
        );
        assert!(svg.contains(">B</text>"));
    }

    #[test]
    fn a_cavum_hollows_its_whole_glyph() {
        let hollow = |notes: &str| {
            svg(&format!("%%\n(c4) A({notes})"), &Options::default())
                .matches("fill=\"#ffffff\" stroke=\"currentColor\"")
                .count()
        };
        // O torculus é um só caractere; a virga antes dos inclinata é outro glifo.
        for (notes, count) in [("g", 0), ("gr", 1), ("Gr", 1), ("ghrg", 1), ("hvGrF", 2)] {
            assert_eq!(hollow(notes), count, "{notes}");
        }
    }

    #[test]
    fn a_porrectus_after_a_quilisma_keeps_its_stroke() {
        // Glifos TorculusResupinusQuilisma da fonte, como no Gregorio.
        for (notes, glyph) in [
            ("hwihi", '\u{edc6}'),
            ("hwihi~", '\u{ef3d}'),
            ("hwihi<", '\u{f22b}'),
            ("hwihi>", '\u{f3a2}'),
        ] {
            let image = svg(&format!("%%\n(f3) A({notes})"), &Options::default());
            assert!(image.contains(glyph), "{notes}");
        }
    }

    /// Um grupo por tipo de divergência que tools/comparar-gregorio.py encontrou.
    #[test]
    fn glyph_variants_match_gregorio() {
        for (notes, glyphs) in [
            ("H", "\u{e05d}"),
            ("HH", "\u{e05d}\u{e05d}"),
            ("HG", "\u{e017}\u{e017}"),
            (
                "GHivHGh",
                "\u{e007}\u{e007}\u{e109}\u{e017}\u{e017}\u{e046}",
            ),
            ("g.h.", "\u{e11e}"),
            ("i.h.", "\u{e1c8}"),
            ("ffO1e", "\u{e046}\u{e1e3}"),
            ("ggO1f", "\u{e046}\u{e1de}"),
            ("ddO0c", "\u{e046}\u{e1dd}"),
            ("hghf", "\u{e97b}"),
            ("dfefe", "\u{f420}\u{e880}"),
            ("hgf~", "\u{e2ae}"),
            ("fgOh", "\u{e2e0}"),
            ("egfFs", "\u{e53d}\u{e05e}"),
        ] {
            let image = svg(&format!("%%\n(f3) A({notes})"), &Options::default());
            let music = image.split_once("data-note=\"0\"").unwrap().1;
            let drawn: String = music
                .chars()
                .filter(|c| ('\u{e000}'..='\u{f8ff}').contains(c))
                .collect();
            assert_eq!(drawn, glyphs, "{notes}");
        }
    }

    #[test]
    fn embedded_fonts_make_the_file_self_contained() {
        let document = Format::Gabc
            .parse("nabc-lines: 1;\n%%\n(c4) <sp>V/</sp>. A(g|vi)")
            .unwrap();
        let page = Page::from(document.scores().next().unwrap());
        let mut options = Options {
            background: true,
            ..Options::default()
        };
        let fonts = required_fonts(&page, &options.engraving);
        let families: Vec<_> = fonts.iter().map(|f| f.family).collect();
        assert_eq!(
            families,
            ["greciliae", "Latin Modern Roman", "gregall", "Junicode"]
        );
        options.fonts = fonts.into_iter().map(|f| (f, b"Man".to_vec())).collect();
        let svg = render_page(&page, &options);
        assert!(svg.contains("font-family:'greciliae';src:url(data:font/ttf;base64,TWFu)"));
    }
}
